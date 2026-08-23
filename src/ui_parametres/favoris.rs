//! Liste des favoris sur la page Parametres.
//!
//! Affiche `app.state.favoris` avec Ouvrir / Retirer. La case du profil
//! virtuel « Favoris » reste dans la carte Profils : on ne la duplique pas.

use crate::ds::*;
use crate::favoris;
use crate::i18n::{tr, TrKey};
use crate::{shellops, App};

/// Pose la carte Liste des favoris dans `ui`. Le separateur de section qui
/// la precede reste a la charge du parent.
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    let mut a_retirer: Option<std::path::PathBuf> = None;
    let mut a_ouvrir: Option<std::path::PathBuf> = None;
    card(ui, |ui| {
        ui.label(
            egui::RichText::new(tr(app.interface.lang, TrKey::TitreFavorisListe))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(SPACING_XS);
        if app.state.favoris.is_empty() {
            ui.label(tr(app.interface.lang, TrKey::LabelAucunFavori));
        } else {
            let chemins = app.state.favoris.clone();
            bounded_scroll(ui, "favoris_scroll", SCROLL_BAN_H, |ui| {
                for path in &chemins {
                    let full = path.display().to_string();
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button(tr(
                                    app.interface.lang,
                                    TrKey::TrayActionFavoriRetirer,
                                ))
                                .clicked()
                            {
                                a_retirer = Some(path.clone());
                            }
                            if ui
                                .small_button(tr(app.interface.lang, TrKey::BtnOuvrir))
                                .clicked()
                            {
                                a_ouvrir = Some(path.clone());
                            }
                            label_elide_px(ui, &full, &full);
                        });
                    });
                }
            });
        }
    });
    if let Some(path) = a_ouvrir {
        shellops::open_in_viewer(&path);
    }
    if let Some(path) = a_retirer {
        favoris::basculer(&mut app.state.favoris, &path);
        app.persist_state();
        if app.config.favoris_actif {
            app.refresh();
        }
    }
}
