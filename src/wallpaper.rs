//! Wrapper COM autour de `IDesktopWallpaper` pour l'assignation par moniteur.
//!
//! Le décodage des images est entièrement délégué au shell Windows :
//! l'application ne charge jamais d'image en RAM.

use std::path::Path;
use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{BOOL, RECT};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};
use windows::Win32::UI::Shell::{
    DesktopWallpaper, IDesktopWallpaper, DESKTOP_WALLPAPER_POSITION, DWPOS_FIT,
};

/// Ouvre `IDesktopWallpaper` sans modifier le bureau.
///
/// La veille s'en sert pour lire les rectangles. `create_desktop_wallpaper`
/// applique en plus la position `DWPOS_FIT` : la veille ne doit pas passer
/// par là, sinon le fond déjà posé changerait d'échelle.
///
/// # Sécurité
/// COM doit avoir été initialisé sur le thread appelant (`CoInitializeEx`).
pub fn open_desktop_wallpaper() -> windows::core::Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}

/// Crée l'instance `IDesktopWallpaper` et renvoie le nombre de moniteurs.
///
/// Applique au passage la position `DWPOS_FIT` : Windows met l'image à
/// l'échelle de l'écran en conservant le ratio (image entière visible,
/// centrée), sans recadrage. Le scaling est entièrement délégué au shell.
///
/// # Sécurité
/// COM doit avoir été initialisé sur le thread appelant (`CoInitializeEx`).
pub fn create_desktop_wallpaper() -> windows::core::Result<(IDesktopWallpaper, u32)> {
    unsafe {
        let dw = open_desktop_wallpaper()?;
        let _ = dw.SetPosition(DESKTOP_WALLPAPER_POSITION(DWPOS_FIT.0));
        let count = dw.GetMonitorDevicePathCount()?;
        Ok((dw, count))
    }
}

/// Libere une chaine allouee par le shell et renvoyee par COM.
///
/// `IDesktopWallpaper::GetMonitorDevicePathAt` et `GetWallpaper` renvoient des
/// `PWSTR` alloues par le shell avec `CoTaskMemAlloc` : windows-rs ne les
/// enveloppe dans aucun type RAII, c'est a l'appelant de les rendre. Sans cet
/// appel, chaque interrogation du shell fuit quelques dizaines d'octets --
/// invisible a l'unite, mais ces appels ont lieu a chaque frame (topologie des
/// ecrans) et a chaque rotation : la memoire du processus grimpait sans fin
/// pendant les longues sessions.
///
/// # Securite
/// `p` doit provenir d'un appel COM qui transfere la propriete de la memoire a
/// l'appelant, et ne doit plus etre utilise apres cet appel.
unsafe fn liberer_chaine_com(p: PWSTR) {
    if !p.is_null() {
        CoTaskMemFree(Some(p.as_ptr() as *const core::ffi::c_void));
    }
}

/// Renvoie le nombre courant de moniteurs connus du shell.
///
/// A re-interroger a chaque rotation : la topologie d'affichage peut changer
/// pendant l'execution (ecran allume/eteint, branche/debranche). Un compte fige
/// au demarrage laisserait des ecrans hors rotation si la config evolue ensuite.
pub fn monitor_count(dw: &IDesktopWallpaper) -> windows::core::Result<u32> {
    unsafe { dw.GetMonitorDevicePathCount() }
}

/// Echec d'application d'un fond, selon l'etape qui a echoue.
///
/// La distinction est importante pour le cycle : un echec `Monitor` est
/// transitoire (index d'ecran momentanement invalide apres un changement de
/// topologie) et l'image doit pouvoir repasser ; un echec `Image` signifie que
/// le shell ne sait pas decoder/appliquer ce fichier, qui doit alors etre exclu
/// du compteur et de la rotation.
pub enum SetError {
    /// Resolution de l'identifiant moniteur impossible (topologie transitoire).
    Monitor(windows::core::Error),
    /// Le shell n'a pas pu appliquer le fichier (format illisible / corrompu).
    Image(windows::core::Error),
}

/// Définit l'image `path` sur le moniteur d'index `monitor_index`.
///
/// `dw` est l'instance COM partagée. Le chemin est converti en chaîne
/// large (UTF-16) pour l'API Win32. L'erreur renvoyee distingue un probleme de
/// moniteur (transitoire) d'un fichier que le shell refuse (illisible).
pub fn set_wallpaper(
    dw: &IDesktopWallpaper,
    monitor_index: u32,
    path: &Path,
) -> Result<(), SetError> {
    unsafe {
        let monitor_id = dw
            .GetMonitorDevicePathAt(monitor_index)
            .map_err(SetError::Monitor)?;
        let wide = HSTRING::from(path.as_os_str());
        let pose = dw
            .SetWallpaper(PCWSTR(monitor_id.as_ptr()), &wide)
            .map_err(SetError::Image);
        liberer_chaine_com(monitor_id);
        pose?;
    }
    Ok(())
}

/// Pose `path` sur TOUS les moniteurs en un seul appel shell.
///
/// `SetWallpaper` avec un identifiant de moniteur NULL applique l'image a
/// tous les ecrans d'un coup : les fondus DWM demarrent simultanement, la
/// ou une boucle d'appels par moniteur les echelonne visiblement (utilise
/// par le passage au noir global : Arreter, Quitter, epuisement).
pub fn set_wallpaper_all(dw: &IDesktopWallpaper, path: &Path) -> Result<(), SetError> {
    unsafe {
        let wide = HSTRING::from(path.as_os_str());
        dw.SetWallpaper(PCWSTR::null(), &wide)
            .map_err(SetError::Image)?;
    }
    Ok(())
}

/// Relit le fond commun a TOUS les moniteurs (`GetWallpaper(NULL)`).
///
/// Miroir de `set_wallpaper_all` : apres une pose globale, le shell
/// enregistre un fond partage que seul GetWallpaper avec identifiant NULL
/// restitue -- relire le slot d'un moniteur precis peut encore renvoyer
/// l'ancien chemin juste apres la pose, ce qui ferait echouer a tort la
/// verification (et declencherait une recreation COM + re-pose inutiles).
/// Si les moniteurs ont des fonds differents, le shell renvoie une chaine
/// vide : la comparaison echoue alors naturellement.
pub fn get_wallpaper_all(dw: &IDesktopWallpaper) -> windows::core::Result<String> {
    unsafe {
        let wallpaper = dw.GetWallpaper(PCWSTR::null())?;
        let chemin = wallpaper.to_hstring().map(|h| h.to_string_lossy());
        liberer_chaine_com(wallpaper);
        chemin
    }
}

/// Réactive l'affichage des fonds d'écran (`Enable(true)`).
///
/// L'écran noir de l'app est désormais une image noire posée par écran
/// (App::blacken_all_screens) : Enable(false) était un état volatil que
/// Windows annulait (nouvelle instance IDesktopWallpaper au lancement
/// suivant) en réaffichant les dernières images mémorisées. Cet appel reste
/// en ceinture de sécurité au moment d'appliquer un lot, pour réparer un
/// bureau laissé désactivé par une ancienne version ou un crash.
/// Sans effet si l'affichage est déjà actif.
pub fn restore_wallpaper(dw: &IDesktopWallpaper) -> windows::core::Result<()> {
    unsafe {
        dw.Enable(BOOL::from(true))?;
    }
    Ok(())
}

/// Rectangle (coordonnées virtuelles) du moniteur d'index `index`.
///
/// Sert à afficher la résolution de chaque écran dans le panneau de revue.
pub fn monitor_rect(dw: &IDesktopWallpaper, index: u32) -> windows::core::Result<RECT> {
    unsafe {
        let id = dw.GetMonitorDevicePathAt(index)?;
        let rect = dw.GetMonitorRECT(PCWSTR(id.as_ptr()));
        liberer_chaine_com(id);
        rect
    }
}

/// Chemin d'appareil du moniteur d'index `index`, stable tant que le moniteur
/// reste branche au meme port, contrairement a son index.
pub fn monitor_path(dw: &IDesktopWallpaper, index: u32) -> windows::core::Result<String> {
    unsafe {
        let id = dw.GetMonitorDevicePathAt(index)?;
        let chemin = id.to_hstring().map(|h| h.to_string_lossy());
        liberer_chaine_com(id);
        chemin
    }
}

/// Index courant du moniteur dont le chemin d'appareil est `chemin`, `None`
/// s'il n'est plus connecte.
pub fn index_moniteur(dw: &IDesktopWallpaper, chemin: &str) -> Option<usize> {
    let n = monitor_count(dw).ok()?;
    (0..n)
        .find(|&i| monitor_path(dw, i).is_ok_and(|p| p == chemin) && monitor_connected(dw, i))
        .map(|i| i as usize)
}

/// Vrai si le moniteur d'index `index` est reellement connecte.
///
/// Le shell garde dans IDesktopWallpaper les chemins des moniteurs debranches
/// ou eteints (ils comptent dans GetMonitorDevicePathCount), mais
/// GetMonitorRECT echoue alors (E_FAIL). Un tel ecran doit etre saute
/// silencieusement par la rotation, pas traite comme une erreur.
pub fn monitor_connected(dw: &IDesktopWallpaper, index: u32) -> bool {
    monitor_rect(dw, index).is_ok()
}

/// Relit aupres du shell le chemin actuellement enregistre pour le moniteur
/// d'index `monitor_index`.
///
/// Sert a verifier qu'un `set_wallpaper` reussi a bien ete pris en compte :
/// une instance `IDesktopWallpaper` orpheline peut renvoyer S_OK a
/// `SetWallpaper` sans que le shell n'applique reellement le changement.
pub fn get_wallpaper(dw: &IDesktopWallpaper, monitor_index: u32) -> windows::core::Result<String> {
    unsafe {
        let monitor_id = dw.GetMonitorDevicePathAt(monitor_index)?;
        let wallpaper = dw.GetWallpaper(PCWSTR(monitor_id.as_ptr()));
        liberer_chaine_com(monitor_id);
        let wallpaper = wallpaper?;
        let chemin = wallpaper.to_hstring().map(|h| h.to_string_lossy());
        liberer_chaine_com(wallpaper);
        chemin
    }
}

/// Compare deux chemins Windows de maniere insensible a la casse.
///
/// Limite connue : ne normalise ni les separateurs (`/` vs `\`), ni les
/// chemins courts 8.3, ni les liens symboliques ou jonctions ; deux chemins
/// qui designent le meme fichier par des graphies differentes sur ces points
/// seront a tort consideres comme differents. Suffisant ici car les deux
/// chaines comparees proviennent toutes deux du shell Windows (une posee par
/// l'app, une relue via GetWallpaper) et partagent la meme forme.
pub(crate) fn meme_chemin(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// Premier rectangle Win32 qui contient `(x, y)`.
/// Contient ssi `left <= x < right` et `top <= y < bottom`.
pub(crate) fn index_ecran_contenant(rects: &[RECT], x: i32, y: i32) -> Option<usize> {
    rects
        .iter()
        .position(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
}

#[cfg(test)]
mod tests_meme_chemin {
    use super::meme_chemin;

    #[test]
    fn casse_differente_est_egale() {
        assert!(meme_chemin(r"C:\Images\Fond.PNG", r"c:\images\fond.png"));
    }

    #[test]
    fn chemins_differents_ne_sont_pas_egaux() {
        assert!(!meme_chemin(r"C:\Images\Fond1.png", r"C:\Images\Fond2.png"));
    }

    #[test]
    fn chaines_vides_sont_egales() {
        assert!(meme_chemin("", ""));
    }
}

#[cfg(test)]
mod tests_index_ecran_contenant {
    use super::index_ecran_contenant;
    use windows::Win32::Foundation::RECT;

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn point_dans_m0() {
        let rects = [r(0, 0, 1920, 1080)];
        assert_eq!(index_ecran_contenant(&rects, 10, 10), Some(0));
    }

    #[test]
    fn point_dans_m1_bi_ecran() {
        let rects = [r(0, 0, 1920, 1080), r(1920, 0, 3840, 1080)];
        assert_eq!(index_ecran_contenant(&rects, 2000, 100), Some(1));
    }

    #[test]
    fn trou_entre_deux_rects() {
        let rects = [r(0, 0, 1920, 1080), r(2000, 0, 3840, 1080)];
        assert_eq!(index_ecran_contenant(&rects, 1960, 100), None);
    }

    #[test]
    fn bord_droit_exclus() {
        let rects = [r(0, 0, 1920, 1080), r(1920, 0, 3840, 1080)];
        assert_eq!(index_ecran_contenant(&rects, 1920, 100), Some(1));
    }
}
