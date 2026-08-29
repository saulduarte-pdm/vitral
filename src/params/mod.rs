//! Navigation par onglets de la page Paramètres (Général, Apparence, Bandes, Intervalles).

mod onglet_bandes;
mod onglet_intervalles;

use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Onglet actif dans la page Paramètres (non persisté).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub(crate) enum OngletParams {
    #[default]
    General,
    Apparence,
    Bandes,
    Intervalles,
}

impl App {
    /// Barre d'onglets Paramètres (segmentée, pleine largeur).
    #[allow(dead_code)]
    pub(crate) fn params_navigation(&mut self, ui: &mut egui::Ui) {
        let lang = self.interface.lang;
        let cur = self.interface.params_onglet;
        let mut changed = false;
        segmented_track(ui, |ui| {
            for (onglet, key) in [
                (OngletParams::General, TrKey::OngletParamsGeneral),
                (OngletParams::Apparence, TrKey::OngletParamsApparence),
                (OngletParams::Bandes, TrKey::OngletParamsBandes),
                (OngletParams::Intervalles, TrKey::OngletParamsIntervalles),
            ] {
                if pill_selected(ui, cur == onglet, tr(lang, key)).clicked() {
                    self.interface.params_onglet = onglet;
                    changed = true;
                }
            }
        });
        if changed {
            ui.ctx().request_repaint();
        }
    }

    /// Contenu de l'onglet Bandes ou Intervalles (les autres restent dans `ui_parametres`).
    #[allow(dead_code)]
    pub(crate) fn params_contenu_onglet(&mut self, ui: &mut egui::Ui) {
        match self.interface.params_onglet {
            OngletParams::Bandes => onglet_bandes::poser(self, ui),
            OngletParams::Intervalles => onglet_intervalles::poser(self, ui),
            OngletParams::General | OngletParams::Apparence => {}
        }
    }

    /// Vrai si l'onglet actif délègue tout le corps à `params`.
    #[allow(dead_code)]
    pub(crate) fn params_onglet_dedie(&self) -> bool {
        matches!(
            self.interface.params_onglet,
            OngletParams::Bandes | OngletParams::Intervalles
        )
    }

    /// Vrai si le contenu « Général » doit s'afficher (onglet Général ou Apparence vide).
    #[allow(dead_code)]
    pub(crate) fn params_affiche_general(&self) -> bool {
        matches!(
            self.interface.params_onglet,
            OngletParams::General | OngletParams::Apparence
        )
    }
}

pub(crate) fn poser_bandes(app: &mut App, ui: &mut egui::Ui) {
    onglet_bandes::poser(app, ui);
}

pub(crate) fn poser_intervalles(app: &mut App, ui: &mut egui::Ui) {
    onglet_intervalles::poser(app, ui);
}
