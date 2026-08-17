//! Bloc de domaine revue : etat de rendu du panneau de revue detaillee.
//!
//! Ephemere : aucun de ces champs n'est serialise (voir `state::State`), ils
//! sont recalcules a l'ouverture de la revue ou au rendu.

use std::collections::HashMap;
use std::path::PathBuf;

/// Quel lot le panneau de revue affiche.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReviewKind {
    Current,
    Previous,
}

/// Etat de rendu de la revue, regroupe hors de la racine plate de `App`.
#[derive(Default)]
pub(crate) struct ReviewState {
    /// Lot affiché par le panneau de revue, le cas échéant.
    pub(crate) review: Option<ReviewKind>,
    /// Dimensions des ecrans au moment de l'ouverture de la revue (calcule une seule
    /// fois via COM a l'ouverture, reutilise a chaque frame pendant que la revue est ouverte).
    pub(crate) review_dims: Vec<String>,
    /// Largeur interieure de fenetre necessaire pour afficher la ligne la plus
    /// longue de la revue sans elision (mesuree pendant le rendu, voir ui.rs).
    /// Sert au dimensionnement automatique revue ouverte (closure `largeur`),
    /// bornee entre la largeur du mode et REVIEW_W. None avant le premier rendu.
    pub(crate) review_needed_w: Option<f32>,
    /// Cache des durees des videos affichees dans la revue, par chemin.
    /// Rempli a la demande (un seul appel COM par fichier, jamais par frame) :
    /// le lot courant peut changer pendant que la revue est ouverte (rotation,
    /// Fond suivant), un instantane indexe par position serait perime.
    /// Chaine vide si la propriete est indisponible. Vide a la fermeture.
    pub(crate) review_durations: HashMap<PathBuf, String>,
}
