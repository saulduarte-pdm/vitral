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
pub(crate) fn confirmation_reset_visible(confirm: bool, n_dossiers: usize, n_vues: usize) -> bool {
    confirm && n_dossiers > 0 && n_vues > 0
}

/// Bouton « Tout recommencer » : actif s'il y a au moins un dossier et au
/// moins une image vue (filtre ignoré : `n_vues` = total des vues, pas la
/// liste filtrée).
pub(crate) fn tout_recommencer_actif(n_dossiers: usize, n_vues: usize) -> bool {
    n_dossiers > 0 && n_vues > 0
}

/// Largeur d'une colonne dans une rangée de `n` boutons égaux, `spacing`
/// entre chacun. `n == 0` → 0.
pub(crate) fn largeur_colonnes_egales(avail: f32, spacing: f32, n: usize) -> f32 {
    if n == 0 {
        return 0.0;
    }
    (avail - spacing * (n - 1) as f32) / n as f32
}

#[cfg(test)]
mod tests {
    use super::{
        confirmation_reset_visible, confirmation_retrait_visible, largeur_colonnes_egales,
        tout_recommencer_actif,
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
        // Filtrer reste posé (ligne 1 à trois) : la confirmation n'est
        // jamais un remplacement de la toolbar, seulement une rangée en plus.
        assert!(confirmation_retrait_visible(true, 1));
    }

    #[test]
    fn ligne1_trois_colonnes_egales_deux_gouttieres() {
        assert_eq!(largeur_colonnes_egales(302.0, 8.0, 3), (302.0 - 16.0) / 3.0);
        assert_eq!(largeur_colonnes_egales(100.0, 8.0, 2), 46.0);
        assert_eq!(largeur_colonnes_egales(90.0, 0.0, 3), 30.0);
        assert_eq!(largeur_colonnes_egales(50.0, 8.0, 0), 0.0);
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
