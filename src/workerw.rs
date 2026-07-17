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

use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::LRESULT;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH, HBRUSH};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, FindWindowExW, FindWindowW,
    GetClassNameW, GetParent, GetSystemMetrics, GetWindow, GetWindowThreadProcessId,
    RegisterClassW, SendMessageTimeoutW, SetWindowPos, EVENT_OBJECT_CREATE, EVENT_OBJECT_REORDER,
    EVENT_OBJECT_SHOW, GW_CHILD, GW_HWNDNEXT, OBJID_WINDOW, SMTO_NORMAL, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WINEVENT_OUTOFCONTEXT, WNDCLASSW,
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
        // Le poke 0x052C n'est envoye que si AUCUN hote video n'est deja
        // actif : quand une video tourne, la structure WorkerW existe
        // forcement, et re-poker Progman forcerait explorer a recreer le
        // WorkerW du fond AU-DESSUS des hotes en cours -> flash de l'image
        // statique sur la video active au lancement d'une 2e video (le hook
        // ne peut pas re-raiser tant que le thread principal applique le lot).
        let progman = FindWindowW(w!("Progman"), PCWSTR::null())?;
        if !hote_deja_actif() {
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
        }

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
        // Garde no-op : ne toucher au z-order que si le WorkerW du fond
        // recouvre l'hote. Indispensable avec le hook WinEvent : notre propre
        // SetWindowPos declenche EVENT_OBJECT_REORDER sur Progman, qui
        // rappelle raise_host ; sans garde la boucle serait infinie. La garde
        // doit tolerer PLUSIEURS hotes (un par ecran) : exiger "juste sous
        // DefView" ferait permuter les hotes en boucle, on verifie seulement
        // que l'hote est rencontre AVANT un WorkerW en descendant le z-order.
        let mut freres: Vec<Frere> = Vec::new();
        let mut cur = GetWindow(defview, GW_HWNDNEXT).ok();
        // Borne : la chaine des enfants de Progman est courte en pratique.
        for _ in 0..64 {
            let Some(w) = cur else { break };
            freres.push(if w == hwnd {
                Frere::Hote
            } else if classe_fenetre(w) == "WorkerW" {
                Frere::WorkerW
            } else {
                Frere::Autre
            });
            cur = GetWindow(w, GW_HWNDNEXT).ok();
        }
        if !doit_raiser(freres.into_iter()) {
            return;
        }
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

/// Nature d'un frere rencontre en descendant le z-order depuis SHELLDLL_DefView.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Frere {
    /// L'hote dont on verifie la position.
    Hote,
    /// Un WorkerW (fond statique) susceptible de recouvrir l'hote.
    WorkerW,
    /// Toute autre fenetre (dont les hotes des autres ecrans).
    Autre,
}

/// Decide si l'hote doit etre re-raise au-dessus du fond statique.
///
/// `freres` enumere les fenetres SOUS SHELLDLL_DefView, de haut en bas.
/// Vrai si un WorkerW est rencontre avant l'hote (le fond le recouvre) ou si
/// l'hote n'est pas rencontre (position inconnue : replacer par prudence).
/// Faux si l'hote apparait avant tout WorkerW : il couvre deja le fond, ne
/// pas toucher (stabilite du hook, voir raise_host). Fonction pure testee.
fn doit_raiser(freres: impl Iterator<Item = Frere>) -> bool {
    for f in freres {
        match f {
            Frere::Hote => return false,
            Frere::WorkerW => return true,
            Frere::Autre => {}
        }
    }
    true
}

/// Filtre pur des evenements WinEvent qui justifient un re-raise de l'hote.
///
/// Retient CREATE (nouveau WorkerW du fond), SHOW (rendu visible) et REORDER
/// (z-order des enfants de Progman modifie), uniquement pour l'objet fenetre
/// lui-meme (OBJID_WINDOW, CHILDID_SELF). Fonction pure pour les tests.
fn evenement_declenche_raise(event: u32, id_object: i32, id_child: i32) -> bool {
    if id_object != OBJID_WINDOW.0 || id_child != 0 {
        return false;
    }
    event == EVENT_OBJECT_CREATE || event == EVENT_OBJECT_SHOW || event == EVENT_OBJECT_REORDER
}

/// Liste des HWND (en isize) des fenetres hotes a re-raiser depuis la callback.
/// Protegee par Mutex ; try_lock dans la callback (jamais lock bloquant).
static RAISE_TARGETS: std::sync::Mutex<Vec<isize>> = std::sync::Mutex::new(Vec::new());

/// Nombre de sessions video actives. Independant du hook WinEvent : incremente
/// des la creation reussie d'une session, decremente a sa destruction, meme si
/// l'installation du hook a echoue.
static SESSIONS_ACTIVES: AtomicUsize = AtomicUsize::new(0);

/// Signale qu'une nouvelle session video vient de demarrer.
///
/// A appeler une seule fois par session, juste apres la creation reussie
/// (host cree et mpv spawne). Paire avec `session_terminee`.
pub fn session_demarree() {
    SESSIONS_ACTIVES.fetch_add(1, Ordering::Relaxed);
}

/// Signale qu'une session video vient de se terminer.
///
/// Decremente le compteur avec saturation a zero : un appel excedentaire
/// (session deja comptee comme terminee) est sans effet et ne panique pas.
pub fn session_terminee() {
    // fetch_update tente atomiquement cur -> cur-1 tant que cur > 0.
    // Si cur == 0, l'update n'est pas applique (Err retourne 0), pas de panic.
    let _ = SESSIONS_ACTIVES.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |cur| {
        if cur > 0 {
            Some(cur - 1)
        } else {
            None
        }
    });
}

/// Vrai si au moins une session video est active.
///
/// Sert a eviter de re-poker Progman (0x052C) pendant une lecture. Ne depend
/// pas du succes du hook WinEvent : le compteur est mis a jour par
/// `session_demarree` et `session_terminee` dans VideoSession.
fn hote_deja_actif() -> bool {
    SESSIONS_ACTIVES.load(Ordering::Relaxed) > 0
}

/// Handle du hook WinEvent global (0 = aucun hook installe).
static HOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);

/// Ajoute `hwnd_raw` a la liste si absent. Renvoie true si le hook doit etre
/// installe (liste etait vide avant l'insertion).
fn liste_ajouter(targets: &mut Vec<isize>, hwnd_raw: isize) -> bool {
    let etait_vide = targets.is_empty();
    if !targets.contains(&hwnd_raw) {
        targets.push(hwnd_raw);
    }
    etait_vide
}

/// Retire `hwnd_raw` de la liste. Renvoie true si le hook doit etre desinstalle
/// (liste est vide apres le retrait).
fn liste_retirer(targets: &mut Vec<isize>, hwnd_raw: isize) -> bool {
    targets.retain(|&h| h != hwnd_raw);
    targets.is_empty()
}

/// Renvoie le nom de classe de `hwnd` (chaine vide en cas d'echec).
unsafe fn classe_fenetre(hwnd: HWND) -> String {
    let mut buf = [0u16; 32];
    let len = GetClassNameW(hwnd, &mut buf);
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

/// Callback WinEvent : re-raise l'hote des qu'explorer cree/montre/reordonne
/// un WorkerW (ou reordonne les enfants de Progman).
///
/// Executee sur le thread qui a installe le hook (thread principal), pendant
/// le pompage de messages ; l'evenement reveille GetMessage immediatement,
/// d'ou une latence de quelques millisecondes la ou le polling a 250 ms
/// laissait le cross-fade du nouveau fond visible ~1 s par-dessus la video.
unsafe extern "system" fn raise_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _id_thread: u32,
    _time: u32,
) {
    if !evenement_declenche_raise(event, id_object, id_child) {
        return;
    }
    let classe = classe_fenetre(hwnd);
    if classe != "WorkerW" && classe != "Progman" {
        return;
    }
    // try_lock acceptable : seul le thread principal ecrit dans la liste,
    // et il ne peut pas etre en train d'ecrire pendant que la callback
    // s'execute (la callback est livree via GetMessage du meme thread).
    if let Ok(targets) = RAISE_TARGETS.try_lock() {
        for &hwnd_raw in targets.iter() {
            raise_host(HWND(hwnd_raw as *mut core::ffi::c_void));
        }
    }
}

/// Hook WinEvent actif tant qu'au moins une session video est en cours.
/// Contient le HWND de la session proprietaire (pour le retirer de la liste
/// au Drop) et le handle du hook (partage, desinstalle seulement quand la
/// liste est vide).
pub struct RaiseHook {
    hwnd_raw: isize,
}

impl Drop for RaiseHook {
    fn drop(&mut self) {
        // lock bloquant acceptable : Drop est appele sur le thread principal
        // hors callback WinEvent (via kill() ou destruction du Vec de sessions) ;
        // jamais depuis raise_event_proc qui utilise try_lock.
        if let Ok(mut targets) = RAISE_TARGETS.lock() {
            if liste_retirer(&mut targets, self.hwnd_raw) {
                // Liste vide : desinstaller le hook global.
                let handle = HOOK_HANDLE.swap(0, Ordering::Relaxed);
                if handle != 0 {
                    unsafe {
                        let _ = UnhookWinEvent(HWINEVENTHOOK(handle as *mut core::ffi::c_void));
                    }
                }
            }
        }
    }
}

/// Installe un hook WinEvent hors-contexte, scope au process d'explorer, qui
/// re-raise `host` des que le WorkerW du fond est recree/montre/reordonne.
///
/// A appeler depuis un thread qui pompe des messages (thread principal egui) :
/// les evenements WINEVENT_OUTOFCONTEXT sont delivres via la boucle de
/// messages du thread installateur. Renvoie None si Progman est introuvable
/// ou si l'installation echoue (le polling existant reste alors le seul
/// mecanisme, comportement anterieur).
pub fn install_raise_hook(host: HWND) -> Option<RaiseHook> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), PCWSTR::null()).ok()?;
        let mut pid = 0u32;
        let _ = GetWindowThreadProcessId(progman, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let hwnd_raw = host.0 as usize as isize;
        let doit_installer = {
            let mut targets = RAISE_TARGETS.lock().ok()?;
            liste_ajouter(&mut targets, hwnd_raw)
        };
        if doit_installer {
            // Premiere session : installer le hook global.
            // Plage CREATE(0x8000)..REORDER(0x8004) : DESTROY/HIDE recus mais
            // filtres par evenement_declenche_raise.
            let hook = SetWinEventHook(
                EVENT_OBJECT_CREATE,
                EVENT_OBJECT_REORDER,
                None,
                Some(raise_event_proc),
                pid,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
            if hook.is_invalid() {
                // Echec : retirer le HWND qu'on vient d'ajouter.
                if let Ok(mut targets) = RAISE_TARGETS.lock() {
                    liste_retirer(&mut targets, hwnd_raw);
                }
                return None;
            }
            HOOK_HANDLE.store(hook.0 as usize as isize, Ordering::Relaxed);
        }
        Some(RaiseHook { hwnd_raw })
    }
}

/// Indique si `hwnd` a au moins une fenetre enfant.
///
/// Sert au watchdog de fenetre manquante : l'hote video doit recevoir mpv
/// comme enfant (via --wid) tres vite apres son lancement ; l'absence
/// prolongee d'enfant signale que mpv est bloque avant d'avoir cree sa
/// fenetre (fichier illisible, I/O bloquee). No-op (renvoie false) sur un
/// handle invalide.
pub fn hote_a_enfant(hwnd: HWND) -> bool {
    if hwnd.is_invalid() || hwnd == HWND::default() {
        return false;
    }
    unsafe { GetWindow(hwnd, GW_CHILD).is_ok() }
}

/// Detruit la fenetre hote. Sans effet si hwnd est invalide ou deja detruit.
pub fn destroy_host(hwnd: HWND) {
    if !hwnd.is_invalid() && hwnd != HWND::default() {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, OBJID_CLIENT,
    };

    #[test]
    fn liste_ajouter_premiere_insertion_indique_hook_a_installer() {
        let mut v: Vec<isize> = Vec::new();
        let doit_installer = liste_ajouter(&mut v, 42);
        assert!(doit_installer);
        assert_eq!(v, vec![42]);
    }

    #[test]
    fn liste_ajouter_deuxieme_insertion_ne_reinstalle_pas_le_hook() {
        let mut v: Vec<isize> = vec![42];
        let doit_installer = liste_ajouter(&mut v, 99);
        assert!(!doit_installer);
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn liste_ajouter_doublon_ignore() {
        let mut v: Vec<isize> = vec![42];
        liste_ajouter(&mut v, 42);
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn liste_retirer_dernier_element_indique_hook_a_desinstaller() {
        let mut v: Vec<isize> = vec![42];
        let doit_desinstaller = liste_retirer(&mut v, 42);
        assert!(doit_desinstaller);
        assert!(v.is_empty());
    }

    #[test]
    fn liste_retirer_non_dernier_ne_desinstalle_pas_le_hook() {
        let mut v: Vec<isize> = vec![42, 99];
        let doit_desinstaller = liste_retirer(&mut v, 42);
        assert!(!doit_desinstaller);
        assert_eq!(v, vec![99]);
    }

    #[test]
    fn liste_retirer_element_absent_laisse_liste_inchangee() {
        let mut v: Vec<isize> = vec![42];
        let doit_desinstaller = liste_retirer(&mut v, 99);
        assert!(!doit_desinstaller);
        assert_eq!(v, vec![42]);
    }

    #[test]
    fn doit_raiser_hote_au_dessus_du_fond_est_no_op() {
        // DefView -> hote -> WorkerW : l'hote couvre deja le fond, ne pas toucher.
        assert!(!doit_raiser([Frere::Hote, Frere::WorkerW].into_iter()));
    }

    #[test]
    fn doit_raiser_fond_au_dessus_de_l_hote_declenche_le_raise() {
        // DefView -> WorkerW -> hote : le fond recouvre l'hote, re-raiser.
        assert!(doit_raiser([Frere::WorkerW, Frere::Hote].into_iter()));
    }

    #[test]
    fn doit_raiser_autre_hote_entre_defview_et_hote_est_no_op() {
        // Deux videos : DefView -> hote B (autre) -> hote A -> WorkerW.
        // L'hote A est au-dessus du fond meme s'il n'est pas juste sous
        // DefView : ne pas re-raiser, sinon A et B se permutent en boucle
        // (chaque SetWindowPos declenche un REORDER qui rappelle le hook).
        assert!(!doit_raiser(
            [Frere::Autre, Frere::Hote, Frere::WorkerW].into_iter()
        ));
    }

    #[test]
    fn doit_raiser_hote_absent_declenche_le_raise() {
        // Hote non rencontre dans la chaine : le replacer par prudence.
        assert!(doit_raiser([Frere::Autre, Frere::WorkerW].into_iter()));
        assert!(doit_raiser(std::iter::empty()));
    }

    #[test]
    fn doit_raiser_hote_sans_workerw_est_no_op() {
        // WorkerW du fond transitoirement absent (detruit par explorer) :
        // rien ne peut recouvrir l'hote, ne pas toucher.
        assert!(!doit_raiser([Frere::Autre, Frere::Hote].into_iter()));
    }

    #[test]
    fn compteur_sessions_actives() {
        // Les statics sont partages entre tests paralleles : on repart de 0 en
        // forcant le compteur a zero avant la sequence (isolation manuelle).
        SESSIONS_ACTIVES.store(0, Ordering::Relaxed);

        // Au depart : aucune session active.
        assert!(!hote_deja_actif());

        // Apres une premiere session : actif.
        session_demarree();
        assert!(hote_deja_actif());

        // Apres une deuxieme session : toujours actif.
        session_demarree();
        assert!(hote_deja_actif());

        // Retrait d'une session sur deux : toujours actif.
        session_terminee();
        assert!(hote_deja_actif());

        // Retrait de la derniere session : plus aucune session.
        session_terminee();
        assert!(!hote_deja_actif());

        // Appel excedentaire : ne panique pas, reste a zero.
        session_terminee();
        assert!(!hote_deja_actif());
    }

    #[test]
    fn evenement_declenche_raise_filtre_les_evenements() {
        // CREATE/SHOW/REORDER d'une fenetre elle-meme (OBJID_WINDOW=0,
        // CHILDID_SELF=0) doivent declencher un re-raise.
        assert!(evenement_declenche_raise(EVENT_OBJECT_CREATE, 0, 0));
        assert!(evenement_declenche_raise(EVENT_OBJECT_SHOW, 0, 0));
        assert!(evenement_declenche_raise(EVENT_OBJECT_REORDER, 0, 0));
        // DESTROY et HIDE ne changent pas le recouvrement : pas de raise.
        assert!(!evenement_declenche_raise(EVENT_OBJECT_DESTROY, 0, 0));
        assert!(!evenement_declenche_raise(EVENT_OBJECT_HIDE, 0, 0));
        // Objet non-fenetre (zone cliente) ou enfant d'accessibilite : ignore.
        assert!(!evenement_declenche_raise(
            EVENT_OBJECT_CREATE,
            OBJID_CLIENT.0,
            0
        ));
        assert!(!evenement_declenche_raise(EVENT_OBJECT_CREATE, 0, 1));
    }
}
