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

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use tray_icon::menu::{CheckMenuItem, IconMenuItem, Menu, MenuId, Submenu};
use tray_icon::TrayIcon;

use crate::i18n::Lang;

mod construction;
mod etat;
mod evenements;
mod icones;
mod menus;
mod specs_ecrans;
mod specs_historique;
mod specs_profils;

pub(crate) use specs_ecrans::{ban_specs, favoris_specs, EtatBanEcran, EtatFavoriEcran};
pub(crate) use specs_historique::{
    actions_historique_specs, historique_specs, ActionHistorique, EntreeHistorique,
    IdActionHistorique, MediaHistorique,
};
pub(crate) use specs_profils::{profil_specs, CibleProfil, SpecProfil};

use specs_ecrans::seek_specs;

/// Action issue du menu tray.
///
/// Ne derive plus `Copy` depuis l'ajout de `Historique` (le `PathBuf` qu'elle
/// porte l'interdit) : chaque site qui consommait une action par copie
/// implicite est passe a une reference ou un `clone()` explicite.
#[derive(Clone, PartialEq, Eq)]
pub enum TrayAction {
    StartStop,
    Next,
    Previous,
    /// Seek relatif sur un ecran precis (screen = index 0-based, secs = secondes).
    Seek {
        screen: usize,
        secs: i64,
    },
    Pause,
    ReviewCurrent,
    Blackout,
    Show,
    Quit,
    /// Bascule bannir/debannir du fond courant de l'ecran donne (indice
    /// 0-based). Voir `App::basculer_ban_ecran` pour la decision d'action.
    ToggleBan {
        screen: usize,
    },
    /// Action sur une entree de l'historique d'un ecran (0-based) : afficher,
    /// bascule favori, bascule ban, ou ouvrir l'emplacement (chantier actions
    /// rapides historique, lot 6b).
    ///
    /// Le chemin est porte par l'action plutot qu'un indice dans
    /// l'historique : un rafraichissement du menu entre l'ouverture et le
    /// clic ne peut ainsi jamais agir sur le mauvais media. `action` precise
    /// laquelle des quatre actions du sous-menu d'entree a ete cliquee (voir
    /// `ActionHistorique`).
    Historique {
        screen: usize,
        chemin: PathBuf,
        action: ActionHistorique,
    },
    /// Bascule vers la cible de profil donnee (sous-lot 3b, puis profil
    /// virtuel Favoris au lot 4c-c).
    ///
    /// La CIBLE (voir `CibleProfil`) est portee par l'action (pas un indice
    /// dans la liste des profils) : meme motif que `Historique`, qui porte
    /// un chemin plutot qu'un indice. Un rafraichissement du sous-menu
    /// Profils entre l'ouverture du menu et le clic (changement de langue,
    /// creation ou suppression d'un profil, bascule du mode favoris) ne peut
    /// ainsi jamais faire basculer vers la mauvaise cible.
    Profil {
        cible: CibleProfil,
    },
    /// Bascule ajouter/retirer des favoris du fond courant de l'ecran donne
    /// (indice 0-based). Voir `App::basculer_favori_ecran` pour la decision
    /// d'action. Meme motif que `ToggleBan`.
    Favori {
        ecran: usize,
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

/// Position d'insertion du premier item de seek dans le menu : entete,
/// separateur, startstop, next, previous, pause, separateur = 7 items avant
/// (voir l'ordre construit dans `Tray::new`). Les items ban s'inserent juste
/// APRES le dernier item de seek (position `SEEK_INSERT_POS + seek_items.len()`),
/// pas a une position fixe : leur nombre suit celui des items de seek (3 par
/// ecran actif), qui varie avec le nombre d'ecrans actifs. Un TROISIEME
/// groupe, les sous-menus historique, s'insere juste APRES le dernier item
/// ban (position `SEEK_INSERT_POS + seek_items.len() + ban_items.len()`),
/// meme regle : un sous-menu par ecran actif, pas de position fixe. Un
/// QUATRIEME groupe, les items favoris, s'insere juste APRES le dernier
/// sous-menu historique (position `SEEK_INSERT_POS + seek_items.len() +
/// ban_items.len() + hist_submenus.len()`), meme regle encore : un item par
/// ecran actif, pas de position fixe. Voir `rebuild_items_ecrans`.
const SEEK_INSERT_POS: usize = 7;

/// Sous-menu d'ENTREE d'un media d'historique, avec les quatre items d'action
/// qu'il porte (Afficher, Favori, Ban, Ouvrir l'emplacement, dans cet ordre,
/// voir `actions_historique_specs`).
///
/// Les items d'action sont CONSERVES ici, et pas seulement ajoutes a leur
/// sous-menu parent : c'est ce qui permet a `set_historique` de les RETEXTER en
/// place quand le nombre d'entrees d'un ecran ne change pas, au lieu de
/// detruire puis recreer tout le sous-menu a chaque rotation. Chaque
/// `IconMenuItem` "Afficher" recree alloue en effet un HBITMAP que muda ne
/// libere jamais (meme fuite GDI que documentee sur `icones_running_posees`) :
/// en regime etabli, une rotation ne doit plus creer aucun item.
///
/// Retexter est sur : `Submenu::set_text` comme `IconMenuItem::set_text`
/// passent par `SetMenuItemInfoW` avec `fMask = MIIM_STRING` seul (muda 0.15.3,
/// `platform_impl/windows/mod.rs`), sans jamais toucher `hbmpItem` : l'icone
/// deja posee survit.
struct EntreeMenuHistorique {
    submenu: Submenu,
    /// Les quatre items d'action, dans l'ordre de `actions_historique_specs`.
    actions: Vec<IconMenuItem>,
}

/// Icone tray et son menu.
pub struct Tray {
    icon: TrayIcon,
    /// Menu racine (clone partageant le meme objet natif que celui transmis a
    /// `TrayIconBuilder`), conserve pour inserer/retirer les items de seek.
    menu: Menu,
    /// Item Demarrer/Arreter conserve pour mettre a jour son libelle selon l'etat.
    startstop_item: IconMenuItem,
    /// Items retextables au changement de langue (voir `set_lang`). L'entete
    /// (le nom du produit) est un nom propre non traduit : elle n'a pas
    /// besoin d'etre conservee ici.
    next_item: IconMenuItem,
    previous_item: IconMenuItem,
    pause_item: IconMenuItem,
    review_item: IconMenuItem,
    blackout_item: IconMenuItem,
    show_item: IconMenuItem,
    quit_item: IconMenuItem,
    /// Identifiants des elements de menu (copies a la creation, avant transfert).
    /// L'en-tete (icone + nom) ouvre la fenetre, comme "Ouvrir la fenetre principale".
    entete_id: MenuId,
    startstop_id: MenuId,
    next_id: MenuId,
    previous_id: MenuId,
    /// Items de seek actuellement dans le menu, dans l'ordre d'insertion
    /// (positions SEEK_INSERT_POS, SEEK_INSERT_POS+1, ...).
    seek_items: Vec<IconMenuItem>,
    /// Icone des items de seek, reutilisee a chaque reconstruction.
    icone_seek: tray_icon::menu::Icon,
    /// Ecrans actuellement representes par `seek_items` (indices 0-based).
    ecrans_seek: Vec<usize>,
    /// Langue dans laquelle `seek_items` a ete construit. Comparee en plus de
    /// `ecrans_seek` par `set_ecrans_actifs` : `set_lang` force une
    /// reconstruction en mettant `ecrans_seek` a une valeur qui ne peut pas
    /// correspondre (voir `set_lang`), ce qui evite de dupliquer la logique
    /// de reconstruction entre les deux methodes.
    lang_seek: Lang,
    /// Identifiants des items de seek : (id, index ecran 0-based, secondes).
    /// Partage avec le handler de `install_handler` ; mis a jour par
    /// `set_ecrans_actifs`. Le verrou est tres court et les deux cotes
    /// tournent sur le fil principal : aucun blocage possible.
    seek_ids: Arc<Mutex<Vec<(MenuId, usize, i64)>>>,
    /// Items de menu "Bannir / Debannir" actuellement dans le menu, dans
    /// l'ordre d'insertion (positions SEEK_INSERT_POS + seek_items.len(), ...).
    ban_items: Vec<IconMenuItem>,
    /// Icones des items ban, reutilisees a chaque reconstruction : "bannir"
    /// (fond non banni) ou "debannir" (fond deja banni), selon l'etat.
    icone_bannir: tray_icon::menu::Icon,
    icone_debannir: tray_icon::menu::Icon,
    /// Identifiants des items ban : (id, index ecran 0-based). Meme motif que
    /// `seek_ids`, partage avec le handler de `install_handler`.
    ban_ids: Arc<Mutex<Vec<(MenuId, usize)>>>,
    /// Derniers etats de bannissement connus (un par ecran actif), memorises
    /// pour que `rebuild_items_ecrans` puisse recomposer les libelles/icones
    /// d'un ecran deja connu lors d'une reconstruction declenchee par un
    /// changement d'ecrans actifs ou de langue, sans que l'appelant ait a les
    /// redonner. Mis a jour par `set_ban_etats` et par `rebuild_items_ecrans`.
    etats_ban: Vec<EtatBanEcran>,
    /// Sous-menus "Fond precedent" etendus actuellement dans le menu, dans
    /// l'ordre d'insertion (positions SEEK_INSERT_POS + seek_items.len() +
    /// ban_items.len(), ...). Un sous-menu par ecran actif.
    hist_submenus: Vec<Submenu>,
    /// Sous-menus d'ENTREE de chaque sous-menu de `hist_submenus` (meme
    /// index), dans l'ordre du plus recent au plus ancien : un par media de
    /// l'historique, portant les quatre items d'action (Afficher, Favori,
    /// Ban, Ouvrir l'emplacement). Conserves pour pouvoir les retirer un a un
    /// du `Submenu` d'ecran avant d'y ajouter les nouveaux (voir
    /// `set_historique`), ET pour retexter leurs items d'action en place quand
    /// le nombre d'entrees ne change pas -- voir `EntreeMenuHistorique`, qui
    /// documente pourquoi recreer ces items a chaque rotation fuyait un objet
    /// GDI par item.
    hist_children: Vec<Vec<EntreeMenuHistorique>>,
    /// Icone des sous-menus d'entree historique. Muda ne pose pas d'icone sur
    /// un `Submenu` (seul `IconMenuItem` en a une) : cette icone est donc
    /// reportee sur l'item d'action "Afficher" de chaque entree, le plus
    /// proche en usage de l'ancien item plat qui la portait.
    icone_historique: tray_icon::menu::Icon,
    /// Identifiants des items d'action de sous-menu historique : (id, index
    /// ecran 0-based, chemin du media, action portee). Quatre entrees par
    /// media (voir `actions_historique_specs`). Meme motif que
    /// `seek_ids`/`ban_ids`, partage avec le handler de `install_handler`. Le
    /// chemin est porte ici (et non recalcule a partir d'un indice) pour que
    /// le clic reste coherent meme si l'historique a tourne entre
    /// l'ouverture du menu et le clic.
    hist_ids: Arc<Mutex<Vec<IdActionHistorique>>>,
    /// Derniers etats d'historique connus (un par ecran actif), memorises
    /// pour que `rebuild_items_ecrans` puisse recomposer les sous-menus d'un
    /// ecran deja connu lors d'une reconstruction declenchee par un
    /// changement d'ecrans actifs ou de langue, sans que l'appelant ait a les
    /// redonner. Mis a jour par `set_historique` et par `rebuild_items_ecrans`.
    entrees_hist: Vec<EntreeHistorique>,
    /// Items de menu "Ajouter aux favoris / Retirer des favoris" actuellement
    /// dans le menu, dans l'ordre d'insertion (positions SEEK_INSERT_POS +
    /// seek_items.len() + ban_items.len() + hist_submenus.len(), ...). Un
    /// item par ecran actif, meme motif exact que `ban_items`.
    favoris_items: Vec<IconMenuItem>,
    /// Icones des items favoris, reutilisees a chaque reconstruction :
    /// "favori" (pas encore favori) ou "retirer-favori" (deja favori), selon
    /// l'etat. Meme motif que `icone_bannir`/`icone_debannir`.
    icone_favori: tray_icon::menu::Icon,
    icone_retirer_favori: tray_icon::menu::Icon,
    /// Identifiants des items favoris : (id, index ecran 0-based). Meme motif
    /// que `ban_ids`, partage avec le handler de `install_handler`.
    favoris_ids: Arc<Mutex<Vec<(MenuId, usize)>>>,
    /// Derniers etats de favori connus (un par ecran actif), memorises pour
    /// que `rebuild_items_ecrans` puisse recomposer les libelles/icones d'un
    /// ecran deja connu lors d'une reconstruction declenchee par un
    /// changement d'ecrans actifs ou de langue, sans que l'appelant ait a les
    /// redonner. Mis a jour par `set_favoris_etats` et par
    /// `rebuild_items_ecrans`. Meme motif que `etats_ban`.
    etats_favoris: Vec<EtatFavoriEcran>,
    /// Sous-menu "Profils" (sous-lot 3b) : UNIQUE, ne depend pas des ecrans
    /// (contrairement aux sous-menus historique). Cree vide et desactive
    /// dans `Tray::new`, rempli par `set_profils`.
    profils_submenu: Submenu,
    /// Items enfants du sous-menu Profils (un par profil, coche pour le
    /// profil actif). Conserves pour pouvoir les retirer un a un du
    /// `Submenu` avant d'y ajouter les nouveaux enfants (voir
    /// `set_profils`), meme motif que `hist_children`.
    profil_children: Vec<CheckMenuItem>,
    /// Identifiants des enfants du sous-menu Profils : (id, cible). Meme
    /// motif que `hist_ids`, partage avec le handler de `install_handler`.
    /// La cible typee (`CibleProfil`, nom brut pour un profil reel, pas le
    /// libelle traduit) est portee ici pour que le clic reste coherent meme
    /// si les profils ou le mode favoris ont change entre l'ouverture du
    /// menu et le clic.
    profil_ids: Arc<Mutex<Vec<(MenuId, CibleProfil)>>>,
    pause_id: MenuId,
    review_id: MenuId,
    blackout_id: MenuId,
    show_id: MenuId,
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
    /// `deja_banni` REELLEMENT porte par l'icone de chaque item de
    /// `ban_items`, dans le meme ordre. Invariant : meme longueur que
    /// `ban_items`. Ecrit uniquement la ou une icone est effectivement posee
    /// (`Tray::new`, `rebuild_items_ecrans`, `set_ban_etats`). Meme motif de
    /// fuite GDI que `icones_running_posees` : le libelle d'un item ban porte
    /// le nom du fond courant, qui change a chaque rotation, alors que son
    /// icone ne depend que de `deja_banni`.
    ban_icones_posees: Vec<bool>,
    /// Idem pour `favoris_items` : `deja_favori` reellement porte par l'icone
    /// de chaque item. Meme invariant, memes points d'ecriture.
    favoris_icones_posees: Vec<bool>,
    shared: Arc<SharedState>,
}
