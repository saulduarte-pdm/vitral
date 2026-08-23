//! Icone de zone de notification et son menu.
//!
//! Deviation par rapport au code de reference : `MenuEvent::set_event_handler`
//! desactive le canal `MenuEvent::receiver()` (les deux sont mutuellement
//! exclusifs selon la doc muda). Le handler pousse l'action dans un
//! `Arc<SharedState>` draine par `poll()`.
//!
//! Reveil de la boucle eframe : le handler muda s'execute sur le FIL PRINCIPAL
//! (pendant la boucle modale de `TrackPopupMenu`). Or `ctx.request_repaint()`
//! appele depuis le fil principal ne reveille pas la boucle winit quand celle-ci
//! est en attente -> l'action restait en file jusqu'a une autre frame (plusieurs
//! secondes). Un appel `request_repaint()` depuis un THREAD TIERS, lui, reveille
//! bien la boucle. On dedie donc un thread waker qui dort sur une `Condvar`,
//! reveille par le handler, et qui appelle `request_repaint()` en cross-thread.
//! Aucun reveil au repos (pas de polling).

use std::sync::{Arc, Condvar, Mutex};
use tray_icon::menu::{CheckMenuItem, IconMenuItem, Menu, MenuId, Submenu};
use tray_icon::TrayIcon;

mod construction;
mod etat;
mod evenements;
mod icones;
mod menus;
mod specs_ecrans;
mod specs_historique;
mod specs_profils;

pub(crate) use specs_ecrans::{EtatBanEcran, EtatFavoriEcran};
pub(crate) use specs_historique::{EntreeHistorique, MediaHistorique};
pub(crate) use specs_profils::{profil_specs, CibleProfil, SpecProfil};

/// Action issue du menu tray.
///
/// Ne derive plus `Copy` depuis l'ajout de `Profil` (la `String` portee par
/// `CibleProfil::Reel` l'interdit) : chaque site qui consommait une action
/// par copie implicite est passe a une reference ou un `clone()` explicite.
#[derive(Clone, PartialEq, Eq)]
pub enum TrayAction {
    StartStop,
    Next,
    Previous,
    Pause,
    /// Action interne uniquement : clic sur l'en-tete "Vitral", qui ouvre
    /// la fenetre. Plus exposee comme item de menu distinct.
    Show,
    Blackout,
    Quit,
    /// Bascule vers la cible de profil donnee (sous-lot 3b, puis profil
    /// virtuel Favoris au lot 4c-c).
    ///
    /// La CIBLE (voir `CibleProfil`) est portee par l'action (pas un indice
    /// dans la liste des profils). Un rafraichissement du sous-menu Profils
    /// entre l'ouverture du menu et le clic (changement de langue, creation
    /// ou suppression d'un profil, bascule du mode favoris) ne peut ainsi
    /// jamais faire basculer vers la mauvaise cible.
    Profil {
        cible: CibleProfil,
    },
}

/// Donnees protegees partagees entre le handler tray, le thread waker et `poll()`.
struct Inner {
    /// Actions recues, en attente de drainage par `poll()`.
    pending: Vec<TrayAction>,
    /// Demande de reveil de la boucle eframe (consommee par le thread waker).
    wake: bool,
}

/// Etat partage entre le handler (fil principal), le thread waker et le fil egui.
struct SharedState {
    inner: Mutex<Inner>,
    cv: Condvar,
}

/// Icone tray et son menu.
pub struct Tray {
    icon: TrayIcon,
    /// Menu racine (clone partageant le meme objet natif que celui transmis a
    /// `TrayIconBuilder`).
    menu: Menu,
    /// Item Demarrer/Arreter conserve pour mettre a jour son libelle selon l'etat.
    startstop_item: IconMenuItem,
    /// Items retextables au changement de langue (voir `set_lang`). L'entete
    /// (le nom du produit) est un nom propre non traduit : elle n'a pas
    /// besoin d'etre conservee ici.
    next_item: IconMenuItem,
    previous_item: IconMenuItem,
    pause_item: IconMenuItem,
    blackout_item: IconMenuItem,
    quit_item: IconMenuItem,
    /// Identifiants des elements de menu (copies a la creation, avant transfert).
    /// L'en-tete (icone + nom) ouvre la fenetre.
    entete_id: MenuId,
    startstop_id: MenuId,
    next_id: MenuId,
    previous_id: MenuId,
    /// Sous-menu "Profils" : UNIQUE. Cree vide et desactive dans `Tray::new`,
    /// rempli par `set_profils`.
    profils_submenu: Submenu,
    /// Items enfants du sous-menu Profils (un par profil, coche pour le
    /// profil actif). Conserves pour pouvoir les retirer un a un du
    /// `Submenu` avant d'y ajouter les nouveaux enfants (voir
    /// `set_profils`).
    profil_children: Vec<CheckMenuItem>,
    /// Identifiants des enfants du sous-menu Profils : (id, cible). Partage
    /// avec le handler de `install_handler`. La cible typee (`CibleProfil`,
    /// nom brut pour un profil reel, pas le libelle traduit) est portee ici
    /// pour que le clic reste coherent meme si les profils ou le mode
    /// favoris ont change entre l'ouverture du menu et le clic.
    profil_ids: Arc<Mutex<Vec<(MenuId, CibleProfil)>>>,
    pause_id: MenuId,
    blackout_id: MenuId,
    quit_id: MenuId,
    /// Dernier etat de rotation transmis par `set_state` (running). Memorise
    /// pour que `set_lang` puisse retexter startstop_item sans dependre d'un
    /// second appel a `set_state` par l'appelant (solution la plus simple :
    /// un seul champ, pas de nouvelle methode dediee).
    last_running: bool,
    /// Dernier etat de pause transmis par `set_pause`. Meme motif que
    /// `last_running` : memorise pour que `set_lang` puisse retexter
    /// pause_item sans dependre d'un second appel a `set_pause` par
    /// l'appelant apres un changement de langue en pleine pause.
    last_pause: bool,
    /// Dernier `running` pour lequel les ICONES ont ete posees (icone de la
    /// zone de notification et icone de l'item Demarrer/Arreter). None avant
    /// la premiere pose.
    ///
    /// Indispensable : `set_state` est rappele a chaque rearmement du timer
    /// (donc a chaque rotation) pour rafraichir le tooltip, alors que les
    /// icones ne dependent que de `running`. Or chaque `IconMenuItem::set_icon`
    /// de muda cree un HBITMAP (`WinIcon::to_hbitmap`) sans jamais detruire le
    /// precedent : re-poser l'icone a chaque rotation fuyait un objet GDI par
    /// tick, jusqu'a epuisement du quota du processus (10 000 par defaut),
    /// apres quoi Windows ne peut plus dessiner le menu contextuel -- fond
    /// noir, entrees revelees seulement au survol.
    icones_running_posees: Option<bool>,
    shared: Arc<SharedState>,
}
