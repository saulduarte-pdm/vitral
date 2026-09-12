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

/// Rangée Confirmer tout recommencer / Annuler : sous la toolbar, seulement
/// s'il reste des dossiers, au moins une image vue, et que l'utilisateur a
/// armé « Tout recommencer ».
pub(crate) fn confirmation_reset_visible(
    confirm: bool,
    n_dossiers: usize,
    n_vues: usize,
) -> bool {
    confirm && n_dossiers > 0 && n_vues > 0
}

/// Bouton « Tout recommencer » : actif s'il y a au moins un dossier et au
/// moins une image vue (filtre ignoré : `n_vues` = total des vues, pas la
/// liste filtrée).
pub(crate) fn tout_recommencer_actif(n_dossiers: usize, n_vues: usize) -> bool {
    n_dossiers > 0 && n_vues > 0
}

#[cfg(test)]
mod tests {
    use super::{
        confirmation_reset_visible, confirmation_retrait_visible, tout_recommencer_actif,
    };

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

    #[test]
    fn confirmation_reset_sous_la_toolbar_seulement_si_vues() {
        assert!(confirmation_reset_visible(true, 3, 10));
        assert!(!confirmation_reset_visible(false, 3, 10));
        assert!(
            !confirmation_reset_visible(true, 0, 10),
            "liste vide : pas de rangée fantôme"
        );
        assert!(
            !confirmation_reset_visible(true, 3, 0),
            "aucune vue : pas de rangée fantôme"
        );
        assert!(!confirmation_reset_visible(false, 0, 0));
    }

    #[test]
    fn tout_recommencer_gris_si_zero_vue_ou_zero_dossier() {
        assert!(tout_recommencer_actif(2, 5));
        assert!(!tout_recommencer_actif(0, 5));
        assert!(!tout_recommencer_actif(2, 0));
        assert!(!tout_recommencer_actif(0, 0));
    }

    #[test]
    fn filtrer_reste_quand_confirmation_reset_armee() {
        assert!(confirmation_reset_visible(true, 1, 1));
    }
}
