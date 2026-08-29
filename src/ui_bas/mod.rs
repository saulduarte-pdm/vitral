//! Panneau du bas de l'interface (`App::ui_panneau_bas`).
//!
//! Compact : console de régie. Étendu : pied (transport + puits + reset + quitter) ;
//! la table d'historique vit dans le panneau central.

mod compact;
mod etendu;
#[allow(dead_code)]
mod pied;
#[allow(dead_code)]
mod prolonger;
#[allow(dead_code)]
mod revue;

use crate::rotation::indices_ecrans_actifs;
use crate::App;

impl App {
    /// Affiche le panneau du bas. Capture la hauteur dans `self.interface.bottom_used_h`.
    pub(crate) fn ui_panneau_bas(&mut self, ctx: &egui::Context) {
        self.ensure_stitch_textures(ctx);
        let ecrans_actifs: Vec<usize> =
            indices_ecrans_actifs(self.media.monitor_count as usize, |i| {
                self.ecran_utilisable(i)
            });
        let mut panneau = egui::TopBottomPanel::bottom("panneau_bas");
        panneau = panneau.frame(
            egui::Frame::none()
                .fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(12.0, 10.0)),
        );
        panneau.show(ctx, |ui| {
            if self.config.compact {
                compact::poser(self, ui, ctx, &ecrans_actifs);
            } else {
                etendu::poser_pied(self, ui, ctx, &ecrans_actifs);
            }
            self.interface.bottom_used_h = ui.min_rect().height();
        });
    }

    /// Table d'historique + statut de la vue étendue (panneau central).
    pub(crate) fn ui_panneau_etendu_central(&mut self, ctx: &egui::Context) {
        etendu::poser_central(self, ctx);
    }
}
