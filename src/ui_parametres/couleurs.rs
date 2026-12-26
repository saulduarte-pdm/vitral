//! Couleurs personnalisees de Moderne : fond et couleur principale, sous la
//! bande THEME quand la puce « Perso » est choisie. Les autres couleurs s'en
//! deduisent (`src/ds/couleurs_moderne.rs`).

use crate::config::CouleursModerne;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Pastille de couleur et son nom. Rend vrai si la couleur a change.
fn pastille(ui: &mut egui::Ui, nom: &str, hexa: &mut String) -> bool {
    let c = parse_hex(hexa).unwrap_or(egui::Color32::GRAY);
    let mut rvb = [c.r(), c.g(), c.b()];
    let change = ui
        .color_edit_button_srgb(&mut rvb)
        .on_hover_text(nom)
        .changed();
    ui.label(egui::RichText::new(nom).size(FONT_UI_SMALL));
    if change {
        *hexa = hex(egui::Color32::from_rgb(rvb[0], rvb[1], rvb[2]));
    }
    change
}

/// Couleurs retenues sur cette frame, et s'il faut les ecrire maintenant.
pub(in crate::ui_parametres) struct Edition {
    pub couleurs: CouleursModerne,
    pub ecrire: bool,
}

pub(in crate::ui_parametres) fn poser(app: &App, ui: &mut egui::Ui) -> Option<Edition> {
    let lang = app.interface.lang;
    let mut couleurs = app.config.couleurs_moderne.clone().filter(|c| c.actif)?;
    // Glisser dans le selecteur change la couleur a chaque frame : le fichier
    // n'est ecrit qu'une fois, au relachement.
    let id_attente = egui::Id::new("couleurs_moderne_a_ecrire");
    let mut attente = ui.data(|d| d.get_temp::<bool>(id_attente).unwrap_or(false));

    ui.add_space(SPACING_XS);
    let taille = egui::vec2(ui.available_width(), ACTION_BTN_H);
    let ligne = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(taille, ligne, |ui| {
        ui.spacing_mut().item_spacing.x = SPACING_XS;
        let mut change = pastille(ui, tr(lang, TrKey::CouleurFond), &mut couleurs.fond);
        ui.add_space(SPACING_XS);
        change |= pastille(ui, tr(lang, TrKey::CouleurPrincipale), &mut couleurs.accent);
        ui.add_space(SPACING_XS);
        if bouton_action(ui, tr(lang, TrKey::BtnRetablirCouleurs), false).clicked() {
            let sombre = couleurs.lire().is_none_or(|(fond, _)| fond_sombre(fond));
            couleurs = CouleursModerne::du_theme(sombre);
            change = true;
        }
        if change {
            attente = true;
            ui.ctx().request_repaint();
        }
    });
    ui.label(
        egui::RichText::new(tr(lang, TrKey::AideCouleurs))
            .size(FONT_UI_SMALL)
            .color(encre_faible(ui)),
    );
    let ecrire = attente && !ui.input(|i| i.pointer.any_down());
    ui.data_mut(|d| d.insert_temp(id_attente, attente && !ecrire));
    Some(Edition { couleurs, ecrire })
}
