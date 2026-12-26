//! Boucle de rendu egui de l'application (`eframe::App::update`).
//!
//! Regroupe l'implementation du trait `eframe::App` pour `App`, decoupee en
//! sous-modules par etape du cycle : extinction Windows, reception d'un scan
//! de fond, bascule Demarrer/Arreter, minuterie de rotation, watchdogs des
//! sessions video, dispatch tray/raccourcis, et mise en page (auto-resize et
//! ancrage de la fenetre).

mod bascule;
mod extinction;
mod fenetre;
mod flyout;
mod fontes;
mod minuterie;
mod mise_en_page;
mod rafraichissement;
mod tray;
mod videos;

#[cfg(test)]
pub(crate) mod tests_support;

use crate::App;

impl App {
    pub(crate) fn set_stop(&mut self, enabled: bool) -> crate::acp::DecisionStop {
        use crate::acp::DecisionStop;
        match crate::acp::decider_set_stop(self.rotation.running, self.rotation.ecran_noir, enabled)
        {
            DecisionStop::RotationArretee => DecisionStop::RotationArretee,
            DecisionStop::DejaDansLEtat => DecisionStop::DejaDansLEtat,
            DecisionStop::Appliquer { enabled: true } => {
                if self.rotation.pause_reste.is_none() {
                    self.basculer_pause();
                }
                self.rotation.ecran_noir = true;
                self.couvrir_ecrans_noir_reversible();
                crate::diag::log("stop=true");
                DecisionStop::Appliquer { enabled: true }
            }
            DecisionStop::Appliquer { enabled: false } => {
                self.rotation.ecran_noir = false;
                self.restaurer_apres_noir();
                if self.rotation.pause_reste.is_some() {
                    self.basculer_pause();
                }
                crate::diag::log("stop=false");
                DecisionStop::Appliquer { enabled: false }
            }
        }
    }
}

/// Bascule STOP : écran noir sans quitter. `running` reste vrai.
/// Premier clic : fond noir + videos coupees, lot courant conserve pour
/// la reprise. Second clic : repose le lot et relance le minuteur.
/// Sans effet si la rotation est déjà arrêtée.
pub(crate) fn action_stop(app: &mut App) {
    let _ = app.set_stop(!app.rotation.ecran_noir);
}

fn executer_debut_de_frame(app: &mut App, ctx: &egui::Context) {
    extinction::executer(app, ctx);
    rafraichissement::executer(app, ctx);
    bascule::executer_etape(app, ctx);
    // Pose d'un choix (Moderne) : meme report d'une frame que la bascule.
    if app.avancer_pose_demandee() {
        ctx.request_repaint();
    }
}

fn executer_apres_hwnd(app: &mut App, ctx: &egui::Context) {
    fenetre::autoplay(app);
    // Applique la préférence de thème (clair / sombre / suivi système).
    // Des couleurs personnalisees imposent le leur : celui du fond choisi.
    let perso = app
        .config
        .couleurs_moderne()
        .filter(|_| app.interface.coquille == crate::config::Coquille::Moderne);
    ctx.set_theme(match perso {
        Some((fond, _)) if crate::ds::fond_sombre(fond) => egui::ThemePreference::Dark,
        Some(_) => egui::ThemePreference::Light,
        None => egui::ThemePreference::from(app.config.theme),
    });
    // Apres set_theme, ctx.theme() reflete le clair/sombre resolu (Auto inclus).
    let sys_dark = ctx.theme() == egui::Theme::Dark;
    let pal = crate::ds::Palette::pour_coquille(app.interface.coquille, &app.config, sys_dark);
    if app.interface.cached_palette != Some(pal) {
        app.interface.cached_palette = Some(pal);
        if let Some((fond, accent)) = perso {
            crate::ds::Instrument::perso(fond, accent).poser_perso(ctx);
        }
        crate::ds::apply_style(ctx, pal);
    }
    fenetre::installer_handlers(app, ctx);
    tray::dispatcher_raccourcis(app, ctx);
    tray::dispatcher_tray(app, ctx);
    crate::acp::synchroniser_revision(app);
    crate::acp::traiter_file(app, ctx);
    fenetre::reveil_instance(app, ctx);
    crate::screensaver::apply_pending(app);
    fenetre::fermeture_minimisation(app, ctx);
    fenetre::capture_touche(app, ctx);
    minuterie::sonde_plein_ecran(app);
    minuterie::pause_video_sync(app);
    minuterie::executer_etape(app);
    tray::sync_langue(app);
    fontes::sync(app, ctx);
    tray::sync_etat_icone(app);
    tray::sync_profils(app);
    tray::sync_coquille(app);
    tray::sync_ecrans(app);
    flyout::executer(app, ctx);
    minuterie::reveil_programme(app, ctx);
    videos::executer(app, ctx);
    mise_en_page::executer(app, ctx);
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        executer_debut_de_frame(self, ctx);
        fenetre::resoudre_hwnd(self, frame);
        executer_apres_hwnd(self, ctx);
    }
}

#[cfg(test)]
mod tests_ordre_cycle {
    use super::*;

    #[test]
    fn ordre_reel_des_six_etapes_est_invariant() {
        tests_support::reset_trace();

        let mut app = tests_support::fixture_test();
        let ctx = egui::Context::default();
        tests_support::preparer_contexte_egui(&ctx, app.interface.lang);

        executer_debut_de_frame(&mut app, &ctx);
        // resoudre_hwnd n'est pas appelee ici : elle necessite un
        // eframe::Frame reel, non constructible hors du framework, et
        // n'appartient a aucune des six etapes nommees -- son omission ne
        // deplace ni ne retire aucune etape testee.
        executer_apres_hwnd(&mut app, &ctx);

        assert_eq!(
            tests_support::lire_trace(),
            vec![
                "extinction",
                "rafraichissement",
                "bascule",
                "minuterie",
                "videos",
                "mise_en_page",
            ],
        );
    }
}

#[cfg(test)]
mod tests_tray_afficher {
    use super::*;

    use crate::app_interface::OngletParametres;

    /// Contexte egui pret pour un aller-retour masquer / afficher.
    fn contexte(app: &crate::App) -> egui::Context {
        let ctx = egui::Context::default();
        tests_support::preparer_contexte_egui(&ctx, app.interface.lang);
        ctx
    }

    /// CONTRAT INVERSE PAR LE LOT P0-3. Ce test affirmait auparavant que
    /// `show_from_tray` FORCAIT le compact et fermait Parametres (l'ancien
    /// `show_from_tray_ouvre_le_mode_compact`). C'etait precisement le defaut
    /// a corriger : le geste le plus frequent du produit detruisait la surface
    /// de travail. Il affirme desormais la restauration.
    #[test]
    fn show_from_tray_restaure_les_parametres_sur_leur_onglet() {
        let mut app = tests_support::fixture_test();
        app.config.compact = false;
        app.interface.show_settings = true;
        app.interface.onglet_parametres = OngletParametres::Bannis;
        app.interface.hidden = false;

        let ctx = contexte(&app);
        app.hide_to_tray(&ctx);
        assert!(app.interface.hidden);
        app.show_from_tray(&ctx);

        assert!(app.interface.show_settings);
        assert_eq!(app.interface.onglet_parametres, OngletParametres::Bannis);
        // La surface SOUS Parametres est restauree elle aussi : la fermer
        // ramene a l'etendu, pas au compact.
        assert!(!app.config.compact);
        assert!(!app.interface.hidden);
        assert!(app.interface.wants_tray_anchor);
        assert!(app.interface.wants_foreground_apres_tray);
    }

    #[test]
    fn show_from_tray_restaure_la_vue_etendue() {
        let mut app = tests_support::fixture_test();
        app.config.compact = false;
        app.interface.show_settings = false;
        app.interface.hidden = false;

        let ctx = contexte(&app);
        app.hide_to_tray(&ctx);
        app.show_from_tray(&ctx);

        assert!(!app.config.compact);
        assert!(!app.interface.show_settings);
        assert!(!app.interface.hidden);
    }

    /// Le cas quotidien : rester en compact ne doit produire aucune
    /// difference perceptible avec le comportement d'avant le lot.
    #[test]
    fn masquer_puis_afficher_en_compact_ne_change_rien() {
        let mut app = tests_support::fixture_test();
        app.config.compact = true;
        app.interface.show_settings = false;
        app.interface.hidden = false;

        let ctx = contexte(&app);
        app.hide_to_tray(&ctx);
        app.show_from_tray(&ctx);

        assert!(app.config.compact);
        assert!(!app.interface.show_settings);
        assert!(!app.interface.hidden);
    }

    /// Premier reveil de la session : la fenetre n'a jamais ete masquee par
    /// `hide_to_tray` (lancement `--tray`, ou reveil d'une seconde instance
    /// avant tout masquage). Sans memoire, on ouvre le compact -- comportement
    /// conserve d'avant le lot.
    #[test]
    fn show_from_tray_sans_memoire_ouvre_le_compact() {
        let mut app = tests_support::fixture_test();
        app.config.compact = false;
        app.interface.show_settings = true;
        app.interface.hidden = true;
        assert!(app.interface.mode_avant_masquage.is_none());

        let ctx = contexte(&app);
        app.show_from_tray(&ctx);

        assert!(app.config.compact);
        assert!(!app.interface.show_settings);
        assert!(!app.interface.hidden);
        assert!(app.interface.wants_tray_anchor);
    }

    /// Decision figee du lot : la revue est FERMEE au masquage et n'est pas
    /// restauree au reveil. Elle liste le lot en cours, qui aura tourne
    /// pendant le masquage.
    #[test]
    fn masquer_ferme_la_revue_et_le_reveil_ne_la_rouvre_pas() {
        let mut app = tests_support::fixture_test();
        app.interface.hidden = false;
        app.review_state.review = Some(crate::ReviewKind::Current);
        app.review_state.review_dims = vec!["1920x1080".to_owned()];
        app.review_state.review_needed_w = Some(700.0);

        let ctx = contexte(&app);
        app.hide_to_tray(&ctx);
        assert!(app.review_state.review.is_none());
        assert!(app.review_state.review_dims.is_empty());
        assert!(app.review_state.review_needed_w.is_none());

        app.show_from_tray(&ctx);
        assert!(app.review_state.review.is_none());
    }

    /// La memoire est a usage unique : un second reveil sans masquage
    /// intermediaire ne rejoue pas un mode perime.
    #[test]
    fn la_memoire_du_mode_est_consommee_par_le_reveil() {
        let mut app = tests_support::fixture_test();
        app.config.compact = false;
        app.interface.hidden = false;

        let ctx = contexte(&app);
        app.hide_to_tray(&ctx);
        assert!(app.interface.mode_avant_masquage.is_some());
        app.show_from_tray(&ctx);
        assert!(app.interface.mode_avant_masquage.is_none());
    }

    #[test]
    fn show_from_tray_arme_wants_foreground_apres_tray() {
        let mut app = tests_support::fixture_test();
        app.interface.hidden = false;
        let ctx = contexte(&app);
        app.hide_to_tray(&ctx);
        assert!(!app.interface.wants_foreground_apres_tray);
        app.show_from_tray(&ctx);
        assert!(app.interface.wants_foreground_apres_tray);
    }

    #[test]
    fn hide_to_tray_desarme_wants_foreground_apres_tray() {
        let mut app = tests_support::fixture_test();
        app.interface.hidden = false;
        app.interface.wants_foreground_apres_tray = true;
        let ctx = contexte(&app);
        app.hide_to_tray(&ctx);
        assert!(!app.interface.wants_foreground_apres_tray);
    }

    #[test]
    fn action_next_n_arme_pas_wants_foreground_apres_tray() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        app.action_next();
        assert!(!app.interface.wants_foreground_apres_tray);
    }
}

#[cfg(test)]
mod tests_params {
    use crate::app_update::tests_support;
    use crate::config::{CouleursBandes, IntervallesSession, PresetIntervalle};

    #[test]
    fn couleurs_bandes_reinitialisables() {
        let mut app = tests_support::fixture_test();
        app.config.couleurs_bandes.progression = "#010203".into();
        app.config.couleurs_bandes = CouleursBandes::default();
        assert_eq!(app.config.couleurs_bandes, CouleursBandes::default());
    }

    #[test]
    fn preset_pomodoro_fixe_duree_et_pause() {
        let (d, p, r) =
            IntervallesSession::valeurs_preset(PresetIntervalle::Pomodoro).expect("preset");
        let mut session = IntervallesSession {
            duree_secs: d,
            pause_secs: p,
            repetitions: r,
            ..IntervallesSession::default()
        };
        session.normaliser();
        assert_eq!(session.duree_secs, 25 * 60);
        assert_eq!(session.pause_secs, 5 * 60);
        assert_eq!(session.repetitions, 4);
    }
}

#[cfg(test)]
mod tests_vue_parametres {
    use crate::app_update::tests_support;

    #[test]
    fn bascule_vue_active_le_mode_compact() {
        let mut app = tests_support::fixture_test();
        app.config.compact = false;
        app.action_basculer_vue(true);
        assert!(app.config.compact);
        assert!(app.interface.wants_tray_anchor);
        assert!(app.interface.last_auto_size.is_none());
    }

    #[test]
    fn bascule_vue_active_le_mode_etendu() {
        let mut app = tests_support::fixture_test();
        app.config.compact = true;
        app.action_basculer_vue(false);
        assert!(!app.config.compact);
        assert!(app.interface.wants_tray_anchor);
    }

    #[test]
    fn ouvrir_parametres_active_show_settings() {
        let mut app = tests_support::fixture_test();
        app.interface.show_settings = false;
        app.action_ouvrir_parametres();
        assert!(app.interface.show_settings);
    }

    #[test]
    fn fermer_parametres_desactive_show_settings() {
        let mut app = tests_support::fixture_test();
        app.interface.show_settings = true;
        app.action_fermer_parametres();
        assert!(!app.interface.show_settings);
    }

    #[test]
    fn action_basculer_vue_n_arme_pas_wants_foreground_apres_tray() {
        let mut app = tests_support::fixture_test();
        app.action_basculer_vue(false);
        assert!(!app.interface.wants_foreground_apres_tray);
    }

    #[test]
    fn vue_etendue_depuis_parametres_compacte_ferme_parametres() {
        let mut app = tests_support::fixture_test();
        app.config.compact = true;
        app.interface.show_settings = true;
        app.action_basculer_vue(false);
        assert!(!app.config.compact);
        assert!(!app.interface.show_settings);
    }

    #[test]
    fn fermer_parametres_conserve_la_vue_compacte() {
        let mut app = tests_support::fixture_test();
        app.config.compact = true;
        app.interface.show_settings = true;
        app.action_fermer_parametres();
        assert!(app.config.compact);
        assert!(!app.interface.show_settings);
    }

    #[test]
    fn bascule_vers_compact_ne_ferme_pas_parametres() {
        let mut app = tests_support::fixture_test();
        app.config.compact = false;
        app.interface.show_settings = true;
        app.action_basculer_vue(true);
        assert!(app.config.compact);
        assert!(app.interface.show_settings);
    }
}

#[cfg(test)]
mod tests_noir {
    use super::action_stop;
    use crate::app_update::tests_support;

    #[test]
    fn noir_conserve_le_lot_courant_pour_reprendre() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        let lot = vec![
            std::path::PathBuf::from("C:/vitral_test_noir_a.jpg"),
            std::path::PathBuf::from("C:/vitral_test_noir_b.jpg"),
        ];
        app.media.current_batch = lot.clone();

        let dw = app.media.dw.clone();
        let fonds_avant: Vec<(u32, String)> = (0..app.media.monitor_count)
            .filter_map(|i| {
                crate::wallpaper::get_wallpaper(&app.media.dw, i)
                    .ok()
                    .map(|p| (i, p))
            })
            .collect();
        struct RestaureFonds {
            dw: windows::Win32::UI::Shell::IDesktopWallpaper,
            fonds: Vec<(u32, String)>,
        }
        impl Drop for RestaureFonds {
            fn drop(&mut self) {
                for (i, chemin) in &self.fonds {
                    let _ =
                        crate::wallpaper::set_wallpaper(&self.dw, *i, std::path::Path::new(chemin));
                }
            }
        }
        let _restaure = RestaureFonds {
            dw,
            fonds: fonds_avant,
        };

        action_stop(&mut app);

        assert!(app.rotation.running, "NOIR ne doit pas arreter la rotation");
        assert!(
            app.rotation.ecran_noir,
            "NOIR doit activer l'ecran noir, pas seulement la pause"
        );
        assert_eq!(
            app.media.current_batch, lot,
            "le lot courant doit rester pour pouvoir reprendre"
        );

        action_stop(&mut app);
        assert!(app.rotation.running);
        assert!(
            !app.rotation.ecran_noir,
            "le second clic NOIR doit quitter l'ecran noir"
        );
    }

    #[test]
    fn noir_bascule_pause_sans_couper_running() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        assert!(app.rotation.pause_reste.is_none());

        action_stop(&mut app);
        assert!(app.rotation.running, "NOIR ne doit pas arreter la rotation");
        assert!(app.rotation.pause_reste.is_some());

        action_stop(&mut app);
        assert!(app.rotation.running);
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn noir_ignore_si_rotation_arretee() {
        let mut app = tests_support::fixture_test();
        assert!(!app.rotation.running);
        action_stop(&mut app);
        assert!(!app.rotation.running);
        assert!(app.rotation.pause_reste.is_none());
    }

    fn app_en_noir_avec_lot() -> (crate::App, Vec<std::path::PathBuf>) {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        app.rotation.ecran_noir = true;
        app.rotation.pause_reste = Some(std::time::Duration::from_secs(5));
        let lot = vec![
            std::path::PathBuf::from("C:/vitral_test_verrou_a.jpg"),
            std::path::PathBuf::from("C:/vitral_test_verrou_b.jpg"),
        ];
        app.media.current_batch = lot.clone();
        (app, lot)
    }

    #[test]
    fn suivant_sous_noir_est_noop() {
        let (mut app, lot) = app_en_noir_avec_lot();
        let tick = app.rotation.next_tick;
        app.action_next();
        assert!(app.rotation.ecran_noir);
        assert_eq!(app.media.current_batch, lot);
        assert!(app.rotation.pause_reste.is_some());
        assert_eq!(app.rotation.next_tick, tick);
    }

    #[test]
    fn precedent_sous_noir_est_noop() {
        let (mut app, lot) = app_en_noir_avec_lot();
        let tick = app.rotation.next_tick;
        app.action_previous();
        assert!(app.rotation.ecran_noir);
        assert_eq!(app.media.current_batch, lot);
        assert!(app.rotation.pause_reste.is_some());
        assert_eq!(app.rotation.next_tick, tick);
    }

    #[test]
    fn pause_sous_noir_est_noop() {
        let (mut app, _) = app_en_noir_avec_lot();
        app.basculer_pause();
        assert!(app.rotation.ecran_noir);
        assert!(app.rotation.pause_reste.is_some());
        app.set_pause(false);
        assert!(app.rotation.pause_reste.is_some());
        assert!(app.rotation.ecran_noir);
    }

    #[test]
    fn tick_sous_noir_est_noop() {
        let (mut app, lot) = app_en_noir_avec_lot();
        app.rotation.pause_reste = None;
        app.rotation.next_tick = std::time::Instant::now() - std::time::Duration::from_secs(1);
        let tick = app.rotation.next_tick;
        super::minuterie::executer_etape(&mut app);
        assert!(app.rotation.ecran_noir);
        assert_eq!(app.media.current_batch, lot);
        assert_eq!(app.rotation.next_tick, tick);
    }

    #[test]
    fn arreter_leve_le_noir() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        app.rotation.ecran_noir = true;
        let dw = app.media.dw.clone();
        let fonds_avant: Vec<(u32, String)> = (0..app.media.monitor_count)
            .filter_map(|i| {
                crate::wallpaper::get_wallpaper(&app.media.dw, i)
                    .ok()
                    .map(|p| (i, p))
            })
            .collect();
        struct RestaureFonds {
            dw: windows::Win32::UI::Shell::IDesktopWallpaper,
            fonds: Vec<(u32, String)>,
        }
        impl Drop for RestaureFonds {
            fn drop(&mut self) {
                for (i, chemin) in &self.fonds {
                    let _ =
                        crate::wallpaper::set_wallpaper(&self.dw, *i, std::path::Path::new(chemin));
                }
            }
        }
        let _restaure = RestaureFonds {
            dw,
            fonds: fonds_avant,
        };
        let _ = app.set_rotation_enabled(false);
        super::bascule::executer_bascule(&mut app, false);
        assert!(!app.rotation.ecran_noir);
        assert!(!app.rotation.running);
    }
}

#[cfg(test)]
mod tests_stop_acp {
    use crate::acp::DecisionStop;
    use crate::app_update::tests_support;

    #[test]
    fn arretee_ne_mute_pas() {
        let mut app = tests_support::fixture_test();
        assert!(!app.rotation.running);
        assert_eq!(app.set_stop(true), DecisionStop::RotationArretee);
        assert_eq!(app.set_stop(false), DecisionStop::RotationArretee);
        assert!(!app.rotation.ecran_noir);
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn deja_si_meme_etat() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        assert_eq!(app.set_stop(false), DecisionStop::DejaDansLEtat);
        assert!(!app.rotation.ecran_noir);
    }

    #[test]
    fn appliquer_allume_et_no_op_ensuite() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        let dw = app.media.dw.clone();
        let fonds_avant: Vec<(u32, String)> = (0..app.media.monitor_count)
            .filter_map(|i| {
                crate::wallpaper::get_wallpaper(&app.media.dw, i)
                    .ok()
                    .map(|p| (i, p))
            })
            .collect();
        struct RestaureFonds {
            dw: windows::Win32::UI::Shell::IDesktopWallpaper,
            fonds: Vec<(u32, String)>,
        }
        impl Drop for RestaureFonds {
            fn drop(&mut self) {
                for (i, chemin) in &self.fonds {
                    let _ =
                        crate::wallpaper::set_wallpaper(&self.dw, *i, std::path::Path::new(chemin));
                }
            }
        }
        let _restaure = RestaureFonds {
            dw,
            fonds: fonds_avant,
        };

        assert_eq!(
            app.set_stop(true),
            DecisionStop::Appliquer { enabled: true }
        );
        assert!(app.rotation.ecran_noir);
        assert!(app.rotation.pause_reste.is_some());
        assert_eq!(app.set_stop(true), DecisionStop::DejaDansLEtat);
        assert_eq!(
            app.set_stop(false),
            DecisionStop::Appliquer { enabled: false }
        );
        assert!(!app.rotation.ecran_noir);
        assert!(app.rotation.pause_reste.is_none());
    }
}

#[cfg(test)]
mod tests_pas_acp {
    use crate::acp::DecisionPas;
    use crate::app_update::tests_support;

    #[test]
    fn arretee_ne_mute_pas() {
        let mut app = tests_support::fixture_test();
        assert!(!app.rotation.running);
        assert_eq!(app.advance(), DecisionPas::RotationArretee);
        assert_eq!(app.previous(), DecisionPas::RotationArretee);
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn advance_sort_de_pause_et_n_est_pas_idempotent() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        assert_eq!(
            app.set_pause(true),
            crate::acp::DecisionPause::Appliquer { paused: true }
        );
        assert!(app.rotation.pause_reste.is_some());
        assert_eq!(app.advance(), DecisionPas::Appliquer);
        assert!(app.rotation.pause_reste.is_none());
        assert_eq!(app.advance(), DecisionPas::Appliquer);
    }

    #[test]
    fn previous_sort_de_pause() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        assert_eq!(
            app.set_pause(true),
            crate::acp::DecisionPause::Appliquer { paused: true }
        );
        assert_eq!(app.previous(), DecisionPas::Appliquer);
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn advance_sous_stop_est_precondition() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        app.rotation.ecran_noir = true;
        app.rotation.pause_reste = Some(std::time::Duration::from_secs(5));
        let lot = vec![
            std::path::PathBuf::from("C:/vitral_test_pas_a.jpg"),
            std::path::PathBuf::from("C:/vitral_test_pas_b.jpg"),
        ];
        app.media.current_batch = lot.clone();
        let tick = app.rotation.next_tick;
        assert_eq!(app.advance(), DecisionPas::RotationArretee);
        assert!(app.rotation.ecran_noir);
        assert_eq!(app.media.current_batch, lot);
        assert!(app.rotation.pause_reste.is_some());
        assert_eq!(app.rotation.next_tick, tick);
    }

    #[test]
    fn previous_sous_stop_est_precondition() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        app.rotation.ecran_noir = true;
        app.rotation.pause_reste = Some(std::time::Duration::from_secs(5));
        let lot = vec![
            std::path::PathBuf::from("C:/vitral_test_pas_a.jpg"),
            std::path::PathBuf::from("C:/vitral_test_pas_b.jpg"),
        ];
        app.media.current_batch = lot.clone();
        assert_eq!(app.previous(), DecisionPas::RotationArretee);
        assert!(app.rotation.ecran_noir);
        assert_eq!(app.media.current_batch, lot);
        assert!(app.rotation.pause_reste.is_some());
    }
}
