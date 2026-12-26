//! Bloc de domaine profils/favoris : saisie UI et caches tray du profil actif
//! et du profil virtuel Favoris.
//!
//! Frontiere explicite avec les blocs et structures voisins :
//! - l'historique par source active (profil reel ou Favoris) reste dans
//!   `app_historique::HistoriqueState`, indexe par la cle du profil courant ;
//! - la liste des profils (`Config::profils`), le profil actif
//!   (`Config::profil_actif`) et l'activation du profil virtuel Favoris
//!   (`Config::favoris_actif`) restent dans `Config` (voir `src/config.rs`),
//!   persistes tels quels et hors de ce regroupement.

use crate::app_media;
use crate::historique;
use crate::profil;
use crate::tray;
use crate::App;

/// Etat en memoire de la saisie et des caches tray du domaine profils/favoris,
/// regroupe hors de la racine plate de `App`.
#[derive(Default)]
pub(crate) struct ProfilsState {
    /// Contenu du champ de nom de la carte Profils (page Parametres). Nom
    /// BRUT (chaine vide pour le profil par defaut implicite), pas le libelle
    /// traduit (voir `profil::libelle`).
    pub(crate) profil_nom_input: String,
    /// Dernier etat du sous-menu Profils envoye au tray (libelle, est_actif)
    /// pour chaque profil, dans l'ordre de `config.profils` (sous-lot 3b).
    /// Evite tout appel au menu natif quand rien n'a change. Invalide au
    /// changement de langue (le libelle du profil par defaut est traduit),
    /// et aussi de facon inconditionnelle apres un clic sur
    /// `TrayAction::Profil` (voir `app_update.rs`) : un `CheckMenuItem` de
    /// muda coche/decoche sa propre case au clic sans le dire a l'appli,
    /// donc cliquer sur le profil deja actif ne changerait pas notre etat
    /// et laisserait l'item decoche sans cette invalidation forcee.
    pub(crate) tray_profils_envoye: Option<Vec<tray::SpecProfil>>,
}

/// Methodes de bascule de la source active (profil reel ou profil virtuel
/// Favoris) : point d'entree unique du changement de source et rebascule de
/// l'historique associe. Regroupees ici avec l'etat du domaine plutot que dans
/// la racine.
impl App {
    /// Bascule vers le profil de nom `nom` : point d'entree UNIQUE d'un
    /// changement de profil, appele par la page Parametres (ComboBox de
    /// selection) ET par le sous-menu tray "Profils" (sous-lot 3b). Sans
    /// effet si `nom` ne correspond a aucun profil (voir `profil::basculer`).
    ///
    /// `folder_images` est un cache PARALLELE a `config.folders` (indexe de
    /// la meme facon) : le vider est indispensable, sinon les compteurs par
    /// dossier restent calcules sur les anciens dossiers du profil
    /// precedent. `persist` doit venir APRES la bascule (elle sauvegarde le
    /// nouveau `profil_actif`), et `refresh` relance le scan asynchrone des
    /// nouveaux dossiers.
    pub(crate) fn basculer_profil(&mut self, nom: &str) -> crate::acp::DecisionProfil {
        use crate::acp::DecisionProfil;
        let connu = self.config.profils.iter().any(|p| p.nom == nom);
        match crate::acp::decider_set_active(
            &self.config.profil_actif,
            self.config.favoris_actif,
            self.config.hors_favoris_actif,
            nom,
            connu,
        ) {
            DecisionProfil::DejaDansLEtat => DecisionProfil::DejaDansLEtat,
            DecisionProfil::Inconnu => DecisionProfil::Inconnu,
            DecisionProfil::Appliquer { name } => {
                // Cle de l'historique de la source AVANT toute mutation de `config` :
                // `profil::basculer` change `config.profil_actif` juste apres. La
                // calculer plus tard ecraserait l'historique de la nouvelle source
                // avec celui de l'ancienne (voir `App::changer_source_historique`).
                let cle_avant =
                    historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
                if profil::basculer(&mut self.config, &name).is_ok() {
                    // Choisir un profil REEL doit SORTIR du mode favoris : sans ce
                    // reset, l'utilisateur choisirait un profil dans l'interface et
                    // rien ne changerait a l'ecran (la rotation resterait sur les
                    // favoris), ce qui est le pire des defauts d'adoption. Doit
                    // precede le post-traitement commun pour que `refresh` reparte
                    // bien en mode normal.
                    self.config.favoris_actif = false;
                    self.config.hors_favoris_actif = false;
                    self.media.folder_images.clear();
                    self.profils_state.profil_nom_input = self.config.profil_actif.clone();
                    self.persist();
                    self.changer_source_historique(cle_avant);
                    self.media.folder_infos_dirty = true;
                    self.refresh();
                }
                DecisionProfil::Appliquer { name }
            }
        }
    }

    /// Bascule l'activation du profil VIRTUEL "Favoris" : point d'entree
    /// UNIQUE de l'activation/desactivation du mode (voir `src/favoris.rs`
    /// pour le noyau pur du calcul de playlist, deja branche a `refresh`).
    /// Sans effet si `actif` est deja l'etat courant.
    ///
    /// Applique le MEME post-traitement que `basculer_profil`
    /// (`folder_images.clear()`, `persist()`, `folder_infos_dirty = true`,
    /// `refresh()`), avec DEUX exceptions volontaires :
    /// - ne touche SURTOUT PAS a `config.folders` : c'est tout l'interet du
    ///   profil virtuel, les dossiers du profil reel doivent survivre intacts
    ///   a un aller-retour dans le mode favoris ;
    /// - ne touche pas non plus a `profil_nom_input`, qui continue de
    ///   designer le profil reel (le mode favoris n'est pas un profil nomme,
    ///   il se superpose au profil reel sans le remplacer dans l'interface).
    pub(crate) fn basculer_favoris(&mut self, actif: bool) -> crate::acp::DecisionFavoris {
        use crate::acp::DecisionFavoris;
        match crate::acp::decider_set_favorites_mode(self.config.favoris_actif, actif) {
            DecisionFavoris::DejaDansLEtat => DecisionFavoris::DejaDansLEtat,
            DecisionFavoris::Appliquer { enabled } => {
                let cle_avant =
                    historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
                self.config.favoris_actif = enabled;
                if enabled {
                    self.config.hors_favoris_actif = false;
                }
                self.media.folder_images.clear();
                self.persist();
                self.changer_source_historique(cle_avant);
                self.media.folder_infos_dirty = true;
                self.refresh();
                DecisionFavoris::Appliquer { enabled }
            }
        }
    }

    /// Bascule le mode « Hors favoris » : scan du profil réel moins `State::favoris`.
    /// Point d'entree UNIQUE (UI, tray, ACP). Mutex avec `favoris_actif`.
    /// Meme post-traitement que `basculer_favoris` (dossiers du profil reel intacts).
    pub(crate) fn basculer_hors_favoris(&mut self, actif: bool) -> crate::acp::DecisionFavoris {
        use crate::acp::DecisionFavoris;
        match crate::acp::decider_set_favorites_mode(self.config.hors_favoris_actif, actif) {
            DecisionFavoris::DejaDansLEtat => DecisionFavoris::DejaDansLEtat,
            DecisionFavoris::Appliquer { enabled } => {
                let cle_avant =
                    historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
                self.config.hors_favoris_actif = enabled;
                if enabled {
                    self.config.favoris_actif = false;
                }
                self.media.folder_images.clear();
                self.persist();
                self.changer_source_historique(cle_avant);
                self.media.folder_infos_dirty = true;
                self.refresh();
                DecisionFavoris::Appliquer { enabled }
            }
        }
    }

    /// Change la source active de l'historique : sauve `self.historique`
    /// courant sous `cle_avant` (la cle de la source qui vient d'etre
    /// quittee), persiste cet etat sur disque, puis recharge dans
    /// `self.historique` l'historique de la NOUVELLE source active (deduite
    /// de `self.config`, deja mutee par l'appelant a cet instant).
    ///
    /// Coeur du lot historique-par-profil : appelee par `basculer_profil` ET
    /// `basculer_favoris`, les deux points d'entree uniques d'un changement
    /// de source active. Ordre impose et pourquoi :
    /// 1. sauver l'ancien historique en memoire sous `cle_avant` (jamais sous
    ///    la cle courante de `config`, deja mutee -- ce serait ecrire
    ///    l'historique de l'ancienne source sous la cle de la nouvelle) ;
    /// 2. charger le nouveau, via `historique::lire` avec la cle courante
    ///    (recalculee ICI, apres la mutation de `config`) -- jamais par une
    ///    construction manuelle, pour beneficier de la mise en forme au
    ///    nombre d'ecrans courant et a `HISTORIQUE_MAX` ;
    /// 3. persister SEULEMENT MAINTENANT (`persist_state`).
    ///
    /// L'ordre des etapes 2 et 3 n'est pas cosmetique : `persist_state` ecrit
    /// `self.historique` sous la cle COURANTE, deduite de `config` deja mutee.
    /// L'appeler avant l'etape 2 ecrirait donc l'historique de l'ANCIENNE
    /// source sous la cle de la NOUVELLE, que l'etape 2 relirait aussitot --
    /// le nouveau profil afficherait l'historique de l'ancien, et sur disque.
    /// C'est precisement le defaut que ce lot corrige. L'entree de `cle_avant`
    /// ecrite a l'etape 1 est bien sauvegardee elle aussi : `persist_state`
    /// serialise tout `state.historiques`, pas la seule cle courante.
    fn changer_source_historique(&mut self, cle_avant: historique::CleHistorique) {
        let cle_apres =
            historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
        let avant = std::mem::take(&mut self.historique_state.historique);
        self.historique_state.historique = historique::rebasculer(
            &mut self.state.historiques,
            &cle_avant,
            &avant,
            &cle_apres,
            self.media.monitor_count as usize,
            app_media::HISTORIQUE_MAX,
        );
        // Le recul designait les piles de l'ancienne source. Meme cle (mode
        // hors favoris) : les piles restent, le recul aussi.
        if cle_avant != cle_apres {
            self.historique_state.oublier_recul();
        }
        self.persist_state();
    }
}

#[cfg(test)]
mod tests_favoris_acp {
    use crate::acp::DecisionFavoris;
    use crate::app_update::tests_support::fixture_test;

    #[test]
    fn appliquer_pose_favoris_actif() {
        let mut app = fixture_test();
        assert!(!app.config.favoris_actif);
        assert_eq!(
            app.basculer_favoris(true),
            DecisionFavoris::Appliquer { enabled: true }
        );
        assert!(app.config.favoris_actif);
        assert_eq!(app.basculer_favoris(true), DecisionFavoris::DejaDansLEtat);
        assert!(app.config.favoris_actif);
    }

    #[test]
    fn deja_si_meme_valeur_ne_mute_pas() {
        let mut app = fixture_test();
        assert_eq!(app.basculer_favoris(false), DecisionFavoris::DejaDansLEtat);
        assert!(!app.config.favoris_actif);
    }

    #[test]
    fn appliquer_pose_hors_favoris_et_coupe_favoris() {
        let mut app = fixture_test();
        let _ = app.basculer_favoris(true);
        assert!(app.config.favoris_actif);
        assert_eq!(
            app.basculer_hors_favoris(true),
            DecisionFavoris::Appliquer { enabled: true }
        );
        assert!(app.config.hors_favoris_actif);
        assert!(!app.config.favoris_actif);
        assert_eq!(
            app.basculer_hors_favoris(true),
            DecisionFavoris::DejaDansLEtat
        );
    }

    #[test]
    fn basculer_favoris_coupe_hors_favoris() {
        let mut app = fixture_test();
        let _ = app.basculer_hors_favoris(true);
        let _ = app.basculer_favoris(true);
        assert!(app.config.favoris_actif);
        assert!(!app.config.hors_favoris_actif);
    }

    fn reculer(app: &mut crate::App) {
        app.historique_state.recul_index = 1;
        app.historique_state.lot_avant_recul = vec!["ancien.jpg".into()];
    }

    #[test]
    fn changer_de_source_abandonne_le_recul() {
        let mut app = fixture_test();
        for actif in [true, false] {
            reculer(&mut app);
            let _ = app.basculer_favoris(actif);
            assert_eq!(app.historique_state.recul_index, 0);
            assert!(app.historique_state.lot_avant_recul.is_empty());
        }
    }

    #[test]
    fn hors_favoris_garde_le_recul_du_meme_profil() {
        let mut app = fixture_test();
        reculer(&mut app);
        let _ = app.basculer_hors_favoris(true);
        assert_eq!(app.historique_state.recul_index, 1);
        assert!(!app.historique_state.lot_avant_recul.is_empty());
    }

    #[test]
    fn etoile_en_hors_favoris_arme_un_refresh() {
        let mut app = fixture_test();
        let _ = app.basculer_hors_favoris(true);
        app.media.refresh_rx = None;
        let path = std::path::PathBuf::from("C:/a/libre.jpg");
        let _ = app.basculer_favori(&path);
        assert!(app.media.refresh_rx.is_some());
        assert!(app.state.favoris.contains(&path));
    }

    #[test]
    fn etoile_hors_mode_n_arme_pas_un_refresh() {
        let mut app = fixture_test();
        app.media.refresh_rx = None;
        let path = std::path::PathBuf::from("C:/a/libre.jpg");
        let _ = app.basculer_favori(&path);
        assert!(app.media.refresh_rx.is_none());
    }
}

#[cfg(test)]
mod tests_profil_acp {
    use crate::acp::DecisionProfil;
    use crate::app_update::tests_support::fixture_test;
    use crate::profil::Profil;

    fn installer_deux_profils(app: &mut crate::App) {
        app.config.profils = vec![
            Profil {
                nom: "Travail".to_owned(),
                folders: vec![],
            },
            Profil {
                nom: "Detente".to_owned(),
                folders: vec![],
            },
        ];
        app.config.profil_actif = "Travail".to_owned();
        app.config.favoris_actif = false;
        app.config.hors_favoris_actif = false;
    }

    #[test]
    fn deja_si_meme_profil_hors_favoris() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        assert_eq!(
            app.basculer_profil("Travail"),
            DecisionProfil::DejaDansLEtat
        );
        assert_eq!(app.config.profil_actif, "Travail");
        assert!(!app.config.favoris_actif);
    }

    #[test]
    fn appliquer_si_meme_nom_en_favoris() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        let _ = app.basculer_favoris(true);
        assert!(app.config.favoris_actif);
        assert_eq!(
            app.basculer_profil("Travail"),
            DecisionProfil::Appliquer {
                name: "Travail".to_owned()
            }
        );
        assert_eq!(app.config.profil_actif, "Travail");
        assert!(!app.config.favoris_actif);
    }

    #[test]
    fn appliquer_si_meme_nom_en_hors_favoris() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        let _ = app.basculer_hors_favoris(true);
        assert!(app.config.hors_favoris_actif);
        assert_eq!(
            app.basculer_profil("Travail"),
            DecisionProfil::Appliquer {
                name: "Travail".to_owned()
            }
        );
        assert_eq!(app.config.profil_actif, "Travail");
        assert!(!app.config.hors_favoris_actif);
        assert!(!app.config.favoris_actif);
    }

    #[test]
    fn appliquer_change_profil() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        app.historique_state.recul_index = 2;
        assert_eq!(
            app.basculer_profil("Detente"),
            DecisionProfil::Appliquer {
                name: "Detente".to_owned()
            }
        );
        assert_eq!(app.historique_state.recul_index, 0);
        assert_eq!(app.config.profil_actif, "Detente");
        assert!(!app.config.favoris_actif);
    }

    #[test]
    fn inconnu_ne_mute_pas() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        assert_eq!(app.basculer_profil("Inexistant"), DecisionProfil::Inconnu);
        assert_eq!(app.config.profil_actif, "Travail");
        assert!(!app.config.favoris_actif);
    }
}
