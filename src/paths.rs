use std::path::{Path, PathBuf};

/// Nom du dossier de donnees courant, sous %APPDATA%.
const DATA_DIR_NAME: &str = "Vitral";
/// Nom de l'ancien dossier de donnees (avant renommage en "Vitral"), conserve
/// uniquement pour la migration transparente des installations existantes.
const LEGACY_DATA_DIR_NAME: &str = "WallpaperRotator";

/// Dossier parent des donnees utilisateur (%APPDATA%). Fallback sur le dossier
/// courant si APPDATA est absent (environnement tres degrade).
fn appdata_base() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Coeur testable de la resolution de chemin, `base` etant le dossier parent
/// (typiquement %APPDATA%, injecte en parametre pour les tests).
///
/// Garantit l'existence de `base/Vitral/`. Si `base/Vitral/<filename>` n'existe
/// pas et que le fichier existe dans l'ancien dossier de donnees (LEGACY_DATA_DIR_NAME),
/// migre par copie non-destructive : l'ancien fichier est conserve, pour ne pas
/// casser les installations existantes tant que la migration n'est pas confirmee.
fn appdata_path_in(base: &Path, filename: &str) -> PathBuf {
    let new_dir = base.join(DATA_DIR_NAME);
    let _ = std::fs::create_dir_all(&new_dir);
    let new = new_dir.join(filename);
    if !new.exists() {
        let old = base.join(LEGACY_DATA_DIR_NAME).join(filename);
        if old.exists() {
            let _ = std::fs::copy(&old, &new);
        }
    }
    new
}

/// Chemin canonique dans %APPDATA%, avec migration transparente depuis
/// l'ancien dossier de donnees (voir LEGACY_DATA_DIR_NAME), puis, si toujours
/// absent, repli sur l'ancien emplacement a cote de l'exe (installations
/// pre-APPDATA).
pub(crate) fn appdata_path(filename: &str) -> PathBuf {
    let new = appdata_path_in(&appdata_base(), filename);
    if !new.exists() {
        if let Some(old) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join(filename)))
        {
            if old.exists() {
                let _ = std::fs::copy(&old, &new);
            }
        }
    }
    new
}

/// Chemin du fichier de config (%APPDATA%\Vitral\config.json).
pub(crate) fn config_path() -> PathBuf {
    appdata_path("config.json")
}

/// Chemin du fichier d'etat (%APPDATA%\Vitral\state.json).
pub(crate) fn state_path() -> PathBuf {
    appdata_path("state.json")
}

/// PNG noir 1x1 embarque, utilise pour noircir UN ecran via set_wallpaper.
/// IDesktopWallpaper n'offre pas de noir par ecran (Enable(false) est global) ;
/// on pose donc une image noire minimale sur l'ecran concerne.
pub(crate) const BLACK_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x01, 0x73, 0x52, 0x47, 0x42, 0x00, 0xAE, 0xCE, 0x1C, 0xE9, 0x00, 0x00,
    0x00, 0x04, 0x67, 0x41, 0x4D, 0x41, 0x00, 0x00, 0xB1, 0x8F, 0x0B, 0xFC, 0x61, 0x05, 0x00, 0x00,
    0x00, 0x09, 0x70, 0x48, 0x59, 0x73, 0x00, 0x00, 0x0E, 0xC3, 0x00, 0x00, 0x0E, 0xC3, 0x01, 0xC7,
    0x6F, 0xA8, 0x64, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x18, 0x57, 0x63, 0x60, 0x60,
    0x60, 0xF8, 0x0F, 0x00, 0x01, 0x04, 0x01, 0x00, 0x70, 0x20, 0x65, 0x0B, 0x00, 0x00, 0x00, 0x00,
    0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

/// Chemin de l'image noire, ecrite a la demande dans le dossier d'etat.
/// Renvoie None si l'ecriture echoue (l'ecran garde alors son image).
pub(crate) fn black_image_path() -> Option<PathBuf> {
    let path = appdata_path("noir.png");
    if !path.exists() {
        std::fs::write(&path, BLACK_PNG).ok()?;
    }
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Genere un dossier de base temporaire unique (sans dependance externe),
    /// pour simuler %APPDATA% sans toucher au vrai profil utilisateur.
    fn temp_base(tag: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("wr_paths_{tag}_{}_{n}", std::process::id()))
    }

    #[test]
    fn migre_depuis_l_ancien_dossier_en_conservant_l_original() {
        let base = temp_base("migre");
        let old_dir = base.join(LEGACY_DATA_DIR_NAME);
        std::fs::create_dir_all(&old_dir).unwrap();
        let old_file = old_dir.join("config.json");
        std::fs::write(&old_file, b"contenu-ancien").unwrap();

        let new = appdata_path_in(&base, "config.json");

        assert_eq!(new, base.join(DATA_DIR_NAME).join("config.json"));
        assert!(new.exists(), "le fichier doit avoir ete migre");
        assert_eq!(std::fs::read(&new).unwrap(), b"contenu-ancien");
        assert!(old_file.exists(), "l'ancien fichier doit etre conserve");
        assert_eq!(std::fs::read(&old_file).unwrap(), b"contenu-ancien");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn ne_migre_pas_si_le_nouveau_fichier_existe_deja() {
        let base = temp_base("no_overwrite");
        let old_dir = base.join(LEGACY_DATA_DIR_NAME);
        std::fs::create_dir_all(&old_dir).unwrap();
        std::fs::write(old_dir.join("config.json"), b"contenu-ancien").unwrap();

        let new_dir = base.join(DATA_DIR_NAME);
        std::fs::create_dir_all(&new_dir).unwrap();
        std::fs::write(new_dir.join("config.json"), b"contenu-nouveau").unwrap();

        let new = appdata_path_in(&base, "config.json");

        assert_eq!(
            std::fs::read(&new).unwrap(),
            b"contenu-nouveau",
            "le nouveau fichier ne doit pas etre ecrase"
        );

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn cree_le_dossier_vitral_sans_erreur_quand_rien_n_existe() {
        let base = temp_base("aucun");

        let new = appdata_path_in(&base, "config.json");

        assert_eq!(new, base.join(DATA_DIR_NAME).join("config.json"));
        assert!(!new.exists(), "aucun fichier ne doit avoir ete cree");
        assert!(
            base.join(DATA_DIR_NAME).is_dir(),
            "le dossier Vitral doit avoir ete cree"
        );

        let _ = std::fs::remove_dir_all(&base);
    }
}
