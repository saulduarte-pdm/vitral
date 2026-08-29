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
mod minuterie;
mod mise_en_page;
mod rafraichissement;
mod tray;
mod videos;

#[cfg(test)]
mod tests_support;

use crate::App;

fn executer_debut_de_frame(app: &mut App, ctx: &egui::Context) {
    extinction::executer(app, ctx);
    rafraichissement::executer(app, ctx);
    bascule::executer_etape(app, ctx);
}

fn executer_apres_hwnd(app: &mut App, ctx: &egui::Context) {
    fenetre::autoplay(app);
    // Applique la préférence de thème (clair / sombre / suivi système).
    ctx.set_theme(egui::ThemePreference::from(app.config.theme));
    // Apres set_theme, ctx.theme() reflete le clair/sombre resolu (Auto inclus).
    let sys_dark = ctx.theme() == egui::Theme::Dark;
    let pal = crate::ds::Palette::depuis_config(&app.config, sys_dark);
    if app.interface.cached_palette != Some(pal) {
        app.interface.cached_palette = Some(pal);
        crate::ds::apply_style(ctx, pal);
    }
    fenetre::installer_handlers(app, ctx);
    tray::dispatcher_raccourcis(app, ctx);
    tray::dispatcher_tray(app, ctx);
    fenetre::reveil_instance(app, ctx);
    fenetre::fermeture_minimisation(app, ctx);
    fenetre::capture_touche(app, ctx);
    minuterie::sonde_plein_ecran(app);
    minuterie::pause_video_sync(app);
    minuterie::executer_etape(app);
    tray::sync_langue(app);
    tray::sync_etat_icone(app);
    tray::sync_profils(app);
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

    #[test]
    fn show_from_tray_ouvre_le_mode_compact() {
        let mut app = tests_support::fixture_test();
        app.config.compact = false;
        app.interface.show_settings = true;
        app.interface.hidden = true;

        let ctx = egui::Context::default();
        tests_support::preparer_contexte_egui(&ctx, app.interface.lang);
        app.show_from_tray(&ctx);

        assert!(app.config.compact);
        assert!(!app.interface.show_settings);
        assert!(!app.interface.hidden);
        assert!(app.interface.wants_tray_anchor);
    }
}

#[cfg(test)]
mod tests_params {
    use crate::app_update::tests_support;
    use crate::config::{CouleursBandes, IntervallesSession, PresetIntervalle};

    #[test]
    fn fixture_params_onglet_general_par_defaut() {
        let app = tests_support::fixture_test();
        assert_eq!(
            app.interface.params_onglet,
            crate::params::OngletParams::General
        );
    }

    #[test]
    fn couleurs_bandes_reinitialisables() {
        let mut app = tests_support::fixture_test();
        app.config.couleurs_bandes.progression = "#010203".into();
        app.config.couleurs_bandes = CouleursBandes::defaut();
        assert_eq!(app.config.couleurs_bandes, CouleursBandes::defaut());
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
}
