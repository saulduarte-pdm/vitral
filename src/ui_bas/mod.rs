//! Panneau du bas de l'interface (`App::ui_panneau_bas`).
//!
//! Compact : console de régie. Étendu : pied (transport + puits + intervalle + reset + quitter) ;
//! la table d'historique vit dans le panneau central.

mod compact;
#[allow(dead_code)]
mod intervalle;
mod etendu;
#[allow(dead_code)]
mod pied;
#[allow(dead_code)]
mod prolonger;
mod revue;

use crate::app_interface::NiveauStatut;
use crate::ds::{ligne_statut, ligne_statut_action, palette_ui, AMBER, SPACING_XS};
use crate::i18n::{tr, TrKey};
use crate::App;

impl App {
    /// Affiche le panneau du bas. Capture la hauteur dans `self.interface.bottom_used_h`.
    pub(crate) fn ui_panneau_bas(&mut self, ctx: &egui::Context) {
        self.ensure_stitch_textures(ctx);
        // Ecrans reellement actifs (connectes ET non exclus) parmi les
        // monitor_count comptes par le shell : lu UNE FOIS ici, avant les
        // sections qui en dependent (revue, carte Prolonger, puits d'ecrans),
        // pour eviter un appel COM par ligne. Le calcul lui-meme est mis en
        // cache et rafraichi au plus une fois par demi-seconde (voir
        // App::rafraichir_ecrans_actifs) : la topologie d'affichage ne bouge
        // qu'au branchement d'un ecran.
        self.rafraichir_ecrans_actifs();
        let ecrans_actifs: Vec<usize> = self.media.ecrans_actifs.clone();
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

/// Ligne de message vivante, posee juste sous la bande statut (P0-1).
///
/// Lit `interface.status`, qui accumule depuis toujours des phrases que
/// personne n'affichait (scan, cycle epuise, corbeille, erreurs de
/// sauvegarde). Rien n'est dessine tant qu'aucun message n'est vivant : la
/// console garde exactement sa hauteur d'avant.
///
/// Reveille la boucle egui a l'expiration : elle dort sinon jusqu'au prochain
/// tick de rotation, et le message resterait affiche bien au-dela de son TTL.
///
/// Cas particulier P0-5 : quand `interface.cycle_epuise` est vrai, le TTL
/// n'est pas consulte. Le message d'epuisement (ambre) reste affiche sans
/// limite de duree -- il ne disparait qu'au reset du cycle ou des que des
/// images redeviennent disponibles. Le bouton de relance n'accompagne le
/// message qu'en vue etendue (decision D5 : pas de CTA en compact).
pub(in crate::ui_bas) fn ligne_message(app: &mut App, ui: &mut egui::Ui) {
    if app.interface.cycle_epuise {
        let texte = tr(app.interface.lang, TrKey::StatutToutesVues).to_owned();
        let nom_accessible = tr(app.interface.lang, TrKey::StatusLigne).to_owned();
        ui.add_space(SPACING_XS);
        if app.config.compact {
            // Decision D5 : pas de CTA en compact, le texte seul.
            ligne_statut(
                ui,
                &texte,
                AMBER,
                ui.visuals().text_color(),
                &nom_accessible,
            );
        } else {
            let libelle_bouton =
                tr(app.interface.lang, TrKey::BtnRecommencerCycleInline).to_owned();
            let relance = ligne_statut_action(
                ui,
                &texte,
                AMBER,
                ui.visuals().text_color(),
                &nom_accessible,
                &libelle_bouton,
            );
            if relance {
                app.action_reset_cycle();
            }
        }
        return;
    }

    let maintenant = std::time::Instant::now();
    let Some((texte, niveau)) = app.interface.status.visible_a(maintenant) else {
        return;
    };
    let pal = palette_ui(ui);
    let (temoin_couleur_msg, encre) = match niveau {
        NiveauStatut::Info => (
            ui.visuals().weak_text_color(),
            ui.visuals().weak_text_color(),
        ),
        NiveauStatut::Avertissement => (AMBER, ui.visuals().text_color()),
        NiveauStatut::Erreur => (pal.oxide_label(), ui.visuals().text_color()),
    };
    ui.add_space(SPACING_XS);
    ligne_statut(
        ui,
        texte,
        temoin_couleur_msg,
        encre,
        tr(app.interface.lang, TrKey::StatusLigne),
    );
    if let Some(reste) = app.interface.status.reste_a(maintenant) {
        ui.ctx().request_repaint_after(reste);
    }
}
