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

/// Echantillon d'un modele : le fond, et la couleur principale au centre.
/// Rend vrai au clic.
fn echantillon(ui: &mut egui::Ui, nom: &str, fond: &str, accent: &str, choisi: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(40.0, ACTION_BTN_H), egui::Sense::click());
    let resp = resp.on_hover_text(format!("{nom} · {fond} · {accent}"));
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, choisi, nom)
    });
    let ins = Instrument::de(ui);
    let (Some(fond), Some(accent)) = (parse_hex(fond), parse_hex(accent)) else {
        return false;
    };
    let bord = if choisi || resp.hovered() {
        egui::Stroke::new(2.0, ins.encre)
    } else {
        egui::Stroke::new(1.0, ins.filet)
    };
    let cadre = rect.shrink(1.0);
    ui.painter().rect(cadre, 3.0, fond_retenu(fond), bord);
    ui.painter()
        .rect_filled(cadre.shrink2(egui::vec2(9.0, 7.0)), 2.0, accent);
    anneau_focus(ui, rect, &resp);
    resp.clicked()
}

/// Rangee des modeles, suivie des couleurs composees a la main si un modele
/// les a remplacees. Rend vrai si les couleurs ont change.
fn modeles(ui: &mut egui::Ui, lang: crate::i18n::Lang, couleurs: &mut CouleursModerne) -> bool {
    let titre = tr(lang, TrKey::ModelesCouleurs);
    ui.label(egui::RichText::new(titre).size(FONT_UI_SMALL));
    let mut choix = None;
    for (i, (fond, accent)) in MODELES.into_iter().enumerate() {
        let nom = format!("{titre} {}", i + 1);
        if echantillon(ui, &nom, fond, accent, couleurs.est(fond, accent)) {
            choix = Some((fond.to_owned(), accent.to_owned()));
        }
    }
    if let Some((fond, accent)) = couleurs.libre.clone() {
        ui.add_space(SPACING_XS);
        let perso = tr(lang, TrKey::ThemePerso);
        ui.label(egui::RichText::new(perso).size(FONT_UI_SMALL));
        if echantillon(ui, perso, &fond, &accent, couleurs.est(&fond, &accent)) {
            choix = Some((fond, accent));
        }
    }
    let Some((fond, accent)) = choix.filter(|(f, a)| !couleurs.est(f, a)) else {
        return false;
    };
    couleurs.remplacer(&fond, &accent);
    true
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
    let mut change = ui
        .allocate_ui_with_layout(taille, ligne, |ui| {
            ui.spacing_mut().item_spacing.x = SPACING_XS;
            modeles(ui, lang, &mut couleurs)
        })
        .inner;
    ui.add_space(SPACING_XS);
    ui.allocate_ui_with_layout(taille, ligne, |ui| {
        ui.spacing_mut().item_spacing.x = SPACING_XS;
        change |= pastille(ui, tr(lang, TrKey::CouleurFond), &mut couleurs.fond);
        ui.add_space(SPACING_XS);
        change |= pastille(ui, tr(lang, TrKey::CouleurPrincipale), &mut couleurs.accent);
        ui.add_space(SPACING_XS);
        if bouton_action(ui, tr(lang, TrKey::BtnRetablirCouleurs), false).clicked() {
            let sombre = couleurs.lire().is_none_or(|(fond, _)| fond_sombre(fond));
            let origine = CouleursModerne::du_theme(sombre);
            couleurs.remplacer(&origine.fond, &origine.accent);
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
