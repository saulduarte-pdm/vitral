//! Hack WorkerW : creation d'une fenetre hote derriere les icones du bureau.
//!
//! Ce hack repose sur un message prive non documente (0x052C) envoye a Progman.
//! Il est fragile entre versions Windows et peut cesser de fonctionner sur un
//! build majeur ou un patch de Windows. Point de surveillance prioritaire.
//!
//! # Fallback Windows 11 24H2+
//! Sur les builds Windows 11 24H2 et posterieurs, SHELLDLL_DefView est
//! directement enfant de Progman et le WorkerW du fond d'ecran est un enfant
//! de Progman (plus une fenetre top-level), TRANSITOIRE : explorer le detruit
//! et le recree a chaque changement de fond (constate sur build 26200), en
//! l'inserant juste sous SHELLDLL_DefView. Parenter l'hote dans ce WorkerW le
//! condamne (detruit avec lui au premier set_wallpaper, mpv quitte). L'hote
//! est donc parente dans Progman (perenne) et place explicitement sous
//! SHELLDLL_DefView via raise_host ; ce placement doit etre re-affirme
//! periodiquement pendant la lecture car chaque recreation du WorkerW le
//! remet au-dessus de l'hote (recreation asynchrone, jusqu'a quelques
//! secondes apres le set_wallpaper).

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH, HBRUSH};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, FindWindowExW, FindWindowW,
    GetParent, GetSystemMetrics, RegisterClassW, SendMessageTimeoutW, SetWindowPos, SMTO_NORMAL,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WNDCLASSW,
    WS_CHILD, WS_VISIBLE,
};

/// Proc de fenetre par defaut avec ABI "system" requise par WNDPROC.
unsafe extern "system" fn default_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Nom de classe unique pour la fenetre hote.
const HOST_CLASS: PCWSTR = w!("iwallpaper_video_host");

/// Contexte passe a la callback EnumWindows pour trouver le WorkerW cible.
struct FindWorkerW {
    /// Handle du WorkerW trouve (None si non trouve).
    result: Option<HWND>,
}

/// Callback pour EnumWindows : cherche le WorkerW qui possede un enfant
/// SHELLDLL_DefView. Le WorkerW cible est le voisin suivant de classe WorkerW.
unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut FindWorkerW);
    // Verifier si cette fenetre a un enfant SHELLDLL_DefView.
    if FindWindowExW(
        hwnd,
        HWND::default(),
        w!("SHELLDLL_DefView"),
        PCWSTR::null(),
    )
    .is_ok()
    {
        // Le WorkerW cible est le voisin suivant de hwnd ayant la classe WorkerW
        // (recherche top-level : parent HWND::default()).
        if let Ok(worker) = FindWindowExW(HWND::default(), hwnd, w!("WorkerW"), PCWSTR::null()) {
            ctx.result = Some(worker);
        }
    }
    // Continuer l'enumeration (true = continuer).
    BOOL::from(true)
}

/// Cree la fenetre hote dans le WorkerW (ou Progman en fallback) et la renvoie.
///
/// `monitor_rect` est le rectangle du moniteur cible en coordonnees virtuelles
/// (tel que renvoye par `wallpaper::monitor_rect`).
///
/// # Sequence
/// 1. Trouver Progman et envoyer 0x052C pour forcer la creation du WorkerW.
/// 2. Enumerer les fenetres top-level pour trouver le WorkerW cible.
/// 3. Si non trouve, utiliser Progman comme parent (fallback Windows 11 24H2+).
/// 4. Enregistrer la classe fenetre avec fond noir (GetStockObject(BLACK_BRUSH)).
/// 5. Creer une fenetre enfant positionnee sur le moniteur.
pub fn create_host(monitor_rect: RECT) -> windows::core::Result<HWND> {
    unsafe {
        // Etape 1 : trouver Progman et forcer la creation du WorkerW.
        let progman = FindWindowW(w!("Progman"), PCWSTR::null())?;
        let mut msg_result = 0usize;
        SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0),
            LPARAM(0),
            SMTO_NORMAL,
            1000,
            Some(&mut msg_result),
        );

        // Etape 2 : trouver le WorkerW cible via EnumWindows.
        let mut ctx = FindWorkerW { result: None };
        let _ = EnumWindows(
            Some(enum_windows_proc),
            LPARAM(&mut ctx as *mut FindWorkerW as isize),
        );

        // Etape 3 : fallback si aucun WorkerW top-level n'est trouve.
        // Windows 11 24H2+ : le WorkerW du fond est un enfant TRANSITOIRE de
        // Progman (detruit/recree a chaque set_wallpaper) ; on parente donc
        // l'hote dans Progman lui-meme (perenne) et raise_host le placera
        // au-dessus du WorkerW du fond (voir doc de module).
        let parent = ctx.result.unwrap_or(progman);

        // Etape 4 : enregistrer la classe fenetre avec fond noir.
        // RegisterClassW peut echouer avec ERROR_CLASS_ALREADY_EXISTS (0x582) si
        // la classe a deja ete enregistree lors d'un appel precedent ; on ignore
        // cette erreur precise pour permettre la creation de plusieurs sessions
        // successives sans restart de l'application.
        let black_brush = HBRUSH(GetStockObject(BLACK_BRUSH).0);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(default_wnd_proc),
            hbrBackground: black_brush,
            lpszClassName: HOST_CLASS,
            ..Default::default()
        };
        let atom = RegisterClassW(&wc);
        if atom == 0 {
            let err = windows::core::Error::from_win32();
            // 0x80070582 = HRESULT de ERROR_CLASS_ALREADY_EXISTS : acceptable, on continue.
            if err.code().0 != 0x80070582u32 as i32 {
                return Err(err);
            }
        }

        // Etape 5 : creer la fenetre enfant positionnee sur le moniteur cible.
        // Les coordonnees du moniteur sont en coordonnees virtuelles (multi-ecran).
        // La fenetre hote doit etre positionnee relativement au coin superieur gauche
        // de l'ecran virtuel (GetSystemMetrics(SM_XVIRTUALSCREEN/SM_YVIRTUALSCREEN)).
        let virt_x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let virt_y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let x = monitor_rect.left - virt_x;
        let y = monitor_rect.top - virt_y;
        let w = monitor_rect.right - monitor_rect.left;
        let h = monitor_rect.bottom - monitor_rect.top;

        // Les parametres HMENU et HINSTANCE acceptent HWND::default() / valeur zeroed
        // via le trait Param<T, CopyType> qui implemente CanInto pour les handle types.
        let hwnd = CreateWindowExW(
            Default::default(),
            HOST_CLASS,
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE,
            x,
            y,
            w,
            h,
            parent,
            None,
            None,
            None,
        )?;

        // Sur le chemin de fallback (parent = Progman), placer l'hote au-dessus
        // du WorkerW du fond des la creation. Sans effet sur l'autre chemin
        // (raise_host verifie que le parent est bien Progman).
        raise_host(hwnd);

        Ok(hwnd)
    }
}

/// Re-affirme la position de l'hote juste sous SHELLDLL_DefView (icones) dans
/// le z-order des enfants de Progman : au-dessus du WorkerW du fond statique,
/// sous les icones.
///
/// Necessaire sur Windows 11 24H2+ ou explorer recree le WorkerW du fond a
/// chaque set_wallpaper et l'insere au-dessus de l'hote (recouvrant la video).
/// L'appel est idempotent et bon marche ; il doit etre repete periodiquement
/// pendant la lecture (la recreation du WorkerW est asynchrone). Sans effet si
/// l'hote n'est pas un enfant direct de Progman (chemin WorkerW top-level des
/// builds anterieurs a 24H2 : SetWindowPos exige des fenetres soeurs).
pub fn raise_host(hwnd: HWND) {
    if hwnd.is_invalid() || hwnd == HWND::default() {
        return;
    }
    unsafe {
        let Ok(progman) = FindWindowW(w!("Progman"), PCWSTR::null()) else {
            return;
        };
        // windows 0.58 : GetParent renvoie Result<HWND> (Err si pas de parent).
        if GetParent(hwnd).ok() != Some(progman) {
            return;
        }
        let Ok(defview) = FindWindowExW(
            progman,
            HWND::default(),
            w!("SHELLDLL_DefView"),
            PCWSTR::null(),
        ) else {
            return;
        };
        let _ = SetWindowPos(
            hwnd,
            defview,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Detruit la fenetre hote. Sans effet si hwnd est invalide ou deja detruit.
pub fn destroy_host(hwnd: HWND) {
    if !hwnd.is_invalid() && hwnd != HWND::default() {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}
