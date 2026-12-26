//! Bloc de domaine historique : etat en memoire de l'historique par profil.
//!
//! Regroupe hors de la racine plate de `App` les champs geres par
//! `src/historique.rs` (le noyau pur) et consommes par `app_media.rs`,
//! `app_update.rs` et `ui_parametres.rs`. La forme persistee (`State::historiques`,
//! voir `src/state.rs`) n'est pas affectee par ce regroupement.

use std::path::PathBuf;

use crate::historique::HistoriqueSession;

/// Etat en memoire de l'historique de la source active, regroupe hors de la
/// racine plate de `App`.
#[derive(Default)]
pub(crate) struct HistoriqueState {
    /// Historique par ecran des derniers medias affiches, du plus recent au
    /// plus ancien, borne a `app_media::HISTORIQUE_MAX` entrees. Propre a la
    /// source active courante (profil reel ou Favoris) : charge depuis
    /// `state.historiques` a l'ouverture et a chaque bascule de source
    /// (`App::changer_source_historique`), sauve dans `state.historiques` par
    /// `persist_state` (voir `src/historique.rs`). Redimensionne aux memes
    /// endroits que `previous_batch` (voir `App::enregistrer_precedent`).
    pub(crate) historique: Vec<Vec<PathBuf>>,
    /// Vrai quand `historique` a change depuis la derniere `persist_state`
    /// (pose par `App::enregistrer_precedent` quand elle pousse reellement
    /// une entree). `apply_batch_on` s'en sert pour declencher `persist_state`
    /// meme quand ni `seen` ni `unreadable` n'ont change (recyclage d'une
    /// image deja vue). Remis a faux par
    /// `persist_state` elle-meme : pas de nouveau point d'ecriture disque,
    /// seulement un drapeau qui elargit une condition existante.
    pub(crate) historique_dirty: bool,
    /// Curseur de recul de session pour Fond precedent.
    ///
    /// `0` = on affiche le lot courant ; le prochain Fond precedent lit
    /// `historique[ecran][recul_index]`. Remis a 0 par `apply_batch_on`
    /// (tirage neuf : fin de video, etc.). `apply_next` ne le remet a 0
    /// que s'il n'y a plus de recul a defaire. Jamais persiste.
    pub(crate) recul_index: usize,
    /// Lot a l'ecran au moment du premier Fond precedent reussi.
    /// `historique` ne contient pas ce present. Jamais persiste.
    /// Vide par `apply_batch_on` seulement — pas par `apply_next`.
    pub(crate) lot_avant_recul: Vec<PathBuf>,
    /// Journal illimite de la session courante (vue etendue). Jamais persisté.
    pub(crate) session: HistoriqueSession,
}

impl HistoriqueState {
    /// Abandonne un retour en arriere en cours : le prochain « Suivant » tire
    /// dans la source active au lieu de remonter vers l'ancien present.
    pub(crate) fn oublier_recul(&mut self) {
        self.recul_index = 0;
        self.lot_avant_recul.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::HistoriqueState;

    #[test]
    fn recul_index_vaut_zero_par_defaut() {
        assert_eq!(HistoriqueState::default().recul_index, 0);
    }

    #[test]
    fn lot_avant_recul_vide_par_defaut() {
        assert!(HistoriqueState::default().lot_avant_recul.is_empty());
    }
}
