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
    bande_section(ui, tr(app.interface.lang, TrKey::TitreRaccourcis), |ui| {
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

        // Libelle a gauche, puis un cluster ancre a l'EXTREME DROITE de la
        // bande : le bouton s'aligne ainsi sur « Retirer des favoris » et
        // « Supprimer » des autres bandes. La combinaison garde une largeur
        // MESUREE commune a toutes les lignes, pour que les boutons forment
        // une colonne nette malgre des raccourcis de longueurs inegales.
        let mesure = |t: &str| {
            ui.fonts(|f| {
                f.layout_no_wrap(
                    t.to_owned(),
                    egui::TextStyle::Body.resolve(ui.style()),
                    egui::Color32::PLACEHOLDER,
                )
                .size()
                .x
            })
        };
        let suffixe = tr(app.interface.lang, TrKey::SuffixeDejaUtilise);
        let w_action = action_defs
            .iter()
            .map(|(_, l)| mesure(l))
            .fold(0.0_f32, f32::max)
            + SPACING_XS;
        let w_combo = combos
            .iter()
            .map(|c| mesure(&format!("{}{}", hotkeys::display_combo(c), suffixe)))
            .fold(
                mesure(tr(app.interface.lang, TrKey::StatutAppuieTouche)),
                f32::max,
            )
            + SPACING_XS;

        for ((action, label), combo) in action_defs.iter().zip(combos.iter()) {
            let is_conflict = app.interface.hotkey_conflicts.contains(action);
            let en_capture = app.interface.capturing == Some(*action);
            let (texte, couleur) = if en_capture {
                (
                    tr(app.interface.lang, TrKey::StatutAppuieTouche).to_string(),
                    palette_ui(ui).oxide_label(),
                )
            } else if is_conflict {
                (
                    format!("{}{suffixe}", hotkeys::display_combo(combo)),
                    COLOR_ERROR,
                )
            } else {
                (
                    hotkeys::display_combo(combo),
                    ui.visuals().weak_text_color(),
                )
            };
            ui.horizontal(|ui| {
                // `add_sized` CENTRE son widget dans la cellule : les libelles
                // flottaient au milieu de leur colonne, creusant un trou de
                // largeur variable avant la combinaison. Ici le libelle est
                // cale a GAUCHE de sa cellule et la combinaison a DROITE de la
                // sienne, contre le bouton.
                ui.allocate_ui_with_layout(
                    egui::vec2(w_action, ACTION_BTN_H),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.add(egui::Label::new(egui::RichText::new(*label)).truncate());
                    },
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !en_capture
                        && bouton_action(ui, tr(app.interface.lang, TrKey::BtnDefinirTouche), false)
                            .clicked()
                    {
                        set_action = Some(*action);
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(w_combo, ACTION_BTN_H),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(egui::RichText::new(texte).color(couleur))
                                    .truncate(),
                            );
                        },
                    );
                });
            });
        }

        ui.add_space(SPACING_XS);
        if bouton_action(
            ui,
            tr(app.interface.lang, TrKey::BtnReinitialiserRaccourcis),
            false,
        )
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
