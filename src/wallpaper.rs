//! Wrapper COM autour de `IDesktopWallpaper` pour l'assignation par moniteur.
//!
//! Le décodage des images est entièrement délégué au shell Windows :
//! l'application ne charge jamais d'image en RAM.

use std::path::Path;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::UI::Shell::{
    DesktopWallpaper, IDesktopWallpaper, DESKTOP_WALLPAPER_POSITION, DWPOS_FIT,
};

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
        let dw: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
        let _ = dw.SetPosition(DESKTOP_WALLPAPER_POSITION(DWPOS_FIT.0));
        let count = dw.GetMonitorDevicePathCount()?;
        Ok((dw, count))
    }
}

/// Définit l'image `path` sur le moniteur d'index `monitor_index`.
///
/// `dw` est l'instance COM partagée. Le chemin est converti en chaîne
/// large (UTF-16) pour l'API Win32.
pub fn set_wallpaper(
    dw: &IDesktopWallpaper,
    monitor_index: u32,
    path: &Path,
) -> windows::core::Result<()> {
    unsafe {
        let monitor_id = dw.GetMonitorDevicePathAt(monitor_index)?;
        let wide = HSTRING::from(path.as_os_str());
        dw.SetWallpaper(PCWSTR(monitor_id.as_ptr()), &wide)?;
    }
    Ok(())
}

/// Rectangle (coordonnées virtuelles) du moniteur d'index `index`.
///
/// Sert à afficher la résolution de chaque écran dans le panneau de revue.
pub fn monitor_rect(dw: &IDesktopWallpaper, index: u32) -> windows::core::Result<RECT> {
    unsafe {
        let id = dw.GetMonitorDevicePathAt(index)?;
        dw.GetMonitorRECT(PCWSTR(id.as_ptr()))
    }
}
