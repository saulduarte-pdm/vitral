//! Onglet Dossiers : gestion extraite de la vue étendue.

use crate::App;

/// Pose l'onglet Dossiers. La liste prend le reste sous la barre d'onglets
/// (chips + toolbar + filtre inchangés).
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    app.ui_gestion_dossiers(ui);
}

/// Rangée Confirmer / Annuler : sous la toolbar, seulement s'il reste des
/// dossiers et que l'utilisateur a armé « Tout supprimer ».
pub(crate) fn confirmation_retrait_visible(confirm: bool, n_dossiers: usize) -> bool {
    confirm && n_dossiers > 0
}

#[cfg(test)]
mod tests {
    use super::confirmation_retrait_visible;

    #[test]
    fn confirmation_sous_la_toolbar_seulement_si_dossiers() {
        assert!(confirmation_retrait_visible(true, 3));
        assert!(!confirmation_retrait_visible(false, 3));
        assert!(
            !confirmation_retrait_visible(true, 0),
            "liste vide : pas de rangée fantôme"
        );
        assert!(!confirmation_retrait_visible(false, 0));
    }

    #[test]
    fn filtrer_reste_quand_confirmation_armee() {
        // Filtrer / Tout supprimer restent posés : la confirmation n'est
        // jamais un remplacement de la ligne 2, seulement une rangée en plus.
        assert!(confirmation_retrait_visible(true, 1));
    }
}
