use std::path::PathBuf;

/// Dossier de donnees utilisateur : %APPDATA%\WallpaperRotator\.
/// Cree le dossier s'il n'existe pas encore. Fallback sur le dossier courant
/// si APPDATA est absent (environnement tres degrade).
pub(crate) fn appdata_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("WallpaperRotator");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Chemin canonique dans %APPDATA%, avec migration transparente depuis
/// l'ancien emplacement (a cote de l'exe). La copie est non-destructive :
/// l'ancien fichier est conserve pour ne pas casser les installations existantes.
pub(crate) fn appdata_path(filename: &str) -> PathBuf {
    let new = appdata_dir().join(filename);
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

/// Chemin du fichier de config (%APPDATA%\WallpaperRotator\config.json).
pub(crate) fn config_path() -> PathBuf {
    appdata_path("config.json")
}

/// Chemin du fichier d'etat (%APPDATA%\WallpaperRotator\state.json).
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
