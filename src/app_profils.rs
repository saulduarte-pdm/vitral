//! Bloc de domaine profils/favoris : saisie UI et caches tray du profil actif
//! et du profil virtuel Favoris.
//!
//! Frontiere explicite avec les blocs et structures voisins :
//! - l'historique par source active (profil reel ou Favoris) reste dans
//!   `app_historique::HistoriqueState`, indexe par la cle du profil courant ;
//! - la liste des profils (`Config::profils`), le profil actif
//!   (`Config::profil_actif`) et l'activation du profil virtuel Favoris
//!   (`Config::favoris_actif`) restent dans `Config` (voir `src/config.rs`),
//!   persistes tels quels et hors de ce regroupement.

use crate::tray;

/// Etat en memoire de la saisie et des caches tray du domaine profils/favoris,
/// regroupe hors de la racine plate de `App`.
#[derive(Default)]
pub(crate) struct ProfilsState {
    /// Contenu du champ de nom de la carte Profils (page Parametres). Nom
    /// BRUT (chaine vide pour le profil par defaut implicite), pas le libelle
    /// traduit (voir `profil::libelle`).
    pub(crate) profil_nom_input: String,
    /// Dernier etat du sous-menu Profils envoye au tray (libelle, est_actif)
    /// pour chaque profil, dans l'ordre de `config.profils` (sous-lot 3b).
    /// Meme motif que `tray_hist_envoye` : evite tout appel au menu natif
    /// quand rien n'a change. Invalide au changement de langue comme
    /// `tray_hist_envoye` (le libelle du profil par defaut est traduit), et
    /// aussi de facon inconditionnelle apres un clic sur `TrayAction::Profil`
    /// (voir `app_update.rs`) : un `CheckMenuItem` de muda coche/decoche sa
    /// propre case au clic sans le dire a l'appli, donc cliquer sur le
    /// profil deja actif ne changerait pas notre etat et laisserait l'item
    /// decoche sans cette invalidation forcee.
    pub(crate) tray_profils_envoye: Option<Vec<tray::SpecProfil>>,
    /// Derniers etats de favori envoyes au tray (un `EtatFavoriEcran` par
    /// ecran actif) pour les items "Ajouter/Retirer des favoris", compares
    /// par valeur. Invalide au changement de langue comme
    /// `tray_ban_envoye`/`tray_hist_envoye` (les suffixes sont traduits).
    pub(crate) tray_favoris_envoye: Option<Vec<tray::EtatFavoriEcran>>,
}
