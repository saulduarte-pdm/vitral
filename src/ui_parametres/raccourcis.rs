//! Carte Raccourcis de la page Parametres.
//!
//! Modificateurs communs de la capture, table des six actions avec leur
//! combinaison courante (signalee en rouge si en conflit) et bouton de
//! reinitialisation. Extrait de `ui_parametres.rs` sans changement de
//! comportement : meme ordre d'emission des widgets, memes mutations.

use crate::config::Hotkeys;
use crate::ds::*;
use crate::hotkeys;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Pose la carte Raccourcis dans `ui`. Le separateur de section qui la precede
/// reste a la charge du parent.
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    card(ui, |ui| {
        ui.label(
            egui::RichText::new(tr(app.interface.lang, TrKey::TitreRaccourcis))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(SPACING_XS);
        // Modificateurs communs aux cases de la capture.
        ui.horizontal(|ui| {
            ui.label(tr(app.interface.lang, TrKey::LabelModificateurs));
            ui.checkbox(
                &mut app.interface.capture_ctrl,
                tr(app.interface.lang, TrKey::ModCtrl),
            );
            ui.checkbox(
                &mut app.interface.capture_alt,
                tr(app.interface.lang, TrKey::ModAlt),
            );
            ui.checkbox(
                &mut app.interface.capture_shift,
                tr(app.interface.lang, TrKey::ModMaj),
            );
            ui.checkbox(
                &mut app.interface.capture_win,
                tr(app.interface.lang, TrKey::ModWin),
            );
        });
        ui.add_space(SPACING_XS);

        let action_defs: [(hotkeys::HotkeyAction, &str); 6] = [
            (
                hotkeys::HotkeyAction::ReviewCurrent,
                tr(app.interface.lang, TrKey::BtnRevoirEnCours),
            ),
            (
                hotkeys::HotkeyAction::ReviewPrevious,
                tr(app.interface.lang, TrKey::ActionRevoirPrecedentes),
            ),
            (
                hotkeys::HotkeyAction::Next,
                tr(app.interface.lang, TrKey::BtnFondSuivant),
            ),
            (
                hotkeys::HotkeyAction::Previous,
                tr(app.interface.lang, TrKey::BtnFondPrecedent),
            ),
            (
                hotkeys::HotkeyAction::Pause,
                tr(app.interface.lang, TrKey::ActionPauseReprise),
            ),
            (
                hotkeys::HotkeyAction::ToggleWindow,
                tr(app.interface.lang, TrKey::ActionAfficherMasquerFenetre),
            ),
        ];
        let combos = [
            app.config.hotkeys.review_current.clone(),
            app.config.hotkeys.review_previous.clone(),
            app.config.hotkeys.next.clone(),
            app.config.hotkeys.previous.clone(),
            app.config.hotkeys.pause.clone(),
            app.config.hotkeys.window.clone(),
        ];

        let mut reset = false;
        let mut set_action: Option<hotkeys::HotkeyAction> = None;

        for ((action, label), combo) in action_defs.iter().zip(combos.iter()) {
            let is_conflict = app.interface.hotkey_conflicts.contains(action);
            ui.horizontal(|ui| {
                ui.label(*label);
                if is_conflict {
                    status_label(
                        ui,
                        &format!(
                            "{}{}",
                            hotkeys::display_combo(combo),
                            tr(app.interface.lang, TrKey::SuffixeDejaUtilise)
                        ),
                        StatusKind::Error,
                    );
                } else {
                    ui.label(hotkeys::display_combo(combo));
                }
                if app.interface.capturing == Some(*action) {
                    ui.label(tr(app.interface.lang, TrKey::StatutAppuieTouche));
                } else if ui
                    .small_button(icon_label(
                        Icon::Keyboard,
                        tr(app.interface.lang, TrKey::BtnDefinirTouche),
                    ))
                    .clicked()
                {
                    set_action = Some(*action);
                }
            });
        }

        ui.add_space(SPACING_XS);
        if ui
            .button(tr(app.interface.lang, TrKey::BtnReinitialiserRaccourcis))
            .clicked()
        {
            reset = true;
        }

        if let Some(action) = set_action {
            app.interface.capturing = Some(action);
        }
        if reset {
            app.config.hotkeys = Hotkeys::default();
            app.reapply_hotkeys();
        }
    });
}
