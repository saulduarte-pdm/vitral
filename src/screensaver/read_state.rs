//! Lecture seule de l'amorce et des écrans exclus.
//!
//! N'appelle pas `paths::state_path` : ce chemin peut copier un ancien
//! fichier. Ici on lit, on ne crée rien, on n'écrit rien.

use std::path::{Path, PathBuf};

/// Données lues pour construire le lot. `state.json` n'est pas modifié.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Persisted {
    pub amorce: Vec<PathBuf>,
    pub disabled_screens: Vec<usize>,
}

pub(crate) fn load_readonly() -> Persisted {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    load_from(&base)
}

pub(crate) fn load_from(base: &Path) -> Persisted {
    let state_path = existing_data_file(base, "state.json");
    let config_path = existing_data_file(base, "config.json");
    let amorce = crate::state::State::load(&state_path).amorce;
    let disabled_screens = crate::config::Config::load(&config_path).disabled_screens;
    Persisted {
        amorce,
        disabled_screens,
    }
}

fn existing_data_file(base: &Path, name: &str) -> PathBuf {
    let current = base.join("Vitral").join(name);
    if current.is_file() {
        return current;
    }
    let legacy = base.join("WallpaperRotator").join(name);
    if legacy.is_file() {
        return legacy;
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_amorce_does_not_change_state_json() {
        let base =
            std::env::temp_dir().join(format!("vitral-veille-lecture-{}", std::process::id()));
        let dir = base.join("Vitral");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("state.json");
        let json = r#"{"seen":["C:/deja.jpg"],"amorce":["C:/amorce.jpg","C:/autre.png"]}"#;
        std::fs::write(&path, json).unwrap();
        let before = std::fs::read(&path).unwrap();

        let loaded = load_from(&base);

        assert_eq!(
            loaded.amorce,
            vec![
                PathBuf::from("C:/amorce.jpg"),
                PathBuf::from("C:/autre.png")
            ]
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let _ = std::fs::remove_dir_all(&base);
    }
}
