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

/// Construit l'argument unique attendu par `explorer.exe` pour selectionner
/// `path` dans une fenetre d'explorateur : `/select,<chemin>`.
///
/// Fonction pure (testable) : explorer.exe exige que `/select,` et le chemin
/// forment UN SEUL argument (pas deux arguments separes) -- c'est une
/// exigence de cet executable, pas un detail de style.
///
/// Les barres obliques sont converties en ANTISLASH : explorer.exe ne
/// selectionne rien sur un chemin en `/`, il ouvre le dossier Documents sans
/// signaler d'erreur. Les chemins issus du scan portent deja des antislash
/// sous Windows, mais rien ne l'impose (un dossier saisi ou migre peut porter
/// des `/`, et Rust les accepte partout ailleurs), donc la normalisation est
/// faite ici plutot que supposee chez l'appelant.
pub fn argument_select(path: &Path) -> String {
    format!("/select,{}", path.display().to_string().replace('/', "\\"))
}

/// Ouvre l'explorateur Windows avec `path` SELECTIONNE (voir `argument_select`).
///
/// explorer.exe renvoie un code de sortie NON NUL meme en cas de succes (ceci
/// est documente comme un comportement connu de cet executable) : le code de
/// retour n'est donc jamais traite comme une erreur ici. Seul un echec de
/// LANCEMENT du processus (executable introuvable, etc.) est journalise.
///
/// `#[allow(dead_code)]` : livree par ce lot, pas encore appelee (le cablage
/// du sous-menu d'actions d'historique est le lot suivant).
#[allow(dead_code)]
pub fn reveal_in_explorer(path: &Path) {
    let arg = argument_select(path);
    if let Err(e) = std::process::Command::new("explorer.exe").arg(arg).spawn() {
        crate::diag::log(&format!("reveal_in_explorer echoue: {e}"));
    }
}

#[cfg(test)]
mod argument_select_tests {
    use super::argument_select;
    use std::path::Path;

    #[test]
    fn chemin_simple() {
        assert_eq!(
            argument_select(Path::new("C:/images/a.jpg")),
            "/select,C:\\images\\a.jpg"
        );
    }

    #[test]
    fn chemin_avec_espaces() {
        assert_eq!(
            argument_select(Path::new("C:/mes images/a b.jpg")),
            "/select,C:\\mes images\\a b.jpg"
        );
    }

    #[test]
    fn chemin_deja_en_antislash_inchange() {
        // Cas normal : les chemins issus du scan portent deja des antislash.
        assert_eq!(
            argument_select(Path::new("C:\\images\\a.jpg")),
            "/select,C:\\images\\a.jpg"
        );
    }

    #[test]
    fn chemin_vide() {
        assert_eq!(argument_select(Path::new("")), "/select,");
    }
}
