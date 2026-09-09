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
    // Bande titree comme les autres sections (titre mono capitale au-dessus
    // du cadre), et boutons au meme gabarit que ceux de la table session :
    // Ouvrir neutre, retrait des favoris a l'encre saumon.
    bande_section(ui, tr(app.interface.lang, TrKey::TitreFavorisListe), |ui| {
        if app.state.favoris.is_empty() {
            ui.label(tr(app.interface.lang, TrKey::LabelAucunFavori));
        } else {
            let chemins = app.state.favoris.clone();
            let h = super::hauteur_liste_bannis(ui.available_height());
            bounded_scroll(ui, "favoris_scroll", h, |ui| {
                for path in chemins.iter().rev() {
                    let full = path.display().to_string();
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = ACTION_BTN_GAP;
                            if bouton_action(
                                ui,
                                tr(app.interface.lang, TrKey::TrayActionFavoriRetirer),
                                true,
                            )
                            .clicked()
                            {
                                a_retirer = Some(path.clone());
                            }
                            if bouton_action(ui, tr(app.interface.lang, TrKey::BtnOuvrir), false)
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
