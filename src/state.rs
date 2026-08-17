//! Persistance de l'historique des images deja affichees.
//!
//! Fichier distinct de la configuration : il change a chaque fond applique,
//! alors que `config.json` n'est ecrit que sur action utilisateur. L'isoler
//! garde la config propre et l'etat robuste au crash.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Etat persiste : ensemble des images deja affichees au moins une fois.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Chemins des images deja affichees (vues), serialises en liste.
    #[serde(default)]
    pub seen: Vec<PathBuf>,
    /// Chemins des images que le shell n'a pas su appliquer (formats illisibles,
    /// fichiers corrompus, videos renommees). Exclues du compteur et de la
    /// rotation jusqu'a "Tout reinitialiser le cycle". Detectees a l'echec
    /// d'application, pas au scan (l'extension seule ne suffit pas a les reperer).
    #[serde(default)]
    pub unreadable: Vec<PathBuf>,
    /// Amorce : les prochains medias que la rotation allait poser au moment
    /// de la derniere ecriture, un par ecran actif a cet instant. Permet au
    /// demarrage suivant de poser un fond immediatement, sans attendre le
    /// scan des dossiers (docs/specs/2026-08-16-amorce-persistee-premiers-fonds.md).
    ///
    /// Ecrite a CHAQUE rotation (pas seulement a la fermeture) : une fermeture
    /// brutale (plantage, extinction Windows, kill) saute toute logique de
    /// fermeture propre, et c'est justement le cas ou l'amorce doit avoir ete
    /// deja persistee pour servir au prochain lancement.
    #[serde(default)]
    pub amorce: Vec<PathBuf>,
    /// Favoris : chemins marques comme favoris par l'utilisateur, quel que
    /// soit le profil actif au moment du marquage. Liste GLOBALE (pas par
    /// profil), comme `seen` et `unreadable` -- coherent avec le fait que le
    /// profil virtuel Favoris (voir `Config::favoris_actif`) n'est pas une
    /// entree de `config.profils` et n'a donc pas de portee propre.
    #[serde(default)]
    pub favoris: Vec<PathBuf>,
    /// Historique par source active (profil reel ou profil virtuel Favoris),
    /// persiste. Voir `src/historique.rs` pour le noyau pur qui lit et ecrit
    /// cette liste, et `App::historique` (`src/main.rs`) pour la forme en
    /// memoire (par ecran) que le lot suivant en tirera.
    #[serde(default)]
    pub historiques: Vec<crate::historique::HistoriqueProfil>,
}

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
        let json = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, &json)?;
        std::fs::rename(&tmp, path)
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
            unreadable: vec![PathBuf::from("C:/a/casse.webp")],
            amorce: vec![PathBuf::from("C:/a/prochaine.jpg")],
            favoris: vec![PathBuf::from("C:/a/favori.jpg")],
            historiques: Vec::new(),
        };
        state.save(&path).unwrap();
        let loaded = State::load(&path);
        assert_eq!(state, loaded);
        assert_eq!(loaded.amorce, vec![PathBuf::from("C:/a/prochaine.jpg")]);
        assert_eq!(loaded.favoris, vec![PathBuf::from("C:/a/favori.jpg")]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_historiques_migre_vers_vide_sans_perdre_les_autres_champs() {
        // Ancien etat (anterieur au chantier historique par profil) : champ
        // absent -> vide, sans perdre seen, unreadable, amorce ni favoris.
        let path = temp_path("migr_historiques");
        std::fs::write(
            &path,
            r#"{"seen":["C:/a/x.jpg"],"unreadable":["C:/a/y.webp"],"amorce":["C:/a/z.jpg"],"favoris":["C:/a/f.jpg"]}"#,
        )
        .unwrap();
        let loaded = State::load(&path);
        assert_eq!(loaded.seen, vec![PathBuf::from("C:/a/x.jpg")]);
        assert_eq!(loaded.unreadable, vec![PathBuf::from("C:/a/y.webp")]);
        assert_eq!(loaded.amorce, vec![PathBuf::from("C:/a/z.jpg")]);
        assert_eq!(loaded.favoris, vec![PathBuf::from("C:/a/f.jpg")]);
        assert!(loaded.historiques.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_les_historiques_avec_les_deux_variantes_de_cle() {
        use crate::historique::{CleHistorique, HistoriqueProfil};
        let path = temp_path("roundtrip_historiques");
        let state = State {
            historiques: vec![
                HistoriqueProfil {
                    cle: CleHistorique::Favoris,
                    ecrans: vec![vec![PathBuf::from("C:/a/f.jpg")]],
                },
                HistoriqueProfil {
                    cle: CleHistorique::Profil("Travail".to_string()),
                    ecrans: vec![vec![PathBuf::from("C:/a/t.jpg")], vec![]],
                },
            ],
            ..State::default()
        };
        state.save(&path).unwrap();
        let loaded = State::load(&path);
        assert_eq!(state, loaded);
        assert_eq!(loaded.historiques.len(), 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_favoris_migre_vers_vide_sans_perdre_les_autres_champs() {
        // Ancien etat (anterieur au chantier favoris) : champ absent -> vide,
        // sans perdre seen, unreadable ni amorce.
        let path = temp_path("migr_favoris");
        std::fs::write(
            &path,
            r#"{"seen":["C:/a/x.jpg"],"unreadable":["C:/a/y.webp"],"amorce":["C:/a/z.jpg"]}"#,
        )
        .unwrap();
        let loaded = State::load(&path);
        assert_eq!(loaded.seen, vec![PathBuf::from("C:/a/x.jpg")]);
        assert_eq!(loaded.unreadable, vec![PathBuf::from("C:/a/y.webp")]);
        assert_eq!(loaded.amorce, vec![PathBuf::from("C:/a/z.jpg")]);
        assert!(loaded.favoris.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_amorce_migre_vers_vide_sans_perdre_seen_ni_unreadable() {
        // Ancien etat (anterieur a l'amorce persistee) : champ absent -> vide,
        // sans perdre seen ni unreadable.
        let path = temp_path("migr_amorce");
        std::fs::write(
            &path,
            r#"{"seen":["C:/a/x.jpg"],"unreadable":["C:/a/y.webp"]}"#,
        )
        .unwrap();
        let loaded = State::load(&path);
        assert_eq!(loaded.seen, vec![PathBuf::from("C:/a/x.jpg")]);
        assert_eq!(loaded.unreadable, vec![PathBuf::from("C:/a/y.webp")]);
        assert!(loaded.amorce.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_unreadable_migre_vers_vide() {
        // Ancien etat (anterieur au suivi des illisibles) : champ absent -> vide,
        // sans perdre les images deja vues.
        let path = temp_path("migr_unreadable");
        std::fs::write(&path, r#"{"seen":["C:/a/x.jpg"]}"#).unwrap();
        let loaded = State::load(&path);
        assert_eq!(loaded.seen, vec![PathBuf::from("C:/a/x.jpg")]);
        assert!(loaded.unreadable.is_empty());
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

    #[test]
    fn save_ecrit_json_compact() {
        let path = temp_path("compact");
        let original = State {
            seen: vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("D:/b/y.png")],
            unreadable: vec![PathBuf::from("C:/a/casse.webp")],
            amorce: vec![PathBuf::from("C:/a/prochaine.jpg")],
            favoris: vec![PathBuf::from("C:/a/favori.jpg")],
            historiques: Vec::new(),
        };
        original.save(&path).unwrap();
        let json = std::fs::read_to_string(&path).unwrap();
        // Le JSON compact ne contient aucun saut de ligne.
        assert!(
            !json.contains('\n'),
            "save() doit ecrire du JSON compact (sans saut de ligne)"
        );
        // La deserialisation doit reproduire l'original.
        let reloaded = State::load(&path);
        assert_eq!(original, reloaded, "round-trip doit preserver les donnees");
        let _ = std::fs::remove_file(&path);
    }
}
