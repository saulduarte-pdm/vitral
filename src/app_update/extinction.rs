//! Etape "extinction" du cycle : extinction Windows demandee.

use crate::App;

pub(in crate::app_update) fn executer(app: &mut App, ctx: &egui::Context) {
    #[cfg(test)]
    super::tests_support::trace_etape("extinction");

    // Extinction Windows demandee (voir extinction.rs) : place tout en
    // tete d'update, avant tout autre travail, pour nettoyer (noircir
    // les ecrans, tuer mpv) au plus tot. Garde `!self.interface.quitting` : ne pas
    // relancer action_quitter si une fermeture est deja en cours (Quitter
    // depuis le tray, par exemple). Le signal ne part qu'APRES le
    // nettoyage complet : la procedure de fenetre d'ecoute attend ce
    // signal (ou son propre delai maximum) avant de repondre a Windows,
    // sans quoi Windows pourrait tuer le process au milieu du nettoyage.
    if app.rotation.extinction.est_demandee() && !app.interface.quitting {
        app.action_quitter(ctx, "extinction windows");
        app.rotation.extinction.signaler_nettoyage_termine();
    }
}
