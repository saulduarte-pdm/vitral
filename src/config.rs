//! Persistance minimale de la configuration (chemins + intervalle).
//!
//! La configuration n'est écrite sur disque que sur action utilisateur
//! (ajout/suppression de dossier, modification d'intervalle). Aucune
//! écriture périodique, aucun log.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Intervalle minimal autorisé (secondes), pour éviter un spam involontaire.
pub const MIN_INTERVAL_SECS: u64 = 5;

/// Combinaisons de raccourcis clavier globaux.
///
/// Le format texte est celui de `global_hotkey::hotkey::HotKey::from_str` :
/// modificateurs séparés par `+` en premier, puis la touche physique (Code).
/// Exemple : `"super+shift+KeyV"`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Hotkeys {
    /// Raccourci pour ouvrir la revue des images en cours.
    pub review_current: String,
    /// Raccourci pour ouvrir la revue des images précédentes.
    pub review_previous: String,
    /// Raccourci pour passer au lot suivant immédiatement.
    pub next: String,
    /// Raccourci pour revenir au lot précédent.
    pub previous: String,
    /// Raccourci pour basculer pause/reprise.
    pub pause: String,
    /// Raccourci pour afficher/masquer la fenêtre.
    pub window: String,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            review_current: "super+shift+KeyV".into(),
            review_previous: "super+shift+KeyB".into(),
            next: "super+shift+KeyN".into(),
            previous: "super+shift+KeyP".into(),
            pause: "super+shift+Space".into(),
            window: "super+shift+KeyW".into(),
        }
    }
}

/// Ordre de tri de la liste des dossiers dans l'interface.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FolderSort {
    /// Ordre d'ajout (ordre de config.folders, stable).
    #[default]
    Ajout,
    /// Tri alphabetique insensible a la casse sur le chemin complet.
    Nom,
    /// Tri par taux de progression decroissant (plus avance en tete).
    Avancement,
}

/// Préférence de thème de l'interface.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeMode {
    /// Thème clair forcé.
    Light,
    /// Thème sombre forcé.
    Dark,
    /// Suivi du thème système (Windows clair / sombre).
    #[default]
    Auto,
}

/// Configuration persistée sur disque.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// Dossiers d'images sélectionnés par l'utilisateur.
    pub folders: Vec<PathBuf>,
    /// Intervalle de rotation en secondes.
    pub interval_secs: u64,
    /// Images bannies : exclues de la rotation, fichiers non touchés.
    #[serde(default)]
    pub banned: Vec<PathBuf>,
    /// Raccourcis clavier globaux personnalisés.
    #[serde(default)]
    pub hotkeys: Hotkeys,
    /// Inclure les sous-dossiers lors du scan (scan recursif).
    #[serde(default = "default_recursive")]
    pub recursive: bool,
    /// Préférence de thème : clair, sombre ou auto (suivi système).
    #[serde(default)]
    pub theme: ThemeMode,
    /// Ordre de tri de la liste des dossiers dans l'interface.
    #[serde(default)]
    pub folder_sort: FolderSort,
    /// Autorise jusqu'a une video par ecran (defaut : false = une video au total).
    #[serde(default)]
    pub multi_videos: bool,
    /// Mode compact : masque la liste des dossiers, fenetre retractee en bas a droite.
    #[serde(default)]
    pub compact: bool,
    /// Demarre la rotation automatiquement au lancement de l'application.
    #[serde(default)]
    pub autoplay: bool,
    /// Indices des ecrans exclus manuellement de la rotation (0-based).
    #[serde(default)]
    pub disabled_screens: Vec<usize>,
    /// Langue de l'interface. None = jamais choisie, suivre la locale systeme.
    #[serde(default)]
    pub language: Option<crate::i18n::Lang>,
    /// Toujours demarrer en vue etendue (sinon la fenetre s'ouvre en compact).
    #[serde(default)]
    pub start_expanded: bool,
    /// Profils disponibles (ensembles nommes de dossiers sources). Vide pour
    /// une config anterieure au chantier profils : `profil::normaliser` cree
    /// alors le profil par defaut implicite a partir de `folders`.
    #[serde(default)]
    pub profils: Vec<crate::profil::Profil>,
    /// Nom du profil actif (identification par nom, voir `src/profil.rs`).
    #[serde(default)]
    pub profil_actif: String,
    /// Profil virtuel "Favoris" actif : la rotation joue la liste globale des favoris
    /// (`State::favoris`) au lieu du resultat du scan de `folders`, qui reste intact.
    #[serde(default)]
    pub favoris_actif: bool,
    /// Met en pause la rotation sur le moniteur ou une application est en
    /// plein ecran (les autres moniteurs continuent normalement). Voir
    /// docs/specs/2026-07-25-pause-selective-plein-ecran.md.
    #[serde(default = "default_pause_plein_ecran")]
    pub pause_plein_ecran: bool,
    /// Ferme vitral automatiquement (ecrans restaures, mpv tues) quand
    /// Windows s'eteint, redemarre ou ferme la session utilisateur. Voir
    /// docs/specs/2026-07-26-gestion-extinction-windows.md.
    #[serde(default = "default_fermer_avec_windows")]
    pub fermer_avec_windows: bool,
}

/// Valeur par defaut du champ `recursive` (vrai) pour les configs anciennes
/// qui ne contiennent pas encore le champ.
fn default_recursive() -> bool {
    true
}

/// Valeur par defaut du champ `pause_plein_ecran` (vrai) pour les configs
/// anciennes qui ne contiennent pas encore le champ : la spec exige que ce
/// comportement soit actif par defaut, y compris pour les configs
/// existantes.
fn default_pause_plein_ecran() -> bool {
    true
}

/// Valeur par defaut du champ `fermer_avec_windows` (vrai) pour les configs
/// anciennes qui ne contiennent pas encore le champ : la spec exige que cette
/// fermeture propre soit active par defaut, y compris pour les configs
/// existantes.
fn default_fermer_avec_windows() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            folders: Vec::new(),
            interval_secs: 300,
            banned: Vec::new(),
            hotkeys: Hotkeys::default(),
            recursive: true,
            theme: ThemeMode::Auto,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: false,
            autoplay: false,
            disabled_screens: Vec::new(),
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
        }
    }
}

impl Config {
    /// Mode d'affichage au lancement : compact sauf si l'utilisateur a coche
    /// "Toujours demarrer en vue etendue". Le mode persiste (`compact`) ne
    /// compte pas au demarrage, seulement pour les bascules en cours de session.
    pub fn compact_au_demarrage(&self) -> bool {
        !self.start_expanded
    }

    /// Charge la config depuis `path`, ou renvoie une config par défaut
    /// si le fichier est absent ou invalide. L'intervalle lu est toujours
    /// ramené au minimum autorisé (`MIN_INTERVAL_SECS`).
    pub fn load(path: &Path) -> Self {
        let mut config: Self = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        config.interval_secs = config.interval_secs.max(MIN_INTERVAL_SECS);
        crate::profil::normaliser(&mut config);
        config
    }

    /// Écrit la config sur disque. Appelée uniquement sur action utilisateur.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, &json)?;
        std::fs::rename(&tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Génère un chemin de fichier temporaire unique (sans dépendance externe).
    fn temp_path(tag: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("wr_cfg_{tag}_{}_{n}.json", std::process::id()))
    }

    #[test]
    fn round_trip_preserve_les_donnees() {
        let path = temp_path("roundtrip");
        let config = Config {
            folders: vec![PathBuf::from("C:/a"), PathBuf::from("D:/b")],
            interval_secs: 600,
            banned: vec![PathBuf::from("C:/a/bad.jpg")],
            hotkeys: Hotkeys::default(),
            recursive: false,
            theme: ThemeMode::Light,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: false,
            autoplay: false,
            disabled_screens: Vec::new(),
            language: None,
            start_expanded: false,
            // Profils deja normalises (nom vide portant les memes folders,
            // profil_actif vide) : `normaliser`, appele par `Config::load`,
            // est idempotent sur un etat deja coherent, donc sans effet ici.
            profils: vec![crate::profil::Profil {
                nom: String::new(),
                folders: vec![PathBuf::from("C:/a"), PathBuf::from("D:/b")],
            }],
            profil_actif: String::new(),
            favoris_actif: false,
            pause_plein_ecran: false,
            fermer_avec_windows: false,
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(config, loaded);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_pause_plein_ecran_migre_vers_true() {
        // Point important de la spec : une config anterieure au chantier
        // (champ absent) doit heriter du comportement actif par defaut, pas
        // du defaut habituel "false" des autres booleens de `Config`.
        let path = temp_path("pause_plein_ecran_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.pause_plein_ecran);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_fermer_avec_windows_migre_vers_true() {
        // Meme point que pause_plein_ecran : la spec exige que l'extinction
        // propre soit active par defaut, y compris pour les configs
        // anterieures a ce chantier (champ absent du JSON).
        let path = temp_path("fermer_avec_windows_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.fermer_avec_windows);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_fermer_avec_windows_false() {
        // Assertion ciblee sur le champ (pas d'egalite complete) : `load`
        // fait passer `profils` par `profil::normaliser`, qui n'est pas
        // idempotent sur une config vide fraichement construite via
        // `Config::default()` (voir `round_trip_preserve_les_donnees`
        // ci-dessus pour le motif complet avec `profils` pre-normalise).
        let path = temp_path("fermer_avec_windows_roundtrip");
        let config = Config {
            fermer_avec_windows: false,
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert!(!loaded.fermer_avec_windows);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_recursive_migre_vers_true() {
        let path = temp_path("recursive_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.recursive);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_theme_migre_vers_auto() {
        let path = temp_path("theme_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.theme, ThemeMode::Auto);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_banned_migre_vers_vide() {
        let path = temp_path("banned_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.banned.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fichier_absent_renvoie_defaut() {
        let path = temp_path("absent");
        let _ = std::fs::remove_file(&path); // garantit l'absence
        let loaded = Config::load(&path);
        // `Config::load` normalise systematiquement (`profil::normaliser`) :
        // un profil par defaut de nom vide est cree a partir des folders (ici
        // vides), la comparaison a `Config::default()` porte donc sur ce champ
        // en plus, pas sur une egalite structurelle brute.
        assert_eq!(
            loaded,
            Config {
                profils: vec![crate::profil::Profil {
                    nom: String::new(),
                    folders: Vec::new(),
                }],
                ..Config::default()
            }
        );
    }

    #[test]
    fn intervalle_clampe_au_minimum() {
        let path = temp_path("clamp");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":1}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.interval_secs, MIN_INTERVAL_SECS);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intervalle_valide_inchange() {
        let path = temp_path("valide");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":600}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.interval_secs, 600);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn hotkeys_defaut_non_vides() {
        let h = Hotkeys::default();
        assert!(!h.review_current.is_empty());
        assert!(!h.review_previous.is_empty());
        assert!(!h.next.is_empty());
        assert!(!h.previous.is_empty());
        assert!(!h.pause.is_empty());
        assert!(!h.window.is_empty());
    }

    #[test]
    fn hotkeys_anciens_sans_previous_ni_window_migrent_vers_defaut() {
        // Config ecrite avant l'ajout des raccourcis Fond precedent et
        // Afficher/masquer la fenetre : les champs absents prennent le defaut,
        // les champs presents sont conserves.
        let path = temp_path("hk_migr_partiel");
        std::fs::write(
            &path,
            r#"{"folders":[],"interval_secs":300,"hotkeys":{
                "review_current":"super+shift+KeyV",
                "review_previous":"super+shift+KeyB",
                "next":"ctrl+alt+KeyZ",
                "pause":"super+shift+Space"}}"#,
        )
        .unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.hotkeys.next, "ctrl+alt+KeyZ");
        assert_eq!(loaded.hotkeys.previous, Hotkeys::default().previous);
        assert_eq!(loaded.hotkeys.window, Hotkeys::default().window);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_hotkeys_migre_vers_defaut() {
        let path = temp_path("hk_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.hotkeys, Hotkeys::default());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn hotkeys_defaut_parsent() {
        use std::str::FromStr;
        let h = Hotkeys::default();
        for s in [
            &h.review_current,
            &h.review_previous,
            &h.next,
            &h.previous,
            &h.pause,
            &h.window,
        ] {
            global_hotkey::hotkey::HotKey::from_str(s)
                .unwrap_or_else(|e| panic!("combo non parsable '{s}': {e}"));
        }
    }

    #[test]
    fn save_echoue_sur_chemin_invalide() {
        // Parent inexistant -> l'ecriture doit echouer (Err remontable a l'UI).
        let bad = std::env::temp_dir()
            .join("wr_dossier_inexistant_xyz")
            .join("sub")
            .join("config.json");
        let _ = std::fs::remove_dir_all(bad.parent().unwrap().parent().unwrap());
        let cfg = Config::default();
        assert!(cfg.save(&bad).is_err());
    }

    #[test]
    fn config_sans_folder_sort_migre_vers_ajout() {
        let path = temp_path("folder_sort_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.folder_sort, FolderSort::Ajout);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_folder_sort_nom() {
        let path = temp_path("folder_sort_nom");
        let config = Config {
            folders: vec![],
            interval_secs: 300,
            banned: vec![],
            hotkeys: Hotkeys::default(),
            recursive: true,
            theme: ThemeMode::Auto,
            folder_sort: FolderSort::Nom,
            multi_videos: false,
            compact: false,
            autoplay: false,
            disabled_screens: Vec::new(),
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.folder_sort, FolderSort::Nom);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_multi_videos_migre_vers_false() {
        let path = temp_path("multi_videos_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(!loaded.multi_videos);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_multi_videos_true() {
        let path = temp_path("multi_videos_rt");
        let config = Config {
            folders: vec![],
            interval_secs: 300,
            banned: vec![],
            hotkeys: Hotkeys::default(),
            recursive: true,
            theme: ThemeMode::Auto,
            folder_sort: FolderSort::Ajout,
            multi_videos: true,
            compact: false,
            autoplay: false,
            disabled_screens: Vec::new(),
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.multi_videos);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_compact_migre_vers_false() {
        // Un config.json existant sans le champ compact doit charger avec compact = false.
        let path = temp_path("compact_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(!loaded.compact);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_compact_true() {
        // Serialisation puis deserialisation d'une config avec compact = true.
        let path = temp_path("compact_rt");
        let config = Config {
            folders: vec![],
            interval_secs: 300,
            banned: vec![],
            hotkeys: Hotkeys::default(),
            recursive: true,
            theme: ThemeMode::Auto,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: true,
            autoplay: false,
            disabled_screens: Vec::new(),
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.compact);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_autoplay_migre_vers_false() {
        let path = temp_path("autoplay_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(!loaded.autoplay);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_autoplay_true() {
        let path = temp_path("autoplay_rt");
        let config = Config {
            folders: vec![],
            interval_secs: 300,
            banned: vec![],
            hotkeys: Hotkeys::default(),
            recursive: true,
            theme: ThemeMode::Auto,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: false,
            autoplay: true,
            disabled_screens: Vec::new(),
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.autoplay);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_disabled_screens_migre_vers_vide() {
        let path = temp_path("disabled_screens_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.disabled_screens.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_disabled_screens() {
        let path = temp_path("disabled_screens_rt");
        let config = Config {
            folders: vec![],
            interval_secs: 300,
            banned: vec![],
            hotkeys: Hotkeys::default(),
            recursive: true,
            theme: ThemeMode::Auto,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: false,
            autoplay: false,
            disabled_screens: vec![0, 2],
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.disabled_screens, vec![0, 2]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_language_migre_vers_none() {
        let path = temp_path("language_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.language, None);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_language_en() {
        let path = temp_path("language_rt");
        let config = Config {
            language: Some(crate::i18n::Lang::En),
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.language, Some(crate::i18n::Lang::En));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_start_expanded_migre_vers_false() {
        let path = temp_path("start_expanded_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(!loaded.start_expanded);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_start_expanded_true() {
        let path = temp_path("start_expanded_rt");
        let config = Config {
            start_expanded: true,
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.start_expanded);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_profils_ni_profil_actif_normalise_un_profil_par_defaut() {
        // Config anterieure au chantier profils (JSON d'une version anterieure,
        // avec des folders) : `Config::load` appelle `profil::normaliser`, qui
        // cree un unique profil de nom vide portant ces folders, et
        // `profil_actif` vide.
        let path = temp_path("profils_migr");
        std::fs::write(&path, r#"{"folders":["C:/photos"],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.profils.len(), 1);
        assert_eq!(loaded.profils[0].nom, "");
        assert_eq!(loaded.profils[0].folders, vec![PathBuf::from("C:/photos")]);
        assert_eq!(loaded.profil_actif, "");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_avec_profil_actif_inexistant_est_ramenee_au_premier_profil() {
        let path = temp_path("profils_actif_inexistant");
        std::fs::write(
            &path,
            r#"{"folders":[],"interval_secs":300,
                "profils":[{"nom":"Travail","folders":[]},{"nom":"Detente","folders":[]}],
                "profil_actif":"Inexistant"}"#,
        )
        .unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.profil_actif, "Travail");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_profils_et_profil_actif() {
        let path = temp_path("profils_rt");
        let config = Config {
            profils: vec![
                crate::profil::Profil {
                    nom: "Travail".to_string(),
                    folders: vec![PathBuf::from("C:/travail")],
                },
                crate::profil::Profil {
                    nom: "Detente".to_string(),
                    folders: vec![PathBuf::from("C:/detente")],
                },
            ],
            profil_actif: "Detente".to_string(),
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.profils, config.profils);
        assert_eq!(loaded.profil_actif, "Detente");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_favoris_actif_migre_vers_false() {
        let path = temp_path("favoris_actif_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(!loaded.favoris_actif);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_favoris_actif_true() {
        let path = temp_path("favoris_actif_rt");
        let config = Config {
            favoris_actif: true,
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.favoris_actif);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn compact_au_demarrage_suit_start_expanded() {
        // Demarrage deterministe : compact sauf si l'option vue etendue est cochee,
        // quel que soit le mode persiste a la fermeture precedente.
        let mut config = Config {
            start_expanded: false,
            compact: false, // ferme en vue etendue...
            ..Config::default()
        };
        assert!(config.compact_au_demarrage()); // ...mais rouvre en compact
        config.start_expanded = true;
        assert!(!config.compact_au_demarrage());
    }
}
