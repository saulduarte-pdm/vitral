//! Persistance minimale de la configuration (chemins + intervalle).
//!
//! La configuration n'est écrite sur disque que sur action utilisateur
//! (ajout/suppression de dossier, modification d'intervalle). Aucune
//! écriture périodique, aucun log.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Intervalle minimal autorisé (secondes), pour éviter un spam involontaire.
pub const MIN_INTERVAL_SECS: u64 = 1;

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
    /// Raccourci pour basculer le favori de l'écran sous le curseur.
    pub favorite: String,
    /// Raccourci pour bannir / débannir l'écran sous le curseur.
    pub ban: String,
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
            favorite: "super+shift+KeyG".into(),
            ban: "super+shift+KeyX".into(),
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

/// Interface peinte : l'actuelle (Legacy) ou Moderne. Distincte du theme et du
/// mode compact/etendu (voir `src/coquille.rs`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Coquille {
    #[default]
    Legacy,
    Moderne,
}

impl Coquille {
    pub fn est_legacy(&self) -> bool {
        *self == Self::Legacy
    }
}

/// Variante de coloris sombre : Graphite / Ardoise (usine), Perso (jetons
/// enregistrés). Ne s'applique que si le thème résolu est sombre ; Clair
/// (et Auto clair) restent sur Papier.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SombreVariante {
    #[default]
    Graphite,
    Ardoise,
    Perso,
}

/// Couleurs des bandes de régie (progression, statut, alertes), hex `#RRGGBB`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct CouleursBandes {
    pub progression: String,
    pub statut: String,
    pub alerte: String,
}

impl Default for CouleursBandes {
    fn default() -> Self {
        Self {
            progression: "#4A9E6E".into(),
            statut: "#7A8FA8".into(),
            alerte: "#EAB308".into(),
        }
    }
}

impl CouleursBandes {
    pub fn est_defaut(&self) -> bool {
        *self == Self::default()
    }
}

/// Preset d'intervalles de session (Paramètres → Intervalles).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PresetIntervalle {
    #[default]
    Libre,
    Pomodoro,
    CinquanteDix,
    QuatreVingtVingt,
    Personnalise,
}

/// Durée, pause et répétitions d'une session (persistées).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct IntervallesSession {
    pub preset: PresetIntervalle,
    pub duree_secs: u64,
    pub pause_secs: u64,
    pub repetitions: u32,
}

#[allow(dead_code)]
pub const MIN_PAUSE_SECS: u64 = 0;
pub const MAX_REPETITIONS: u32 = 99;
pub const MIN_REPETITIONS: u32 = 1;

impl Default for IntervallesSession {
    fn default() -> Self {
        Self {
            preset: PresetIntervalle::Libre,
            duree_secs: 300,
            pause_secs: 60,
            repetitions: 1,
        }
    }
}

impl IntervallesSession {
    /// Valeurs associées à un preset (hors Libre / Personnalisé).
    #[cfg(test)]
    pub fn valeurs_preset(preset: PresetIntervalle) -> Option<(u64, u64, u32)> {
        match preset {
            PresetIntervalle::Pomodoro => Some((25 * 60, 5 * 60, 4)),
            PresetIntervalle::CinquanteDix => Some((50 * 60, 10 * 60, 1)),
            PresetIntervalle::QuatreVingtVingt => Some((90 * 60, 20 * 60, 1)),
            PresetIntervalle::Libre | PresetIntervalle::Personnalise => None,
        }
    }

    /// Ramène durée / pause / répétitions dans les bornes autorisées.
    pub fn normaliser(&mut self) {
        self.duree_secs = self.duree_secs.max(MIN_INTERVAL_SECS);
        self.repetitions = self.repetitions.clamp(MIN_REPETITIONS, MAX_REPETITIONS);
    }

    pub fn est_defaut(&self) -> bool {
        *self == Self::default()
    }
}

/// Sept jetons hex (`#RRGGBB`) d'un habillage manuel. Absent = jamais
/// enregistré : la puce Perso n'a rien à rappeler.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PalettePerso {
    pub bg: String,
    pub surface: String,
    pub hairline: String,
    pub ink: String,
    pub ink_muted: String,
    pub oxide: String,
    pub oxide_dim: String,
}

/// Fond et couleur principale de Moderne (hex `#RRGGBB`). `actif` faux : le
/// theme Clair / Sombre / Auto s'applique, les couleurs restent en reserve.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CouleursModerne {
    pub actif: bool,
    pub fond: String,
    pub accent: String,
    /// Dernier couple (fond, couleur principale) compose a la main, mis de
    /// cote quand un modele le remplace. Omis tant qu'il n'y en a pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub libre: Option<(String, String)>,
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
    /// Habillage : Graphite / Ardoise (sombre), Perso (jetons manuels).
    /// Perso ignore Clair/Sombre/Auto pour les 7 jetons.
    #[serde(default)]
    pub sombre_variante: SombreVariante,
    /// Jetons de l'habillage Perso (`#RRGGBB`). `None` si jamais enregistré
    /// (omis du JSON pour ne pas réécrire les configs existantes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette_perso: Option<PalettePerso>,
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
    /// Écran (0-based) sur lequel figer la fenêtre. `None` = ancrage au tray.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecran_fenetre: Option<usize>,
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
    /// Mode « Hors favoris » : rotation = scan du profil réel moins `State::favoris`.
    /// Mutex avec `favoris_actif` (voir `Config::load` et `App::basculer_hors_favoris`).
    #[serde(default)]
    pub hors_favoris_actif: bool,
    /// Met en pause la rotation sur le moniteur ou une application est en
    /// plein ecran (les autres moniteurs continuent normalement). Voir
    /// docs/archive/specs/2026-07-25-pause-selective-plein-ecran.md.
    #[serde(default = "default_pause_plein_ecran")]
    pub pause_plein_ecran: bool,
    /// Ferme vitral automatiquement (ecrans restaures, mpv tues) quand
    /// Windows s'eteint, redemarre ou ferme la session utilisateur. Voir
    /// docs/archive/specs/2026-07-26-gestion-extinction-windows.md.
    #[serde(default = "default_fermer_avec_windows")]
    pub fermer_avec_windows: bool,
    /// Colle la fenêtre à la tranche de la barre des tâches à l'ouverture,
    /// à la bascule de vue et au pin d'écran. Décoché : coin bas-droit.
    /// Vrai par défaut, y compris pour une config qui n'a pas encore le champ.
    /// Omis du JSON tant qu'il reste vrai.
    #[serde(
        default = "default_accrocher_barre",
        skip_serializing_if = "skip_si_vrai"
    )]
    pub accrocher_barre: bool,
    /// Ne pas écrire les lots d'historique dans `state.json` (mémoire seule).
    #[serde(default, skip_serializing_if = "skip_si_faux")]
    pub historique_memoire: bool,
    /// Marquer `%APPDATA%\Vitral` hors indexation (réduit la synchro cloud).
    #[serde(default = "default_hors_cloud", skip_serializing_if = "skip_si_vrai")]
    pub hors_cloud: bool,
    /// Couleurs des bandes de régie (progression, statut, alertes).
    #[serde(default, skip_serializing_if = "CouleursBandes::est_defaut")]
    pub couleurs_bandes: CouleursBandes,
    /// Intervalles de session (durée, pause, répétitions, preset).
    #[serde(default, skip_serializing_if = "IntervallesSession::est_defaut")]
    pub intervalles_session: IntervallesSession,
    /// Interface choisie durablement. Omise tant qu'elle vaut Legacy : son
    /// absence designe une config anterieure a Moderne (voir `Config::load`).
    #[serde(default, skip_serializing_if = "Coquille::est_legacy")]
    pub coquille: Coquille,
    /// Couleurs personnalisees de Moderne. Distinctes de `palette_perso`, qui
    /// reste a Legacy. Absent = jamais choisies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub couleurs_moderne: Option<CouleursModerne>,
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

fn default_accrocher_barre() -> bool {
    true
}

fn default_hors_cloud() -> bool {
    true
}

fn skip_si_faux(v: &bool) -> bool {
    !*v
}

fn skip_si_vrai(v: &bool) -> bool {
    *v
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
            sombre_variante: SombreVariante::Graphite,
            palette_perso: None,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: false,
            autoplay: false,
            disabled_screens: Vec::new(),
            ecran_fenetre: None,
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            hors_favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
            couleurs_bandes: CouleursBandes::default(),
            intervalles_session: IntervallesSession::default(),
            coquille: Coquille::Legacy,
            couleurs_moderne: None,
        }
    }
}

impl Config {
    /// Fond et couleur principale en vigueur dans Moderne, s'il y en a.
    pub fn couleurs_moderne(&self) -> Option<(egui::Color32, egui::Color32)> {
        self.couleurs_moderne.as_ref().filter(|c| c.actif)?.lire()
    }

    /// Mode d'affichage au lancement : compact sauf si l'utilisateur a coche
    /// "Toujours demarrer en vue etendue".
    ///
    /// `compact` persiste l'etat de session ; au boot, seul `start_expanded`
    /// decide via cette methode. Ne pas restaurer le compact post-crash.
    pub fn compact_au_demarrage(&self) -> bool {
        !self.start_expanded
    }

    /// Charge la config depuis `path`, ou renvoie une config par défaut
    /// si le fichier est absent ou invalide. L'intervalle lu est toujours
    /// ramené au minimum autorisé (`MIN_INTERVAL_SECS`).
    ///
    /// Fichier absent = nouvelle installation : elle s'ouvre en Moderne. Un
    /// fichier présent mais sans `coquille` ou illisible vient d'une
    /// installation existante, qui garde Legacy.
    pub fn load(path: &Path) -> Self {
        let mut config: Self = match std::fs::read_to_string(path) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self {
                coquille: Coquille::Moderne,
                ..Self::default()
            },
            Err(_) => Self::default(),
        };
        config.interval_secs = config.interval_secs.max(MIN_INTERVAL_SECS);
        config.intervalles_session.normaliser();
        crate::profil::normaliser(&mut config);
        if config.favoris_actif {
            config.hors_favoris_actif = false;
        }
        // Win+Maj+F : recherche visuelle Bing. Win+Maj+A : astuce Windows.
        // Anciens défauts inopérants — migrer uniquement ces deux valeurs.
        if config.hotkeys.favorite == "super+shift+KeyF"
            || config.hotkeys.favorite == "super+shift+KeyA"
        {
            config.hotkeys.favorite = Hotkeys::default().favorite;
        }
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
mod tests_persistance_0_15_1 {
    //! Filet de compatibilite persistee (phase 1 du chantier de remise en
    //! ordre).
    //!
    //! Ces tests chargent des `config.json` reels figes en fixtures
    //! versionnees (`fixtures/persistance-0.15.1/`) et verifient champ par
    //! champ que le format persiste ne bouge pas. Le regroupement en blocs de
    //! domaine prevu par les tranches suivantes se fait EN MEMOIRE
    //! uniquement : ces tests echouent si un nom de champ JSON, une forme ou
    //! un defaut de migration change.
    //!
    //! Le test principal n'est deliberement PAS une comparaison octet pour
    //! octet : `Config::load` applique des defauts, migre les configs
    //! anciennes a champs absents et normalise le profil actif
    //! (`profil::normaliser`). Un fichier ancien parfaitement valide ressort
    //! donc legitimement different apres reecriture. La comparaison octet pour
    //! octet n'existe qu'en complement, et seulement sur
    //! `config-complet.json`, la seule fixture deja au format courant et deja
    //! normalisee.

    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Racine des fixtures, resolue a la compilation depuis la racine du crate
    /// pour ne dependre ni du repertoire courant ni de l'emplacement du binaire
    /// de test.
    const RACINE_FIXTURES: &str =
        concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/persistance-0.15.1");

    /// Chemin d'une fixture par son nom de fichier.
    fn fixture(nom: &str) -> PathBuf {
        Path::new(RACINE_FIXTURES).join(nom)
    }

    /// Genere un chemin de fichier temporaire unique (meme motif que le module
    /// `tests` voisin, duplique parce qu'un module frere n'est pas visible).
    fn temp_path(tag: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "wr_persist_cfg_{tag}_{}_{n}.json",
            std::process::id()
        ))
    }

    /// Valeur `Config` attendue pour `config-complet.json`, deja normalisee au
    /// sens de `profil::normaliser` (`profils` non vide et `profil_actif`
    /// designant un profil existant), donc invariante par `Config::load`.
    fn config_complet_attendue() -> Config {
        Config {
            folders: vec![
                PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds"),
                PathBuf::from(r"D:\Art\Reference"),
                PathBuf::from(r"D:\Art\Paysages"),
            ],
            interval_secs: 450,
            banned: vec![
                PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds\capture-ecran.png"),
                PathBuf::from(r"D:\Art\Reference\planche-contact.jpg"),
            ],
            hotkeys: Hotkeys {
                review_current: "super+shift+KeyV".into(),
                review_previous: "super+shift+KeyB".into(),
                next: "ctrl+alt+KeyN".into(),
                previous: "super+shift+KeyP".into(),
                pause: "super+shift+Space".into(),
                window: "super+shift+KeyW".into(),
                favorite: "super+shift+KeyG".into(),
                ban: "super+shift+KeyX".into(),
            },
            recursive: false,
            theme: ThemeMode::Dark,
            coquille: Coquille::Legacy,
            couleurs_moderne: None,
            sombre_variante: SombreVariante::Graphite,
            palette_perso: None,
            folder_sort: FolderSort::Nom,
            multi_videos: true,
            compact: true,
            autoplay: true,
            disabled_screens: vec![1],
            ecran_fenetre: None,
            language: Some(crate::i18n::Lang::Hi),
            start_expanded: true,
            profils: vec![
                crate::profil::Profil {
                    nom: "Travail".to_string(),
                    folders: vec![
                        PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds"),
                        PathBuf::from(r"D:\Art\Reference"),
                        PathBuf::from(r"D:\Art\Paysages"),
                    ],
                },
                crate::profil::Profil {
                    nom: "Detente".to_string(),
                    folders: vec![PathBuf::from(r"E:\Photos\Vacances")],
                },
            ],
            profil_actif: "Travail".to_string(),
            favoris_actif: false,
            hors_favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
            couleurs_bandes: CouleursBandes::default(),
            intervalles_session: IntervallesSession::default(),
        }
    }

    // (a) Chaque fixture existe et se charge sans erreur ni panique.

    #[test]
    fn les_trois_fixtures_existent_et_se_chargent() {
        for nom in [
            "config-complet.json",
            "config-ancien-champs-absents.json",
            "config-hotkeys-partiels.json",
        ] {
            let path = fixture(nom);
            assert!(path.is_file(), "fixture manquante : {}", path.display());
            let brut = std::fs::read_to_string(&path).unwrap();
            // Le fichier doit etre du JSON valide : `Config::load` avale
            // silencieusement un fichier illisible en rendant le defaut, donc
            // sans ce controle une fixture corrompue passerait inapercue.
            serde_json::from_str::<serde_json::Value>(&brut)
                .unwrap_or_else(|e| panic!("fixture {nom} n'est pas du JSON valide : {e}"));
            let loaded = Config::load(&path);
            assert!(
                loaded.interval_secs >= MIN_INTERVAL_SECS,
                "fixture {nom} : intervalle non clampe"
            );
        }
    }

    // (b) Assertions semantiques champ par champ sur la fixture complete.

    #[test]
    fn config_complet_charge_chaque_champ_verbatim() {
        let loaded = Config::load(&fixture("config-complet.json"));
        let attendu = config_complet_attendue();

        assert_eq!(loaded.folders, attendu.folders);
        assert_eq!(loaded.interval_secs, 450);
        assert_eq!(loaded.banned, attendu.banned);
        assert_eq!(loaded.hotkeys.review_current, "super+shift+KeyV");
        assert_eq!(loaded.hotkeys.review_previous, "super+shift+KeyB");
        assert_eq!(loaded.hotkeys.next, "ctrl+alt+KeyN");
        assert_eq!(loaded.hotkeys.previous, "super+shift+KeyP");
        assert_eq!(loaded.hotkeys.pause, "super+shift+Space");
        assert_eq!(loaded.hotkeys.window, "super+shift+KeyW");
        assert!(!loaded.recursive);
        assert_eq!(loaded.theme, ThemeMode::Dark);
        assert_eq!(loaded.sombre_variante, SombreVariante::Graphite);
        assert_eq!(loaded.folder_sort, FolderSort::Nom);
        assert!(loaded.multi_videos);
        assert!(loaded.compact);
        assert!(loaded.autoplay);
        assert_eq!(loaded.disabled_screens, vec![1]);
        assert_eq!(loaded.language, Some(crate::i18n::Lang::Hi));
        assert!(loaded.start_expanded);
        assert_eq!(loaded.profils, attendu.profils);
        assert_eq!(loaded.profil_actif, "Travail");
        assert!(!loaded.favoris_actif);
        assert!(loaded.pause_plein_ecran);
        assert!(loaded.fermer_avec_windows);
        assert_eq!(loaded.palette_perso, None);
        assert!(!loaded.historique_memoire);
        assert!(loaded.hors_cloud);
    }

    #[test]
    fn config_complet_est_deja_normalisee_donc_invariante_par_load() {
        // Verification explicite du choix de construction de la fixture :
        // `profil::normaliser` ne doit RIEN y changer, sans quoi le test
        // octet pour octet plus bas serait faux pour une mauvaise raison.
        let loaded = Config::load(&fixture("config-complet.json"));
        assert_eq!(loaded, config_complet_attendue());
        let mut renormalisee = loaded.clone();
        crate::profil::normaliser(&mut renormalisee);
        assert_eq!(renormalisee, loaded, "la fixture doit deja etre normalisee");
    }

    // (c) Migration non destructive d'une config tres ancienne.

    #[test]
    fn config_ancienne_preserve_ses_champs_et_migre_le_reste_vers_les_defauts() {
        let loaded = Config::load(&fixture("config-ancien-champs-absents.json"));

        // Aucun champ present en entree n'est perdu ni altere.
        assert_eq!(
            loaded.folders,
            vec![
                PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds"),
                PathBuf::from(r"D:\Art\Reference"),
            ]
        );
        assert_eq!(loaded.interval_secs, 450);

        // Chaque champ ajoute depuis porte son defaut documente.
        assert_eq!(loaded.banned, Vec::<PathBuf>::new());
        assert_eq!(loaded.hotkeys, Hotkeys::default());
        assert!(
            loaded.recursive,
            "defaut historique du scan recursif : true"
        );
        assert_eq!(loaded.theme, ThemeMode::Auto);
        assert_eq!(loaded.sombre_variante, SombreVariante::Graphite);
        assert_eq!(loaded.folder_sort, FolderSort::Ajout);
        assert!(!loaded.multi_videos);
        assert!(!loaded.compact);
        assert!(!loaded.autoplay);
        assert!(loaded.disabled_screens.is_empty());
        assert_eq!(loaded.ecran_fenetre, None);
        assert_eq!(loaded.language, None);
        assert!(!loaded.start_expanded);
        assert!(!loaded.favoris_actif);

        // `pause_plein_ecran` et `fermer_avec_windows` valent true par defaut,
        // contrairement a la plupart des booleens de `Config` qui valent false.
        // Ce n'est pas une incoherence : leurs specs respectives
        // (docs/archive/specs/2026-07-25-pause-selective-plein-ecran.md et
        // docs/archive/specs/2026-07-26-gestion-extinction-windows.md) exigent que le
        // comportement soit ACTIF par defaut, y compris pour les installations
        // existantes dont le config.json ne contient pas encore le champ.
        // D'ou les fonctions dediees `default_pause_plein_ecran` et
        // `default_fermer_avec_windows` plutot que `#[serde(default)]`.
        assert!(loaded.pause_plein_ecran);
        assert!(loaded.fermer_avec_windows);
        assert!(loaded.accrocher_barre, "accrocher_barre absent → true");
        assert_eq!(loaded.palette_perso, None);
        assert!(
            !loaded.historique_memoire,
            "historique_memoire absent → false (écrit sur disque)"
        );
        assert!(
            loaded.hors_cloud,
            "hors_cloud absent → true (défaut, omis du JSON)"
        );

        // `profils`/`profil_actif` absents : `profil::normaliser` cree le profil
        // par defaut implicite (nom vide) a partir des `folders` charges.
        assert_eq!(loaded.profils.len(), 1);
        assert_eq!(loaded.profils[0].nom, "");
        assert_eq!(loaded.profils[0].folders, loaded.folders);
        assert_eq!(loaded.profil_actif, "");
    }

    // (d) Generation intermediaire : hotkeys partiels.

    #[test]
    fn config_hotkeys_partiels_preserve_les_cles_presentes_et_complete_les_absentes() {
        let loaded = Config::load(&fixture("config-hotkeys-partiels.json"));

        // Les quatre cles presentes sont conservees verbatim.
        assert_eq!(loaded.hotkeys.review_current, "ctrl+alt+KeyV");
        assert_eq!(loaded.hotkeys.review_previous, "ctrl+alt+KeyB");
        assert_eq!(loaded.hotkeys.next, "ctrl+alt+KeyN");
        assert_eq!(loaded.hotkeys.pause, "ctrl+alt+Space");
        // Les deux cles absentes retombent sur le defaut, sans effacer les autres.
        assert_eq!(loaded.hotkeys.previous, Hotkeys::default().previous);
        assert_eq!(loaded.hotkeys.window, Hotkeys::default().window);

        // Champs racine presents : conserves.
        assert_eq!(
            loaded.folders,
            vec![
                PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds"),
                PathBuf::from(r"E:\Photos\Vacances"),
            ]
        );
        assert_eq!(loaded.interval_secs, 900);
        assert_eq!(
            loaded.banned,
            vec![PathBuf::from(r"E:\Photos\Vacances\flou.jpg")]
        );
        assert!(
            !loaded.recursive,
            "recursive:false present doit etre conserve"
        );
        assert_eq!(loaded.theme, ThemeMode::Light);

        // Champs racine absents de cette generation : defauts (cas distincts de
        // ceux couverts en (c), ou `recursive` et `theme` etaient eux aussi
        // absents alors qu'ils sont presents ici).
        assert_eq!(loaded.folder_sort, FolderSort::Ajout);
        assert!(!loaded.multi_videos);
        assert!(!loaded.start_expanded);
        assert!(loaded.pause_plein_ecran);
        assert!(loaded.fermer_avec_windows);
        assert_eq!(loaded.profils.len(), 1);
        assert_eq!(loaded.profil_actif, "");
    }

    // (e) Cycle sauvegarde -> rechargement, par fixture.

    #[test]
    fn cycle_save_reload_est_stable_pour_chaque_fixture() {
        // Egalite SEMANTIQUE normalisee (pas octet pour octet) : le premier
        // chargement a deja applique defauts, migrations et normalisation, donc
        // reecrire puis relire doit rendre exactement le meme etat.
        for nom in [
            "config-complet.json",
            "config-ancien-champs-absents.json",
            "config-hotkeys-partiels.json",
        ] {
            let premier = Config::load(&fixture(nom));
            let temp = temp_path("cycle");
            premier.save(&temp).unwrap();
            let recharge = Config::load(&temp);
            assert_eq!(premier, recharge, "cycle instable pour {nom}");
            let _ = std::fs::remove_file(&temp);
        }
    }

    // (f) Canari sur les noms de champs persistes.

    #[test]
    fn les_cles_json_de_config_sont_exactement_celles_attendues() {
        // Ce test doit echouer si un champ est renomme/supprime/deplace. Si le
        // renommage est intentionnel, mets a jour cette liste ET ajoute un test
        // de migration pour l'ancien nom.
        let valeur = serde_json::to_value(config_complet_attendue()).unwrap();
        let objet = valeur
            .as_object()
            .expect("Config doit serialiser en objet JSON");
        let mut cles: Vec<&str> = objet.keys().map(String::as_str).collect();
        cles.sort_unstable();

        let mut attendues = vec![
            "folders",
            "interval_secs",
            "banned",
            "hotkeys",
            "recursive",
            "theme",
            "sombre_variante",
            "folder_sort",
            "multi_videos",
            "compact",
            "autoplay",
            "disabled_screens",
            "language",
            "start_expanded",
            "profils",
            "profil_actif",
            "favoris_actif",
            "hors_favoris_actif",
            "pause_plein_ecran",
            "fermer_avec_windows",
        ];
        attendues.sort_unstable();
        assert_eq!(
            cles, attendues,
            "l'ensemble des champs persistes de Config a change"
        );

        // Meme canari pour l'objet imbrique `hotkeys`.
        let hk = objet["hotkeys"]
            .as_object()
            .expect("hotkeys doit serialiser en objet JSON");
        let mut cles_hk: Vec<&str> = hk.keys().map(String::as_str).collect();
        cles_hk.sort_unstable();
        let mut attendues_hk = vec![
            "review_current",
            "review_previous",
            "next",
            "previous",
            "pause",
            "window",
            "favorite",
            "ban",
        ];
        attendues_hk.sort_unstable();
        assert_eq!(
            cles_hk, attendues_hk,
            "l'ensemble des champs persistes de Hotkeys a change"
        );

        // Canari de FORME (pas seulement de nom) sur les valeurs non scalaires :
        // un regroupement en bloc qui introduirait une imbrication serait
        // invisible d'un simple controle de cles.
        assert!(objet["folders"].is_array());
        assert!(objet["banned"].is_array());
        assert!(objet["disabled_screens"].is_array());
        assert!(objet["profils"].is_array());
        assert!(objet["hotkeys"].is_object());
        assert!(
            objet["theme"].is_string(),
            "ThemeMode doit rester une chaine"
        );
        assert!(
            objet["sombre_variante"].is_string(),
            "SombreVariante doit rester une chaine"
        );
        assert!(
            objet["folder_sort"].is_string(),
            "FolderSort doit rester une chaine"
        );
        assert!(objet["language"].is_string(), "Lang doit rester une chaine");
        assert!(objet["interval_secs"].is_number());
        assert!(objet["profil_actif"].is_string());
        // Chaque profil garde ses deux champs, non imbriques.
        let premier_profil = objet["profils"][0].as_object().unwrap();
        let mut cles_profil: Vec<&str> = premier_profil.keys().map(String::as_str).collect();
        cles_profil.sort_unstable();
        assert_eq!(cles_profil, vec!["folders", "nom"]);
    }

    // (g) Comparaison octet pour octet, uniquement sur la fixture normalisee.

    #[test]
    fn config_complet_se_reecrit_a_l_identique_octet_pour_octet() {
        // Choix : comparaison OCTET POUR OCTET du contenu, apres normalisation
        // des seules fins de ligne (CRLF -> LF) et d'un eventuel saut de ligne
        // final. Motif : `Config::save` ecrit `serde_json::to_string_pretty`
        // brut (indentation deux espaces, LF, sans saut de ligne final), et la
        // fixture a ete generee exactement ainsi ; mais le depot est configure
        // en `core.autocrlf=true`, donc un checkout peut restituer la fixture en
        // CRLF. Normaliser ces deux points, et eux seuls, garde le test
        // reellement octet pour octet sur le contenu JSON (ordre des cles,
        // indentation, echappements compris) sans le rendre fragile a git.
        // Ce test ne porte que sur `config-complet.json`, seule fixture deja au
        // format courant et deja normalisee au sens de `profil::normaliser`.
        let chemin_fixture = fixture("config-complet.json");
        let loaded = Config::load(&chemin_fixture);
        let temp = temp_path("octet");
        loaded.save(&temp).unwrap();

        let normaliser_texte =
            |s: String| s.replace("\r\n", "\n").trim_end_matches('\n').to_string();
        let attendu = normaliser_texte(std::fs::read_to_string(&chemin_fixture).unwrap());
        let obtenu = normaliser_texte(std::fs::read_to_string(&temp).unwrap());
        assert_eq!(
            obtenu, attendu,
            "la reecriture de config-complet.json doit etre identique a la fixture"
        );
        let _ = std::fs::remove_file(&temp);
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
            coquille: Coquille::Legacy,
            couleurs_moderne: None,
            sombre_variante: SombreVariante::Graphite,
            palette_perso: None,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: false,
            autoplay: false,
            disabled_screens: Vec::new(),
            ecran_fenetre: None,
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
            hors_favoris_actif: false,
            pause_plein_ecran: false,
            fermer_avec_windows: false,
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
            couleurs_bandes: CouleursBandes::default(),
            intervalles_session: IntervallesSession::default(),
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
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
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
                coquille: Coquille::Moderne,
                ..Config::default()
            }
        );
    }

    #[test]
    fn intervalle_clampe_au_minimum() {
        let path = temp_path("clamp");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":0}"#).unwrap();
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
        assert!(!h.favorite.is_empty());
        assert!(!h.ban.is_empty());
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
        assert_eq!(loaded.hotkeys.favorite, Hotkeys::default().favorite);
        assert_eq!(loaded.hotkeys.ban, Hotkeys::default().ban);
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
    fn hotkeys_favori_win_maj_f_ou_a_migrent_vers_g() {
        // Win+Maj+F : recherche visuelle Bing. Win+Maj+A : astuce Windows.
        for (tag, ancien) in [
            ("hk_migr_fav_f", "super+shift+KeyF"),
            ("hk_migr_fav_a", "super+shift+KeyA"),
        ] {
            let path = temp_path(tag);
            std::fs::write(
                &path,
                format!(
                    r#"{{"folders":[],"interval_secs":300,"hotkeys":{{
                "review_current":"super+shift+KeyV",
                "review_previous":"super+shift+KeyB",
                "next":"ctrl+alt+KeyZ",
                "previous":"super+shift+KeyP",
                "pause":"super+shift+Space",
                "window":"super+shift+KeyW",
                "favorite":"{ancien}",
                "ban":"super+shift+KeyX"}}}}"#
                ),
            )
            .unwrap();
            let loaded = Config::load(&path);
            assert_eq!(loaded.hotkeys.favorite, "super+shift+KeyG");
            assert_eq!(loaded.hotkeys.next, "ctrl+alt+KeyZ");
            assert_eq!(loaded.hotkeys.ban, "super+shift+KeyX");
            let _ = std::fs::remove_file(&path);
        }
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
            &h.favorite,
            &h.ban,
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
            coquille: Coquille::Legacy,
            couleurs_moderne: None,
            sombre_variante: SombreVariante::Graphite,
            palette_perso: None,
            folder_sort: FolderSort::Nom,
            multi_videos: false,
            compact: false,
            autoplay: false,
            disabled_screens: Vec::new(),
            ecran_fenetre: None,
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            hors_favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
            couleurs_bandes: CouleursBandes::default(),
            intervalles_session: IntervallesSession::default(),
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
            coquille: Coquille::Legacy,
            couleurs_moderne: None,
            sombre_variante: SombreVariante::Graphite,
            palette_perso: None,
            folder_sort: FolderSort::Ajout,
            multi_videos: true,
            compact: false,
            autoplay: false,
            disabled_screens: Vec::new(),
            ecran_fenetre: None,
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            hors_favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
            couleurs_bandes: CouleursBandes::default(),
            intervalles_session: IntervallesSession::default(),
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
            coquille: Coquille::Legacy,
            couleurs_moderne: None,
            sombre_variante: SombreVariante::Graphite,
            palette_perso: None,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: true,
            autoplay: false,
            disabled_screens: Vec::new(),
            ecran_fenetre: None,
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            hors_favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
            couleurs_bandes: CouleursBandes::default(),
            intervalles_session: IntervallesSession::default(),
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
            coquille: Coquille::Legacy,
            couleurs_moderne: None,
            sombre_variante: SombreVariante::Graphite,
            palette_perso: None,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: false,
            autoplay: true,
            disabled_screens: Vec::new(),
            ecran_fenetre: None,
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            hors_favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
            couleurs_bandes: CouleursBandes::default(),
            intervalles_session: IntervallesSession::default(),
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
            coquille: Coquille::Legacy,
            couleurs_moderne: None,
            sombre_variante: SombreVariante::Graphite,
            palette_perso: None,
            folder_sort: FolderSort::Ajout,
            multi_videos: false,
            compact: false,
            autoplay: false,
            disabled_screens: vec![0, 2],
            ecran_fenetre: None,
            language: None,
            start_expanded: false,
            profils: Vec::new(),
            profil_actif: String::new(),
            favoris_actif: false,
            hors_favoris_actif: false,
            pause_plein_ecran: true,
            fermer_avec_windows: true,
            accrocher_barre: true,
            historique_memoire: false,
            hors_cloud: true,
            couleurs_bandes: CouleursBandes::default(),
            intervalles_session: IntervallesSession::default(),
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.disabled_screens, vec![0, 2]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_ecran_fenetre_migre_vers_none() {
        let path = temp_path("ecran_fenetre_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.ecran_fenetre, None);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_ecran_fenetre() {
        let path = temp_path("ecran_fenetre_rt");
        let config = Config {
            ecran_fenetre: Some(1),
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.ecran_fenetre, Some(1));
        let json = std::fs::read_to_string(&path).unwrap();
        assert!(json.contains("\"ecran_fenetre\""));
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
    fn config_sans_hors_favoris_actif_migre_vers_false() {
        let path = temp_path("hors_favoris_actif_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(!loaded.hors_favoris_actif);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_hors_favoris_actif_true() {
        let path = temp_path("hors_favoris_actif_rt");
        let config = Config {
            hors_favoris_actif: true,
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.hors_favoris_actif);
        assert!(!loaded.favoris_actif);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_deux_modes_garde_favoris_et_coupe_hors() {
        let path = temp_path("deux_modes_mutex");
        std::fs::write(
            &path,
            r#"{"folders":[],"interval_secs":300,"favoris_actif":true,"hors_favoris_actif":true}"#,
        )
        .unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.favoris_actif);
        assert!(!loaded.hors_favoris_actif);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_sombre_variante_migre_vers_graphite() {
        let path = temp_path("sombre_variante_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.sombre_variante, SombreVariante::Graphite);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_sombre_variante_ardoise() {
        let path = temp_path("sombre_variante_rt");
        let config = Config {
            sombre_variante: SombreVariante::Ardoise,
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.sombre_variante, SombreVariante::Ardoise);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn config_sans_palette_perso_migre_vers_none() {
        let path = temp_path("palette_perso_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.palette_perso, None);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_palette_perso() {
        let path = temp_path("palette_perso_rt");
        let perso = PalettePerso {
            bg: "#010203".into(),
            surface: "#040506".into(),
            hairline: "#070809".into(),
            ink: "#0A0B0C".into(),
            ink_muted: "#0D0E0F".into(),
            oxide: "#D8624A".into(),
            oxide_dim: "#2B1C19".into(),
        };
        let config = Config {
            sombre_variante: SombreVariante::Perso,
            palette_perso: Some(perso.clone()),
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.sombre_variante, SombreVariante::Perso);
        assert_eq!(loaded.palette_perso, Some(perso.clone()));
        let valeur = serde_json::to_value(&loaded).unwrap();
        let pp = valeur["palette_perso"].as_object().expect("objet perso");
        let mut cles: Vec<_> = pp.keys().map(String::as_str).collect();
        cles.sort_unstable();
        assert_eq!(
            cles,
            [
                "bg",
                "hairline",
                "ink",
                "ink_muted",
                "oxide",
                "oxide_dim",
                "surface"
            ]
        );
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

    #[test]
    fn canari_historique_memoire_hors_cloud() {
        let config = Config {
            historique_memoire: true,
            hors_cloud: false,
            ..Config::default()
        };
        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("\"historique_memoire\""));
        assert!(json.contains("\"hors_cloud\""));

        let defaut = serde_json::to_string(&Config::default()).unwrap();
        assert!(
            !defaut.contains("\"historique_memoire\""),
            "false = défaut, omis"
        );
        assert!(!defaut.contains("\"hors_cloud\""), "true = défaut, omis");
        assert!(!defaut.contains("\"palette_perso\""), "None = omis du JSON");
    }

    #[test]
    fn config_sans_couleurs_bandes_migre_vers_defaut() {
        let path = temp_path("couleurs_bandes_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.couleurs_bandes, CouleursBandes::default());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_couleurs_bandes() {
        let path = temp_path("couleurs_bandes_rt");
        let couleurs = CouleursBandes {
            progression: "#112233".into(),
            statut: "#445566".into(),
            alerte: "#778899".into(),
        };
        let config = Config {
            couleurs_bandes: couleurs.clone(),
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert_eq!(loaded.couleurs_bandes, couleurs);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn intervalles_session_normalise_bornes() {
        let mut s = IntervallesSession {
            duree_secs: 0,
            pause_secs: 0,
            repetitions: 200,
            ..IntervallesSession::default()
        };
        s.normaliser();
        assert_eq!(s.duree_secs, MIN_INTERVAL_SECS);
        assert_eq!(s.repetitions, MAX_REPETITIONS);
    }

    #[test]
    fn preset_pomodoro_valeurs() {
        let (d, p, r) = IntervallesSession::valeurs_preset(PresetIntervalle::Pomodoro).unwrap();
        assert_eq!(d, 25 * 60);
        assert_eq!(p, 5 * 60);
        assert_eq!(r, 4);
    }
}
