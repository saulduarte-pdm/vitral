//! Page Parametres de l'interface (`App::ui_page_parametres`).
//!
//! Remplace les panneaux habituels quand `show_settings` est vrai : bouton
//! Retour, barre d'onglets (Général · Dossiers · Favoris · Bannis ·
//! Raccourcis · Avancé), contenu de l'onglet courant. Chaque onglet vit dans
//! son module.

mod avance;
mod bannis;
mod coquille;
mod couleurs;
mod dossiers;
mod ecrans;
mod favoris;
mod jetons;
mod langue;
mod profils;
mod raccourcis;
mod systeme;
mod theme;

pub(crate) use dossiers::{
    confirmation_reset_visible, confirmation_retrait_visible, largeur_colonnes_egales,
    tout_recommencer_actif,
};

use crate::app_interface::OngletParametres;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Hauteur de liste pleine : tout l'espace restant sous la bande, moins la
/// respiration du bas, sans jamais descendre sous le plancher historique
/// `SCROLL_BAN_H` (fenetre courte).
pub(in crate::ui_parametres) fn hauteur_liste_bannis(dispo: f32) -> f32 {
    (dispo - 8.0).max(SCROLL_BAN_H)
}

impl App {
    /// Affiche la page Parametres, en remplacement des panneaux habituels
    /// (panneau du bas + panneau central) quand `self.interface.show_settings` est vrai.
    pub(crate) fn ui_page_parametres(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            poser_retour(self, ui);
            ui.add_space(SPACING_XS);
            barre_onglets(self, ui);
            ui.add_space(BANDE_SECTION_GAP);

            let sys_dark = ctx.style().visuals.dark_mode;
            match self.interface.onglet_parametres {
                OngletParametres::General => {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            poser_general(self, ui, sys_dark);
                        });
                }
                OngletParametres::Dossiers => dossiers::poser(self, ui),
                OngletParametres::Favoris => favoris::poser(self, ui),
                OngletParametres::Bannis => bannis::poser(self, ui),
                OngletParametres::Raccourcis => {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            raccourcis::poser(self, ui);
                        });
                }
                OngletParametres::Avance => {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            avance::poser(self, ui);
                        });
                }
            }
        });
    }
}

fn poser_retour(app: &mut App, ui: &mut egui::Ui) {
    if app.config.compact {
        let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        ui.horizontal(|ui| {
            if button_neutral_sized(
                ui,
                egui::RichText::new(icon_label(
                    Icon::ArrowLeft,
                    tr(app.interface.lang, TrKey::BtnRetour),
                ))
                .size(FONT_BUTTON),
                w,
                BTN_H_MD,
            )
            .clicked()
            {
                app.action_fermer_parametres();
            }
            if button_neutral_sized(
                ui,
                egui::RichText::new(tr(app.interface.lang, TrKey::BtnVueEtendue)).size(FONT_BUTTON),
                w,
                BTN_H_MD,
            )
            .clicked()
            {
                app.action_basculer_vue(false);
            }
        });
    } else if button_neutral_sized(
        ui,
        egui::RichText::new(icon_label(
            Icon::ArrowLeft,
            tr(app.interface.lang, TrKey::BtnRetour),
        ))
        .size(FONT_BUTTON),
        ui.available_width(),
        BTN_H_MD,
    )
    .clicked()
    {
        app.action_fermer_parametres();
    }
}

/// Barre d'onglets : une piste segmentée, puces à largeur répartie (même
/// gabarit que THÈME).
fn barre_onglets(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let courant = app.interface.onglet_parametres;
    let libelles: Vec<&str> = OngletParametres::TOUTES
        .iter()
        .map(|o| tr(lang, o.cle()))
        .collect();
    let nat: Vec<f32> = libelles.iter().map(|t| largeur_puce(ui, t)).collect();
    let part = theme::part_par_puce(ui.available_width() - theme::largeur_piste(&nat), nat.len());
    let mut clique = None;
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), PISTE_H),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            piste_segmentee(ui, |ui| {
                for (i, (onglet, texte)) in OngletParametres::TOUTES
                    .iter()
                    .zip(libelles.iter())
                    .enumerate()
                {
                    if puce(ui, courant == *onglet, texte, nat[i] + part).clicked() {
                        clique = Some(*onglet);
                    }
                }
            });
        },
    );
    if let Some(o) = clique {
        app.interface.onglet_parametres = o;
    }
}

fn poser_general(app: &mut App, ui: &mut egui::Ui, sys_dark: bool) {
    if let Some(coquille) = coquille::poser(app, ui) {
        app.choisir_coquille(coquille);
    }

    section_separator(ui);
    let choix = theme::poser(app, ui);
    theme::appliquer(app, choix, sys_dark);
    if app.interface.jetons_ouverts && !app.moderne() {
        section_separator(ui);
        jetons::poser(app, ui);
    }

    section_separator(ui);
    let choix_langue = langue::poser(app, ui);
    langue::appliquer(app, choix_langue);

    section_separator(ui);
    profils::poser(app, ui);

    section_separator(ui);
    systeme::poser(app, ui);

    section_separator(ui);
    ecrans::poser(app, ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    #[test]
    fn hauteur_liste_bannis_prend_le_reste_sans_passer_sous_le_plancher() {
        assert_eq!(hauteur_liste_bannis(400.0), 392.0);
        assert_eq!(hauteur_liste_bannis(98.0), SCROLL_BAN_H);
        assert_eq!(hauteur_liste_bannis(0.0), SCROLL_BAN_H);
        assert_eq!(hauteur_liste_bannis(-50.0), SCROLL_BAN_H);
    }

    #[test]
    fn libelles_onglets_distincts_dans_chaque_langue() {
        for lang in Lang::TOUTES.iter().copied() {
            let l: Vec<&str> = OngletParametres::TOUTES
                .iter()
                .map(|o| tr(lang, o.cle()))
                .collect();
            for (i, a) in l.iter().enumerate() {
                assert!(!a.trim().is_empty(), "{lang:?} onglet {i}");
                assert_eq!(l.iter().filter(|b| *b == a).count(), 1, "{a} en double");
            }
        }
    }

    #[test]
    fn puce_raccourcis_distincte_du_titre_de_bande() {
        for lang in Lang::TOUTES.iter().copied() {
            let puce = tr(lang, OngletParametres::Raccourcis.cle());
            let titre = tr(lang, TrKey::TitreRaccourcis);
            assert!(!puce.trim().is_empty(), "{lang:?} puce Raccourcis vide");
            assert_ne!(puce, titre, "{lang:?} puce == titre de bande");
        }
    }

    #[test]
    fn puce_avance_distincte_des_quatre_titres_de_bande() {
        let titres_bandes = [
            TrKey::BandeSynchronisation,
            TrKey::BandeHistoriqueAvance,
            TrKey::BandeVideoAvance,
            TrKey::BandeDiagnostic,
        ];
        for lang in Lang::TOUTES.iter().copied() {
            let puce = tr(lang, OngletParametres::Avance.cle());
            assert!(!puce.trim().is_empty(), "{lang:?} puce Avance vide");
            for cle in titres_bandes {
                let titre = tr(lang, cle);
                assert_ne!(puce, titre, "{lang:?} puce == titre de bande {cle:?}");
            }
        }
    }
}
