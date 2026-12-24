//! Bande INTERFACE de la page Parametres : Legacy ou Moderne.

use crate::config::Coquille;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Pose la bande et rend la coquille demandee sur cette frame. Le choix est
/// applique par l'appelant, hors de la closure de rendu (meme motif que la
/// bande THEME).
pub(in crate::ui_parametres) fn poser(app: &App, ui: &mut egui::Ui) -> Option<Coquille> {
    let lang = app.interface.lang;
    let courante = app.interface.coquille;
    let mut choix = None;
    bande_section(ui, tr(lang, TrKey::TitreBandeInterface), |ui| {
        let puces = [
            (Coquille::Legacy, tr(lang, TrKey::PilleLegacy)),
            (Coquille::Moderne, tr(lang, TrKey::PilleModerne)),
        ];
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), PISTE_H),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                piste_segmentee(ui, |ui| {
                    for (coquille, texte) in puces {
                        let w = largeur_puce(ui, texte);
                        if puce(ui, courante == coquille, texte, w).clicked() {
                            choix = Some(coquille);
                        }
                    }
                });
            },
        );
        ui.add_space(SPACING_XS);
        ui.label(
            egui::RichText::new(tr(lang, TrKey::AideInterface))
                .size(FONT_UI_SMALL)
                .color(ui.visuals().weak_text_color()),
        );
    });
    choix
}
