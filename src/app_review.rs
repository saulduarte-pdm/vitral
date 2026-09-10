//! Bloc de domaine revue : etat de rendu du panneau de revue detaillee.
//!
//! Ephemere : aucun de ces champs n'est serialise (voir `state::State`), ils
//! sont recalcules a l'ouverture de la revue ou au rendu.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::rotation;
use crate::scanner;
use crate::shellops;
use crate::wallpaper;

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

impl crate::App {
    /// Ferme la revue et libere ses caches (dimensions d'ecran, durees video,
    /// largeur mesuree) : tous sont recalcules a la prochaine ouverture,
    /// aucun n'est persiste.
    ///
    /// Appele par le bouton "Fermer la revue", par Echap (voir
    /// `ui_bas::revue`), et par `hide_to_tray` -- la revue ne survit pas a un
    /// masquage.
    pub(crate) fn fermer_revue(&mut self) {
        self.review_state.review = None;
        self.review_state.review_dims.clear();
        self.review_state.review_durations.clear();
        self.review_state.review_needed_w = None;
    }

    /// Calcule les dimensions de chaque ecran (appel COM), retourne un Vec<String>
    /// de la forme "WxH" pour les n premiers ecrans. Appele une seule fois a
    /// l'ouverture de la revue ; le resultat est cache dans review_dims.
    pub(crate) fn compute_review_dims(&self, n: usize) -> Vec<String> {
        (0..n)
            .map(|i| {
                wallpaper::monitor_rect(&self.media.dw, i as u32)
                    .map(|r| format!("{}x{}", r.right - r.left, r.bottom - r.top))
                    .unwrap_or_default()
            })
            .collect()
    }

    /// Duree formatee d'un media pour la revue, via le cache par chemin.
    ///
    /// Lit la propriete Shell System.Media.Duration au premier passage d'un
    /// chemin (un seul appel COM par fichier, jamais par frame), puis sert le
    /// cache. Chaine vide pour les images ou si la propriete est indisponible
    /// (l'echec est aussi cache : pas de nouvel essai a chaque frame).
    pub(crate) fn review_duration(&mut self, path: &Path) -> String {
        if !scanner::is_video(path) {
            return String::new();
        }
        self.review_state
            .review_durations
            .entry(path.to_path_buf())
            .or_insert_with(|| {
                shellops::media_duration_secs(path)
                    .map(rotation::format_duration)
                    .unwrap_or_default()
            })
            .clone()
    }
}
