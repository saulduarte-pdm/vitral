//! Opérations shell Windows : envoi à la Corbeille et ouverture dans la
//! visionneuse par défaut. Aucune image n'est décodée côté application ;
//! le shell s'en charge.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Storage::EnhancedStorage::PKEY_Media_Duration;
use windows::Win32::UI::Shell::{
    IShellItem2, SHCreateItemFromParsingName, SHFileOperationW, ShellExecuteW, FOF_ALLOWUNDO,
    FOF_NOCONFIRMATION, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Envoie `path` à la Corbeille (réversible). `pFrom` doit être terminé par un
/// double caractère nul.
pub fn recycle(path: &Path) -> windows::core::Result<()> {
    let mut from: Vec<u16> = path.as_os_str().encode_wide().collect();
    from.push(0);
    from.push(0);
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT).0 as u16,
        ..Default::default()
    };
    let rc = unsafe { SHFileOperationW(&mut op) };
    if rc == 0 {
        Ok(())
    } else {
        Err(windows::core::Error::from_hresult(windows::core::HRESULT(
            rc,
        )))
    }
}

/// Ouvre `path` dans l'application associée (visionneuse d'images par défaut).
pub fn open_in_viewer(path: &Path) {
    let file: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let _ = ShellExecuteW(
            HWND::default(),
            w!("open"),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Lit la duree d'un fichier media via la propriete Shell System.Media.Duration.
///
/// Retourne la duree en secondes entieres, ou None si la propriete est
/// indisponible (fichier absent, format non reconnu, erreur COM).
/// COM doit etre initialise sur le thread appelant.
pub fn media_duration_secs(path: &Path) -> Option<u64> {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let item: IShellItem2 = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
        let duration_100ns: u64 = item.GetUInt64(&PKEY_Media_Duration).ok()?;
        Some(duration_100ns / 10_000_000)
    }
}
