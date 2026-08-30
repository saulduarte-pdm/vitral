use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use windows::Win32::UI::WindowsAndMessaging::CharUpperBuffW;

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

/// Dossier `%APPDATA%\Vitral` (créé par `appdata_path`).
pub(crate) fn data_dir() -> PathBuf {
    appdata_path("config.json")
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(appdata_base)
}

/// Pose ou retire `FILE_ATTRIBUTE_NOT_CONTENT_INDEXED` sur `dir`, selon
/// `exclu` (hors indexation Windows Search ; aide à rester hors synchro
/// OneDrive). Coeur commun de `appliquer_hors_cloud` et `retirer_hors_cloud` :
/// meme lecture `GetFileAttributesW`, seul le sens du bit change.
fn regler_indexation(dir: &Path, exclu: bool) {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetFileAttributesW, SetFileAttributesW, FILE_ATTRIBUTE_NOT_CONTENT_INDEXED,
        FILE_FLAGS_AND_ATTRIBUTES, INVALID_FILE_ATTRIBUTES,
    };
    let mut wide: Vec<u16> = dir.as_os_str().encode_wide().collect();
    wide.push(0);
    unsafe {
        let attrs = GetFileAttributesW(PCWSTR(wide.as_ptr()));
        if attrs == INVALID_FILE_ATTRIBUTES {
            return;
        }
        let nouveaux = if exclu {
            FILE_FLAGS_AND_ATTRIBUTES(attrs) | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED
        } else {
            FILE_FLAGS_AND_ATTRIBUTES(attrs) & !FILE_ATTRIBUTE_NOT_CONTENT_INDEXED
        };
        let _ = SetFileAttributesW(PCWSTR(wide.as_ptr()), nouveaux);
    }
}

/// Pose `FILE_ATTRIBUTE_NOT_CONTENT_INDEXED` sur le dossier de données
/// (hors indexation Windows Search ; aide à rester hors synchro OneDrive).
pub(crate) fn appliquer_hors_cloud(dir: &Path) {
    regler_indexation(dir, true);
}

/// Retire `FILE_ATTRIBUTE_NOT_CONTENT_INDEXED` du dossier de données :
/// symetrique de `appliquer_hors_cloud`, pour que decocher la case
/// correspondante (bande SYNCHRONISATION de l'onglet Avance) remette
/// vraiment le dossier dans l'indexation, au lieu de se contenter d'arreter
/// de le repousser.
pub(crate) fn retirer_hors_cloud(dir: &Path) {
    regler_indexation(dir, false);
}

/// Construit une cle de comparaison de chemin, insensible a la casse et
/// sans perte, utilisable pour deduplication et tri.
///
/// On n'utilise volontairement PAS `to_string_lossy()` : cette methode
/// remplace toute unite UTF-16 invalide (surrogate isolee) par U+FFFD, donc
/// deux chemins reellement distincts peuvent produire la meme chaine et se
/// faire ecraser au dedoublonnage. On travaille directement sur les unites
/// UTF-16 natives (`encode_wide`), qui representent le chemin exactement
/// comme Windows le voit, sans conversion susceptible de perdre de
/// l'information.
///
/// On n'utilise pas non plus `str::to_lowercase()` : ce repli de casse suit
/// les regles Unicode de Rust, qui ne correspondent pas forcement a celles
/// que Windows applique pour l'insensibilite a la casse du systeme de
/// fichiers (NTFS/ReFS). On utilise donc `CharUpperBuffW`, la fonction de
/// l'OS elle-meme, pour rester coherent avec le comportement reel du
/// systeme de fichiers, y compris pour des dossiers non-ASCII (accents,
/// cyrillique, grec, CJK, etc.).
///
/// En plus du repli de casse, la cle normalise les separateurs (`/` devient
/// `\`) et retire une eventuelle barre oblique finale (sauf si le chemin
/// est une racine comme `C:\`, pour ne pas le transformer en `C:`), afin que
/// `C:\Photos`, `C:/Photos` et `C:\Photos\` produisent la meme cle.
pub(crate) fn cle_comparaison(path: &Path) -> Vec<u16> {
    let mut key: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .map(|u| {
            if u == u16::from(b'/') {
                u16::from(b'\\')
            } else {
                u
            }
        })
        .collect();

    while key.last() == Some(&u16::from(b'\\'))
        && key.len() > 1
        && key[key.len() - 2] != u16::from(b':')
    {
        key.pop();
    }

    if !key.is_empty() {
        unsafe {
            CharUpperBuffW(&mut key);
        }
    }

    key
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

    #[test]
    fn les_deux_fichiers_persistes_gardent_leur_nom_et_leur_dossier() {
        // Filet de compatibilite persistee (phase 1 du chantier de remise en
        // ordre) : ce test doit echouer si un fichier persistant change de nom
        // ou d'emplacement. Le pendant sur les CHAMPS de ces fichiers vit dans
        // `src/config.rs` et `src/state.rs` (modules
        // `tests_persistance_0_15_1`).
        let base = temp_base("noms_persistes");

        let cfg = appdata_path_in(&base, "config.json");
        let st = appdata_path_in(&base, "state.json");

        assert_eq!(cfg.file_name().unwrap(), "config.json");
        assert_eq!(st.file_name().unwrap(), "state.json");
        assert_eq!(cfg.parent().unwrap().file_name().unwrap(), DATA_DIR_NAME);
        assert_eq!(st.parent().unwrap().file_name().unwrap(), DATA_DIR_NAME);
        assert_eq!(DATA_DIR_NAME, "Vitral");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn data_dir_est_le_dossier_vitral_sous_appdata() {
        let dir = data_dir();
        assert_eq!(dir.file_name().unwrap(), DATA_DIR_NAME);
        assert_eq!(dir.join("config.json"), config_path());
    }

    #[test]
    fn cle_comparaison_insensible_a_la_casse_ascii() {
        assert_eq!(
            cle_comparaison(Path::new(r"C:\Photos")),
            cle_comparaison(Path::new(r"c:\photos"))
        );
    }

    #[test]
    fn cle_comparaison_insensible_a_la_casse_non_ascii() {
        assert_eq!(
            cle_comparaison(Path::new(r"C:\Été")),
            cle_comparaison(Path::new(r"C:\été"))
        );
    }

    #[test]
    fn cle_comparaison_insensible_a_la_casse_cyrillique() {
        assert_eq!(
            cle_comparaison(Path::new(r"C:\ФОТО")),
            cle_comparaison(Path::new(r"C:\фото"))
        );
    }

    #[test]
    fn cle_comparaison_normalise_les_separateurs() {
        assert_eq!(
            cle_comparaison(Path::new("C:/Photos")),
            cle_comparaison(Path::new(r"C:\Photos"))
        );
    }

    #[test]
    fn cle_comparaison_ignore_la_barre_finale() {
        assert_eq!(
            cle_comparaison(Path::new(r"C:\Photos\")),
            cle_comparaison(Path::new(r"C:\Photos"))
        );
    }

    #[test]
    fn cle_comparaison_ne_reduit_pas_une_racine() {
        let racine = cle_comparaison(Path::new(r"C:\"));
        let expected: Vec<u16> = "C:\\".encode_utf16().collect();
        assert_eq!(racine, expected);
    }

    #[test]
    fn cle_comparaison_distingue_des_chemins_differents() {
        assert_ne!(
            cle_comparaison(Path::new(r"C:\Photos")),
            cle_comparaison(Path::new(r"C:\Videos"))
        );
    }

    #[test]
    fn cle_comparaison_distingue_ce_que_to_string_lossy_confond() {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;

        // Deux surrogates isolees distinctes (0xD800 et 0xD801) sont toutes
        // deux invalides en UTF-16 et sont donc remplacees par le meme
        // caractere de remplacement U+FFFD par to_string_lossy : deux chemins
        // reellement distincts deviennent alors indistinguables si on compare
        // sur la representation lossy.
        let a = OsString::from_wide(&[b'C' as u16, b':' as u16, b'\\' as u16, 0xD800]);
        let b = OsString::from_wide(&[b'C' as u16, b':' as u16, b'\\' as u16, 0xD801]);
        let path_a = PathBuf::from(a);
        let path_b = PathBuf::from(b);

        assert_eq!(
            path_a.to_string_lossy().to_lowercase(),
            path_b.to_string_lossy().to_lowercase(),
            "hypothese du test : la conversion lossy doit confondre les deux chemins"
        );
        assert_ne!(
            cle_comparaison(&path_a),
            cle_comparaison(&path_b),
            "cle_comparaison doit distinguer des chemins reellement differents"
        );
    }
}
