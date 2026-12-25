//! Sonde Win32 de la pause selective plein ecran (voir
//! docs/archive/specs/2026-07-25-pause-selective-plein-ecran.md et
//! docs/archive/BACKLOG-PAUSE-PLEIN-ECRAN-RESSOURCES.md).
//!
//! Seule partie Win32 du chantier : c'est ce qui garde `src/plein_ecran.rs`
//! pur et testable. La sonde enumere les fenetres top-level et decide, via
//! les fonctions pures de `plein_ecran`, quels moniteurs sont entierement
//! couverts.
//!
//! Une fenetre compte si elle est visible, non minimisee, non cloakee
//! (`DWMWA_CLOAKED` = 0), et que sa classe n'est pas ecartee
//! (`plein_ecran::classe_a_ignorer`). Un vrai plein ecran (jeu, film, UWP
//! affichee) n'est pas cloake : il gele toujours rotation et video. La zone
//! a couvrir est la zone de travail du moniteur (barre des taches exclue) :
//! un vrai plein ecran la couvre, et une fenetre maximisee aussi. Des qu'elle
//! ne la couvre plus (reduite) ou qu'elle est minimisee (rabaissee), l'ecran
//! sort du gel au prochain passage de la sonde.

use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONULL,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::IDesktopWallpaper;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
};

use crate::plein_ecran;
use crate::wallpaper;

struct CollecteHwnd {
    hwnds: Vec<HWND>,
}

unsafe extern "system" fn enum_fenetres(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut CollecteHwnd);
    ctx.hwnds.push(hwnd);
    BOOL::from(true)
}

/// Indices des moniteurs couverts par une fenetre eligible, dans l'ordre
/// des ecrans. Vecteur vide si aucun ne l'est.
///
/// Aucune panique : un echec Win32 sur une fenetre ou un moniteur est ignore
/// (cette fenetre ou ce moniteur ne gele pas). Mieux vaut une rotation qui
/// continue qu'une pause fantome.
pub fn ecrans_en_plein_ecran(dw: &IDesktopWallpaper, nb_ecrans: usize) -> Vec<usize> {
    let mut ctx = CollecteHwnd { hwnds: Vec::new() };
    let _ = unsafe {
        EnumWindows(
            Some(enum_fenetres),
            LPARAM(&mut ctx as *mut CollecteHwnd as isize),
        )
    };

    let mut zones = Vec::with_capacity(nb_ecrans);
    for ecran in 0..nb_ecrans {
        let Ok(m) = wallpaper::monitor_rect(dw, ecran as u32) else {
            zones.push((0, 0, 0, 0));
            continue;
        };
        zones.push(zone_de_travail(m));
    }

    let mut fenetres = Vec::new();
    for hwnd in ctx.hwnds {
        if hwnd.is_invalid() || hwnd == HWND::default() {
            continue;
        }
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() || unsafe { IsIconic(hwnd) }.as_bool() {
            continue;
        }
        let classe = classe_fenetre(hwnd);
        if plein_ecran::classe_a_ignorer(&classe) {
            continue;
        }
        // Filet : hote UWP / shell invisible (`ApplicationFrameWindow`
        // cloake) que `IsWindowVisible` compte quand meme. Ne pas etendre
        // a toute la classe : une appli UWP vraiment en plein ecran a
        // cloaked=0 et doit geler. Echec DWM => cloaked=0 (on ne saute pas
        // un vrai plein ecran).
        if plein_ecran::attribut_cloake_a_ignorer(attribut_cloake(hwnd)) {
            continue;
        }
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
            continue;
        }
        let fenetre = (rect.left, rect.top, rect.right, rect.bottom);
        if plein_ecran::ecrans_couverts(&[fenetre], &zones).is_empty() {
            continue;
        }
        let exe = nom_executable(hwnd);
        if plein_ecran::executable_a_ignorer(&exe)
            || plein_ecran::cadre_explorer_a_ignorer(&classe, &exe)
        {
            continue;
        }
        fenetres.push(fenetre);
    }
    plein_ecran::ecrans_couverts(&fenetres, &zones)
}

/// Zone de travail du moniteur (barre des taches exclue). Repli sur le
/// rectangle du moniteur si Windows ne donne pas la zone de travail : un
/// plein ecran qui couvre l'ecran entier reste alors detecte.
fn zone_de_travail(moniteur: RECT) -> (i32, i32, i32, i32) {
    if moniteur.right <= moniteur.left || moniteur.bottom <= moniteur.top {
        return (0, 0, 0, 0);
    }
    let hmon = unsafe { MonitorFromRect(&moniteur, MONITOR_DEFAULTTONULL) };
    if hmon.is_invalid() {
        return (moniteur.left, moniteur.top, moniteur.right, moniteur.bottom);
    }
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        rcMonitor: RECT::default(),
        rcWork: RECT::default(),
        dwFlags: 0,
    };
    if unsafe { GetMonitorInfoW(hmon, &mut info) }.as_bool() {
        let zone = info.rcWork;
        return (zone.left, zone.top, zone.right, zone.bottom);
    }
    (moniteur.left, moniteur.top, moniteur.right, moniteur.bottom)
}

/// Chemin de l'executable qui possede `hwnd`, ou chaine vide si on ne peut
/// pas le lire. Un echec ne gele pas : l'appelant traite alors la fenetre
/// comme une application ordinaire.
fn nom_executable(hwnd: HWND) -> String {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid == 0 {
        return String::new();
    }
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
    else {
        return String::new();
    };
    let mut buf = [0u16; 260];
    let mut len = buf.len() as u32;
    let lu = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
    };
    unsafe {
        let _ = CloseHandle(process);
    }
    if lu.is_err() || len == 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

/// Renvoie le nom de classe de `hwnd` (chaine vide en cas d'echec), meme
/// motif que `workerw::classe_fenetre`.
fn attribut_cloake(hwnd: HWND) -> u32 {
    let mut cloaked: u32 = 0;
    let hr = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        )
    };
    if hr.is_err() {
        0
    } else {
        cloaked
    }
}

fn classe_fenetre(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}
