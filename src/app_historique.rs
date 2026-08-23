//! Bloc de domaine historique : etat en memoire de l'historique par profil et
//! du cache tray qu'il alimente.
//!
//! Regroupe hors de la racine plate de `App` les champs geres par
//! `src/historique.rs` (le noyau pur) et consommes par `app_media.rs`,
//! `app_update.rs` et `ui_parametres.rs`. La forme persistee (`State::historiques`,
//! voir `src/state.rs`) n'est pas affectee par ce regroupement.

use crate::tray;
use std::path::PathBuf;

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
    /// image deja vue, repose depuis le sous-menu tray). Remis a faux par
    /// `persist_state` elle-meme : pas de nouveau point d'ecriture disque,
    /// seulement un drapeau qui elargit une condition existante.
    pub(crate) historique_dirty: bool,
    /// Derniers etats d'historique envoyes au tray (ecran, medias du plus
    /// recent au plus ancien, chacun avec son etat de favori et de
    /// bannissement) pour les sous-menus "Fond precedent" etendus. Meme
    /// motif que `tray_ban_envoye` : evite tout appel au menu natif quand
    /// rien n'a change -- y compris quand seul l'etat favori/banni d'un
    /// media a change, sans quoi le sous-menu d'actions garderait un libelle
    /// perime ("Ajouter aux favoris" apres un ajout). Invalide au changement
    /// de langue comme `tray_ban_envoye`, sinon le libelle du sous-menu
    /// resterait dans l'ancienne langue.
    pub(crate) tray_hist_envoye: Option<Vec<(usize, Vec<tray::MediaHistorique>)>>,
}
