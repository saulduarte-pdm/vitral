//! Persistance de l'historique des images deja affichees.
//!
//! Fichier distinct de la configuration : il change a chaque fond applique,
//! alors que `config.json` n'est ecrit que sur action utilisateur. L'isoler
//! garde la config propre et l'etat robuste au crash.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Etat persiste : ensemble des images deja affichees au moins une fois.
// Pas encore cable a l'App ; le cablage est prevu dans la tache suivante.
#[allow(dead_code)]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Chemins des images deja affichees (vues), serialises en liste.
    #[serde(default)]
    pub seen: Vec<PathBuf>,
}

#[allow(dead_code)]
impl State {
    /// Charge l'etat depuis `path`, ou renvoie un etat vide si le fichier est
    /// absent ou invalide.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Ecrit l'etat sur disque. Appelee apres chaque fond applique et apres
    /// une reinitialisation.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Genere un chemin de fichier temporaire unique (sans dependance externe).
    fn temp_path(tag: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("wr_state_{tag}_{}_{n}.json", std::process::id()))
    }

    #[test]
    fn round_trip_preserve_les_donnees() {
        let path = temp_path("roundtrip");
        let state = State {
            seen: vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("D:/b/y.png")],
        };
        state.save(&path).unwrap();
        let loaded = State::load(&path);
        assert_eq!(state, loaded);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fichier_absent_renvoie_vide() {
        let path = temp_path("absent");
        let _ = std::fs::remove_file(&path); // garantit l'absence
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        assert_eq!(loaded, State::default());
    }

    #[test]
    fn fichier_invalide_renvoie_vide() {
        let path = temp_path("invalide");
        std::fs::write(&path, "ceci n'est pas du json").unwrap();
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_seen_migre_vers_vide() {
        let path = temp_path("migr");
        std::fs::write(&path, "{}").unwrap();
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        let _ = std::fs::remove_file(&path);
    }
}
