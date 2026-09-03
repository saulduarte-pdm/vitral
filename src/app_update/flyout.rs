//! Affichage et cycle de vie du flyout tray (P2-5).

use crate::tray::flyout::{self, ResultatFlyout};
use crate::App;

use super::tray::executer_action_ecran;

/// Affiche le flyout si ouvert, gere fermeture et actions.
pub(in crate::app_update) fn executer(app: &mut App, ctx: &egui::Context) {
    if !app.interface.flyout_tray_ouvert {
        app.interface.flyout_tray_frames = 0;
        return;
    }

    app.interface.flyout_tray_frames = app.interface.flyout_tray_frames.saturating_add(1);
    app.rafraichir_ecrans_actifs();
    let etats = app.etats_ecrans();
    let lang = app.interface.lang;
    let ancre = app.interface.flyout_tray_ancre;
    let ppp = ctx.pixels_per_point();
    let frames = app.interface.flyout_tray_frames;

    let builder = flyout::viewport_builder(ancre.0, ancre.1, &etats, lang, ppp);
    let viewport_id = flyout::viewport_id();

    let mut resultat = None;
    ctx.show_viewport_immediate(viewport_id, builder, |ctx, class| {
        if class == egui::ViewportClass::Embedded {
            // Backend sans multi-viewport : pas de flyout independant.
            resultat = Some(ResultatFlyout::Fermer);
            return;
        }
        // Theme aligne sur la fenetre principale.
        if let Some(pal) = app.interface.cached_palette {
            crate::ds::apply_style(ctx, pal);
        }
        resultat = flyout::dessiner_contenu(ctx, lang, &etats, frames);
    });

    match resultat {
        Some(ResultatFlyout::Fermer) => {
            app.interface.fermer_flyout_tray();
        }
        Some(ResultatFlyout::Action { ecran, action }) => {
            executer_action_ecran(app, ecran, action, ctx);
            ctx.request_repaint();
        }
        None => {}
    }
}
