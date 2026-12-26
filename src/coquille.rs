//! Choix de l'interface : Legacy (l'actuelle) ou Moderne.
//!
//! Deux sources, jamais confondues (docs/specs/2026-10-02-interface-moderne-v2.md) :
//! - le choix DURABLE, `config.coquille`, ecrit par les Parametres ou le menu
//!   tray ;
//! - le FORCAGE de session, `--legacy` / `--moderne`, qui ne vaut que pour ce
//!   processus et n'ecrit rien.
//!
//! `interface.coquille` porte la coquille effective : celle que l'on peint.

use crate::config::Coquille;
use crate::App;

/// Coquille forcee par la ligne de commande, `None` sans drapeau. Le dernier
/// des deux drapeaux l'emporte ; tout autre argument (`--tray`) est ignore.
///
/// A n'appeler qu'une fois l'instance principale acquise : une seconde
/// instance reveille la premiere sans lui imposer sa propre coquille.
pub(crate) fn forcage<I, S>(args: I) -> Option<Coquille>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter()
        .filter_map(|a| match a.as_ref() {
            "--legacy" => Some(Coquille::Legacy),
            "--moderne" => Some(Coquille::Moderne),
            _ => None,
        })
        .last()
}

impl App {
    /// Vrai si l'interface peinte est Moderne.
    pub(crate) fn moderne(&self) -> bool {
        self.interface.coquille == Coquille::Moderne
    }

    /// Choix durable de l'interface (Parametres, menu tray).
    ///
    /// N'ecrit que `config.json`, et seulement si la valeur change. Le lot, la
    /// pause, un scan en cours et `state.json` ne bougent pas : seule la
    /// presentation est refaite, avec une nouvelle mesure de la fenetre.
    pub(crate) fn choisir_coquille(&mut self, coquille: Coquille) {
        if self.interface.coquille != coquille {
            self.interface.coquille = coquille;
            self.interface.last_auto_size = None;
            self.interface.wants_tray_anchor = !self.interface.hidden;
            self.annuler_choix();
            self.fermer_revue();
        }
        if self.config.coquille != coquille {
            self.config.coquille = coquille;
            self.persist();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_update::tests_support::fixture_test;
    use crate::config::Config;
    use std::path::PathBuf;

    #[test]
    fn le_dernier_drapeau_l_emporte() {
        assert_eq!(
            forcage(["vitral", "--legacy", "--moderne"]),
            Some(Coquille::Moderne)
        );
        assert_eq!(
            forcage(["vitral", "--moderne", "--tray", "--legacy"]),
            Some(Coquille::Legacy)
        );
    }

    #[test]
    fn tray_et_arguments_inconnus_ne_forcent_rien() {
        assert_eq!(forcage(["vitral", "--tray"]), None);
        assert_eq!(forcage(["vitral", "--Moderne", "moderne"]), None);
    }

    #[test]
    fn json_illisible_retombe_sur_legacy_sans_ecrire() {
        let chemin =
            std::env::temp_dir().join(format!("vitral_coquille_{}.json", std::process::id()));
        std::fs::write(&chemin, b"{ pas du json").unwrap();
        let config = Config::load(&chemin);
        assert_eq!(config.coquille, Coquille::Legacy);
        // Le forcage s'applique par-dessus la valeur en memoire.
        assert_eq!(
            forcage(["--moderne"]).unwrap_or(config.coquille),
            Coquille::Moderne
        );
        assert_eq!(std::fs::read(&chemin).unwrap(), b"{ pas du json");
        let _ = std::fs::remove_file(&chemin);
    }

    #[test]
    fn nouvelle_installation_en_moderne_config_existante_en_legacy() {
        let chemin =
            std::env::temp_dir().join(format!("vitral_coquille_neuve_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&chemin);
        let mut config = Config::load(&chemin);
        assert_eq!(config.coquille, Coquille::Moderne);
        assert!(!chemin.exists(), "le chargement n'ecrit rien");

        // Le premier enregistrement garde Moderne ; un passage a Legacy tient
        // aussi, bien qu'il soit omis du fichier.
        for coquille in [Coquille::Moderne, Coquille::Legacy] {
            config.coquille = coquille;
            config.save(&chemin).unwrap();
            assert_eq!(Config::load(&chemin).coquille, coquille);
        }

        // Config enregistree avant l'arrivee de Moderne.
        std::fs::write(&chemin, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        assert_eq!(Config::load(&chemin).coquille, Coquille::Legacy);
        let _ = std::fs::remove_file(&chemin);
    }

    #[test]
    fn legacy_est_omis_du_json_et_moderne_relu() {
        let legacy = serde_json::to_string(&Config::default()).unwrap();
        assert!(!legacy.contains("coquille"));
        let config = Config {
            coquille: Coquille::Moderne,
            ..Config::default()
        };
        let json = serde_json::to_string(&config).unwrap();
        let relu: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(relu.coquille, Coquille::Moderne);
    }

    #[test]
    fn choix_durable_n_ecrit_que_la_config() {
        let mut app = fixture_test();
        app.media.current_batch = vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")];
        app.rotation.running = true;
        app.set_pause(true);
        let lot = app.media.current_batch.clone();
        let reste = app.rotation.pause_reste;
        let generation = app.media.refresh_generation;

        app.choisir_coquille(Coquille::Moderne);

        assert!(app.moderne());
        assert_eq!(
            Config::load(&app.config_path).coquille,
            Coquille::Moderne,
            "le choix est relu au prochain lancement"
        );
        assert!(!app.state_path.exists(), "state.json n'est pas ecrit");
        assert_eq!(app.media.current_batch, lot);
        assert_eq!(app.rotation.pause_reste, reste);
        assert_eq!(app.media.refresh_generation, generation);
        let _ = std::fs::remove_file(&app.config_path);
    }

    #[test]
    fn revenir_a_la_valeur_persistee_n_ecrit_rien() {
        // Session forcee en Moderne sur une config Legacy : reprendre Legacy
        // ne change que l'affichage.
        let mut app = fixture_test();
        app.interface.coquille = Coquille::Moderne;
        app.choisir_coquille(Coquille::Legacy);
        assert!(!app.moderne());
        assert!(!app.config_path.exists());
    }
}
