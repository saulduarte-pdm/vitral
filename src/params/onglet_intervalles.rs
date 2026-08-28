//! Onglet Paramètres « Intervalles » : presets + champs validés.

use crate::config::{IntervallesSession, PresetIntervalle, MIN_INTERVAL_SECS, MIN_PAUSE_SECS};
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

fn appliquer_preset(session: &mut IntervallesSession, preset: PresetIntervalle) {
    session.preset = preset;
    if let Some((d, p, r)) = IntervallesSession::valeurs_preset(preset) {
        session.duree_secs = d;
        session.pause_secs = p;
        session.repetitions = r;
    }
    session.normaliser();
}

fn format_duree(secs: u64, lang: crate::i18n::Lang) -> String {
    if secs >= 60 && secs.is_multiple_of(60) {
        format!("{} {}", secs / 60, tr(lang, TrKey::LabelUniteMinutes))
    } else {
        format!("{secs} {}", tr(lang, TrKey::LabelSecondes))
    }
}

/// Pose le contenu de l'onglet Intervalles.
pub(in crate::params) fn poser(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    bande_section(ui, tr(lang, TrKey::TitreBandeIntervalles), |ui| {
        let gap = ui.spacing().item_spacing.x;
        let w = (ui.available_width() - gap) / 2.0;
        let mut dirty = false;
        let cur = app.config.intervalles_session.preset;
        ui.horizontal_wrapped(|ui| {
            let presets = [
                (PresetIntervalle::Pomodoro, TrKey::PresetPomodoro, "25+5 ×4"),
                (
                    PresetIntervalle::CinquanteDix,
                    TrKey::PresetCinquanteDix,
                    "50+10",
                ),
                (
                    PresetIntervalle::QuatreVingtVingt,
                    TrKey::PresetQuatreVingtVingt,
                    "90+20",
                ),
                (
                    PresetIntervalle::Personnalise,
                    TrKey::PresetPersonnalise,
                    "—",
                ),
            ];
            for (preset, key, detail) in presets {
                if carte_preset_intervalle(ui, cur == preset, tr(lang, key), detail, w).clicked() {
                    appliquer_preset(&mut app.config.intervalles_session, preset);
                    if preset != PresetIntervalle::Personnalise {
                        app.config.interval_secs = app.config.intervalles_session.duree_secs;
                        app.rotation.interval_input = app.config.interval_secs.to_string();
                    }
                    dirty = true;
                }
                ui.add_space(gap);
            }
        });
        ui.add_space(BANDE_SECTION_GAP);
        let session = &mut app.config.intervalles_session;
        let mut duree = session.duree_secs as i64;
        let mut pause = session.pause_secs as i64;
        let mut reps = session.repetitions as i64;
        ui.horizontal(|ui| {
            ui.label(tr(lang, TrKey::LabelDureeSession));
            if ui
                .add(egui::DragValue::new(&mut duree).range(MIN_INTERVAL_SECS as i64..=86_400))
                .changed()
            {
                session.preset = PresetIntervalle::Personnalise;
                session.duree_secs = duree as u64;
                session.normaliser();
                app.config.interval_secs = session.duree_secs;
                app.rotation.interval_input = session.duree_secs.to_string();
                dirty = true;
            }
            ui.label(format_duree(session.duree_secs, lang));
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, TrKey::LabelPauseSession));
            if ui
                .add(egui::DragValue::new(&mut pause).range(MIN_PAUSE_SECS as i64..=86_400))
                .changed()
            {
                session.preset = PresetIntervalle::Personnalise;
                session.pause_secs = pause as u64;
                session.normaliser();
                dirty = true;
            }
            ui.label(format_duree(session.pause_secs, lang));
        });
        ui.horizontal(|ui| {
            ui.label(tr(lang, TrKey::LabelRepetitions));
            if ui
                .add(egui::DragValue::new(&mut reps).range(
                    crate::config::MIN_REPETITIONS as i64..=crate::config::MAX_REPETITIONS as i64,
                ))
                .changed()
            {
                session.preset = PresetIntervalle::Personnalise;
                session.repetitions = reps as u32;
                session.normaliser();
                dirty = true;
            }
        });
        if dirty {
            app.persist();
        }
    });
}
