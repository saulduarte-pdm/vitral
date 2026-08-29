//! Pied partage : intervalle (compact), bascule vue, engrenage Parametres.

use crate::config::MIN_INTERVAL_SECS;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Pied compact : intervalle ±, bascule etendue, engrenage.
pub(in crate::ui_bas) fn poser_compact(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let n = app.config.interval_secs;
    let lbl_int = tr(lang, TrKey::TitreIntervalle);
    let valeur = format!("{n} {}", tr(lang, TrKey::LabelSecondes));
    bande(ui, |ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), PIED_H),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                texte_median(
                    ui,
                    lbl_int,
                    FONT_BODY,
                    ui.visuals().weak_text_color(),
                    PIED_H,
                );
                texte_median(ui, &valeur, FONT_BODY, ui.visuals().text_color(), PIED_H);
                plus_moins_median(ui, PIED_H, PIED_PLUSMOINS_S, false, || {
                    bump_interval(app, -1)
                });
                plus_moins_median(ui, PIED_H, PIED_PLUSMOINS_S, true, || bump_interval(app, 1));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ajouter_controles_vue_parametres(app, ui);
                });
            },
        );
    });
}

/// Pied etendu : reinitialiser cycle, quitter, bascule compacte, engrenage.
pub(in crate::ui_bas) fn poser_etendu(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    bande(ui, |ui| {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ajouter_controles_vue_parametres(app, ui);
                app.ui_actions_destructives_compact(ui, 0.0);
                let lib = tr(lang, TrKey::BtnReinitialiserCycle);
                let w = ui.available_width().clamp(120.0, 220.0);
                if button_neutral_sized(ui, lib, w, BTN_H_MD).clicked() {
                    app.action_reset_cycle();
                }
            });
        });
    });
}

fn ajouter_controles_vue_parametres(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let tip_bascule = if app.config.compact {
        tr(lang, TrKey::BtnVueEtendue)
    } else {
        tr(lang, TrKey::BtnVueCompacte)
    };
    ui.spacing_mut().item_spacing.x = PIED_GAP;
    if bouton_parametres_pied(ui, tr(lang, TrKey::BtnParametres)).clicked() {
        app.action_ouvrir_parametres();
    }
    if bouton_basculer_vue_pied(ui, tip_bascule).clicked() {
        app.action_basculer_vue(!app.config.compact);
    }
}

fn bump_interval(app: &mut App, delta: i64) {
    let v = (app.config.interval_secs as i64 + delta).max(MIN_INTERVAL_SECS as i64) as u64;
    app.config.interval_secs = v;
    app.rotation.interval_input = v.to_string();
    app.persist();
}

/// Libelle du pied, hauteur `h` : meme mediane que Vue etendue.
fn texte_median(ui: &mut egui::Ui, texte: &str, size: f32, couleur: egui::Color32, h: f32) {
    let font = egui::FontId::monospace(size);
    let galley = ui.fonts(|f| f.layout_no_wrap(texte.to_owned(), font, couleur));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(galley.size().x + 4.0, h), egui::Sense::hover());
    let pos = egui::pos2(rect.left() + 2.0, rect.center().y - size * 0.5);
    ui.painter().galley(pos, galley, couleur);
}

fn plus_moins_median(
    ui: &mut egui::Ui,
    rangee_h: f32,
    bouton_s: f32,
    plus: bool,
    mut on_click: impl FnMut(),
) {
    ui.allocate_ui_with_layout(
        egui::vec2(bouton_s, rangee_h),
        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
        |ui| {
            let resp = if plus {
                bouton_plus(ui, bouton_s)
            } else {
                bouton_moins(ui, bouton_s)
            };
            if resp.clicked() {
                on_click();
            }
        },
    );
}

fn bouton_moins(ui: &mut egui::Ui, s: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(s, s), egui::Sense::click());
    peindre_fond_bouton(ui, rect, &resp);
    let barre = egui::Rect::from_center_size(rect.center(), egui::vec2(9.0, 1.5));
    ui.painter()
        .rect_filled(barre, 0.0, ui.style().interact(&resp).text_color());
    resp
}

fn bouton_plus(ui: &mut egui::Ui, s: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(s, s), egui::Sense::click());
    peindre_fond_bouton(ui, rect, &resp);
    let c = ui.style().interact(&resp).text_color();
    ui.painter().rect_filled(
        egui::Rect::from_center_size(rect.center(), egui::vec2(9.0, 1.5)),
        0.0,
        c,
    );
    ui.painter().rect_filled(
        egui::Rect::from_center_size(rect.center(), egui::vec2(1.5, 9.0)),
        0.0,
        c,
    );
    resp
}

fn peindre_fond_bouton(ui: &egui::Ui, rect: egui::Rect, resp: &egui::Response) {
    let vis = ui.style().interact(resp);
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(RADIUS), vis.bg_fill);
    if vis.bg_stroke.width > 0.0 {
        ui.painter()
            .rect_stroke(rect, egui::Rounding::same(RADIUS), vis.bg_stroke);
    }
}

#[cfg(test)]
mod tests {
    use crate::ds::{PIED_H, PIED_PLUSMOINS_S};

    #[test]
    fn seeks_meme_case() {
        assert_eq!(PIED_H, 26.0);
        assert_eq!(PIED_PLUSMOINS_S, 20.0);
        const { assert!(PIED_PLUSMOINS_S < PIED_H) };
    }
}
