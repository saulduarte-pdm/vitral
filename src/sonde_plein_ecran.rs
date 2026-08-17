//! Sonde Win32 de la pause selective plein ecran (voir
//! docs/specs/2026-07-25-pause-selective-plein-ecran.md).
//!
//! Seule partie Win32 du chantier : c'est ce qui garde `src/plein_ecran.rs`
//! pur et testable. La sonde lit la fenetre de premier plan et decide, via
//! les fonctions pures de `plein_ecran`, si elle couvre entierement un
//! moniteur.
//!
//! # Limite connue (non resolue par ce chantier)
//! Si la barre des taches est en masquage automatique, une fenetre
//! simplement MAXIMISEE (pas necessairement en vrai plein ecran applicatif)
//! couvre tout le rectangle du moniteur et sera donc traitee comme un plein
//! ecran. Avec une barre des taches visible (comportement par defaut de
//! Windows), une fenetre maximisee ne couvre que la zone de travail (qui
//! exclut la barre des taches) et n'est donc pas detectee comme un plein
//! ecran. Ce faux positif occasionnel est assume : une pause selective
//! declenchee a tort n'a pour consequence qu'un gel temporaire de la
//! rotation sur un seul ecran, repris automatiquement des que la fenetre
//! maximisee perd le focus ou est fermee.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Shell::IDesktopWallpaper;
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowRect};

use crate::plein_ecran;
use crate::wallpaper;

/// Renvoie l'indice du moniteur couvert par la fenetre de premier plan
/// actuelle, ou `None` si aucun moniteur n'est en situation de plein ecran.
///
/// Algorithme : lit la fenetre de premier plan (`GetForegroundWindow`) ; si
/// elle est nulle, rend `None`. Lit son nom de classe (`GetClassNameW`) et
/// rend `None` si `plein_ecran::classe_a_ignorer` l'ecarte. Lit son
/// rectangle (`GetWindowRect`). Puis, pour chaque indice d'ecran de 0 a
/// `nb_ecrans`, obtient le rectangle du moniteur via `wallpaper::monitor_rect`
/// et rend le PREMIER indice pour lequel `plein_ecran::couvre_moniteur` est
/// vrai.
///
/// Aucune panique : tout echec d'appel Win32 (fenetre nulle, classe
/// illisible, rectangle illisible, moniteur debranche) rend `None`
/// (comportement sur : pas de pause plutot qu'une pause fantome).
pub fn ecran_en_plein_ecran(dw: &IDesktopWallpaper, nb_ecrans: usize) -> Option<usize> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() || hwnd == HWND::default() {
        return None;
    }

    let classe = classe_fenetre(hwnd);
    if plein_ecran::classe_a_ignorer(&classe) {
        return None;
    }

    let mut rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
        return None;
    }
    let fenetre = (rect.left, rect.top, rect.right, rect.bottom);

    for ecran in 0..nb_ecrans {
        let Ok(m) = wallpaper::monitor_rect(dw, ecran as u32) else {
            continue;
        };
        let moniteur = (m.left, m.top, m.right, m.bottom);
        if plein_ecran::couvre_moniteur(fenetre, moniteur) {
            return Some(ecran);
        }
    }
    None
}

/// Renvoie le nom de classe de `hwnd` (chaine vide en cas d'echec), meme
/// motif que `workerw::classe_fenetre`.
fn classe_fenetre(hwnd: HWND) -> String {
    let mut buf = [0u16; 32];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}
