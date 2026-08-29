//! Onglet Paramètres « Bandes » : sliders RGB + aperçu temps réel.

use egui::Color32;

use crate::config::CouleursBandes;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

fn hex_vers_color32(hex: &str) -> Color32 {
    let s = hex.trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return Color32::from_rgb(r, g, b);
        }
    }
    Color32::WHITE
}

fn color32_vers_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

fn slider_couleur(ui: &mut egui::Ui, label: &str, hex: &mut String) -> bool {
    let c = hex_vers_color32(hex);
    let mut r = c.r();
    let mut g = c.g();
    let mut b = c.b();
    let mut changed = false;
    ui.label(label);
    ui.horizontal(|ui| {
        if slider_composante_bande(ui, "R", &mut r) {
            changed = true;
        }
        if slider_composante_bande(ui, "G", &mut g) {
            changed = true;
        }
        if slider_composante_bande(ui, "B", &mut b) {
            changed = true;
        }
    });
    if changed {
        *hex = color32_vers_hex(Color32::from_rgb(r, g, b));
    }
    changed
}

/// Pose le contenu de l'onglet Bandes.
pub(in crate::params) fn poser(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    bande_section(ui, tr(lang, TrKey::TitreBandesCouleurs), |ui| {
        let mut dirty = false;
        let couleurs = &mut app.config.couleurs_bandes;
        if slider_couleur(
            ui,
            tr(lang, TrKey::LabelCouleurProgression),
            &mut couleurs.progression,
        ) {
            dirty = true;
        }
        ui.add_space(SPACING_XS);
        if slider_couleur(
            ui,
            tr(lang, TrKey::LabelCouleurStatut),
            &mut couleurs.statut,
        ) {
            dirty = true;
        }
        ui.add_space(SPACING_XS);
        if slider_couleur(
            ui,
            tr(lang, TrKey::LabelCouleurAlerte),
            &mut couleurs.alerte,
        ) {
            dirty = true;
        }
        ui.add_space(BANDE_SECTION_GAP);
        ui.label(
            egui::RichText::new(tr(lang, TrKey::TitreApercuBandes))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(SPACING_XS);
        let snap = couleurs.clone();
        apercu_bandes_couleur(
            ui,
            hex_vers_color32(&snap.progression),
            hex_vers_color32(&snap.statut),
            hex_vers_color32(&snap.alerte),
        );
        ui.add_space(BANDE_SECTION_GAP);
        if button_neutral_sized(
            ui,
            tr(lang, TrKey::BtnReinitialiserBandes),
            ui.available_width(),
            BTN_H_MD,
        )
        .clicked()
        {
            app.config.couleurs_bandes = CouleursBandes::defaut();
            dirty = true;
        }
        if dirty {
            app.persist();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_hex_color32() {
        let hex = "#D8624A";
        let c = hex_vers_color32(hex);
        assert_eq!(color32_vers_hex(c), hex);
    }
}
