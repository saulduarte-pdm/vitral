//! Onglet Dossiers : gestion extraite de la vue étendue.

use crate::App;

/// Pose l'onglet Dossiers. La liste prend le reste sous la barre d'onglets
/// (chips + toolbar + filtre inchangés).
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    app.ui_gestion_dossiers_pleine_hauteur(ui);
}
