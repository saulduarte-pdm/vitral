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
use tray_icon::menu::{
    CheckMenuItem, IconMenuItem, Menu, MenuEvent, MenuId, PredefinedMenuItem, Submenu,
};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::i18n::{tr, Lang, TrKey};
use crate::profil::Profil;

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
    /// `set_historique`). Leurs items d'action ne sont pas conserves a part :
    /// ils disparaissent avec leur sous-menu d'entree parent.
    hist_children: Vec<Vec<Submenu>>,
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
    shared: Arc<SharedState>,
}

impl Tray {
    /// Cree l'icone tray et son menu. Renvoie None si la creation echoue.
    ///
    /// `n_ecrans` : nombre de moniteurs connus au demarrage. Pour chaque ecran i,
    /// deux items de seek sont inseres apres "Fond precedent" :
    /// "Ecran {i+1} +1 min" et "Ecran {i+1} +10 min". `lang` : langue effective
    /// au demarrage (voir `App::lang`) ; les libelles sont retextables ensuite
    /// via `set_lang`.
    pub fn new(n_ecrans: usize, lang: Lang) -> Option<Self> {
        // Active le mode sombre pour les menus popup (uxtheme.dll ordinal 135).
        // Doit etre appele avant la creation du Menu.
        activer_menus_sombres();

        // Choix du jeu d'icones selon le theme des applications Windows.
        // Theme sombre -> icones claires (#E8E8E8) ; theme clair -> icones foncees (#404040).
        let sombre = theme_apps_sombre();

        let menu = Menu::new();
        // En-tete de la maquette stitch : icone applicative + nom. Cliquable
        // (ouvre la fenetre) car un item desactive serait grise par Windows,
        // icone comprise. Nom propre : jamais traduit, jamais retexte.
        let entete = IconMenuItem::new(
            crate::APP_NAME,
            true,
            Some(charger_icone_menu("app", sombre)),
            None,
        );
        let startstop = IconMenuItem::new(
            tr(lang, TrKey::TrayStartStop),
            true,
            Some(charger_icone_menu("demarrer", sombre)),
            None,
        );
        let next = IconMenuItem::new(
            tr(lang, TrKey::BtnFondSuivant),
            true,
            Some(charger_icone_menu("suivant", sombre)),
            None,
        );
        let previous = IconMenuItem::new(
            tr(lang, TrKey::BtnFondPrecedent),
            true,
            Some(charger_icone_menu("precedent", sombre)),
            None,
        );

        // Construction dynamique des items de seek pour les ecrans actifs au
        // demarrage (tous, faute d'information sur l'exclusion utilisateur a
        // ce stade ; corrige des la premiere frame par set_ecrans_actifs).
        let icone_seek = charger_icone_menu("seek", sombre);
        let ecrans_seek: Vec<usize> = (0..n_ecrans).collect();
        let mut seek_items: Vec<IconMenuItem> = Vec::new();
        let mut seek_ids: Vec<(MenuId, usize, i64)> = Vec::new();
        for (ecran, secs, label) in seek_specs(lang, &ecrans_seek) {
            let item = IconMenuItem::new(label, true, Some(icone_seek.clone()), None);
            seek_ids.push((item.id().clone(), ecran, secs));
            seek_items.push(item);
        }

        // Construction dynamique des items ban pour les memes ecrans actifs.
        // Aucune information sur le fond courant n'est connue a ce stade
        // (corrige a la premiere frame par `set_ban_etats`) : nom vide,
        // non banni.
        let icone_bannir = charger_icone_menu("bannir", sombre);
        let icone_debannir = charger_icone_menu("debannir", sombre);
        let etats_ban_init: Vec<EtatBanEcran> = ecrans_seek
            .iter()
            .map(|&ecran| EtatBanEcran {
                ecran,
                nom: String::new(),
                deja_banni: false,
            })
            .collect();
        let mut ban_items: Vec<IconMenuItem> = Vec::new();
        let mut ban_ids: Vec<(MenuId, usize)> = Vec::new();
        for (ecran, label) in ban_specs(lang, &etats_ban_init) {
            let item = IconMenuItem::new(label, true, Some(icone_bannir.clone()), None);
            ban_ids.push((item.id().clone(), ecran));
            ban_items.push(item);
        }

        // Construction dynamique des sous-menus historique pour les memes
        // ecrans actifs. Aucun historique connu a ce stade (aucune rotation
        // n'a encore eu lieu) : chaque sous-menu est cree vide et desactive,
        // corrige a la premiere frame par `set_historique`.
        let icone_historique = charger_icone_menu("precedent", sombre);
        let entrees_hist_init: Vec<EntreeHistorique> = ecrans_seek
            .iter()
            .map(|&ecran| EntreeHistorique {
                ecran,
                medias: Vec::new(),
            })
            .collect();
        let mut hist_submenus: Vec<Submenu> = Vec::new();
        let mut hist_children: Vec<Vec<Submenu>> = Vec::new();
        let hist_ids: Vec<IdActionHistorique> = Vec::new();
        for (_ecran, label, enfants) in historique_specs(lang, &entrees_hist_init) {
            let submenu = Submenu::new(label, !enfants.is_empty());
            hist_submenus.push(submenu);
            hist_children.push(Vec::new());
        }

        // Construction dynamique des items favoris pour les memes ecrans
        // actifs. Aucun etat de favori connu a ce stade (corrige a la
        // premiere frame par `set_favoris_etats`) : nom vide, pas favori.
        // Meme motif exact que la construction des items ban ci-dessus.
        let icone_favori = charger_icone_menu("favori", sombre);
        let icone_retirer_favori = charger_icone_menu("retirer-favori", sombre);
        let etats_favoris_init: Vec<EtatFavoriEcran> = ecrans_seek
            .iter()
            .map(|&ecran| EtatFavoriEcran {
                ecran,
                nom: String::new(),
                deja_favori: false,
            })
            .collect();
        let mut favoris_items: Vec<IconMenuItem> = Vec::new();
        let mut favoris_ids: Vec<(MenuId, usize)> = Vec::new();
        for (ecran, label) in favoris_specs(lang, &etats_favoris_init) {
            let item = IconMenuItem::new(label, true, Some(icone_favori.clone()), None);
            favoris_ids.push((item.id().clone(), ecran));
            favoris_items.push(item);
        }

        // Sous-menu "Profils" (sous-lot 3b) : cree vide et desactive, aucun
        // profil connu a ce stade. Corrige a la premiere frame par
        // `set_profils`. Contrairement aux sous-menus historique, ce
        // sous-menu est UNIQUE (pas un par ecran).
        let profils_submenu = Submenu::new(tr(lang, TrKey::TrayProfilsSousMenu), false);
        let profil_children: Vec<CheckMenuItem> = Vec::new();
        let profil_ids: Vec<(MenuId, CibleProfil)> = Vec::new();

        let pause = IconMenuItem::new(
            tr(lang, TrKey::TrayPause),
            true,
            Some(charger_icone_menu("pause", sombre)),
            None,
        );
        let review = IconMenuItem::new(
            tr(lang, TrKey::BtnRevoirEnCours),
            true,
            Some(charger_icone_menu("revoir", sombre)),
            None,
        );
        let blackout = IconMenuItem::new(
            tr(lang, TrKey::TrayEcranNoirQuitter),
            true,
            Some(charger_icone_menu("ecran-noir", sombre)),
            None,
        );
        let show = IconMenuItem::new(
            tr(lang, TrKey::TrayOuvrirFenetre),
            true,
            Some(charger_icone_menu("fenetre", sombre)),
            None,
        );
        let quit = IconMenuItem::new(
            tr(lang, TrKey::BtnQuitter),
            true,
            Some(charger_icone_menu("quitter", sombre)),
            None,
        );

        // Copies des identifiants avant que les items soient consommes par append_items.
        let entete_id = entete.id().clone();
        let startstop_id = startstop.id().clone();
        let next_id = next.id().clone();
        let previous_id = previous.id().clone();
        let pause_id = pause.id().clone();
        let review_id = review.id().clone();
        let blackout_id = blackout.id().clone();
        let show_id = show.id().clone();
        let quit_id = quit.id().clone();

        // Ordre de la maquette stitch : en-tete, actions de lecture, seeks par
        // ecran, Ouvrir la fenetre principale + Revoir, puis sortie.
        menu.append_items(&[
            &entete,
            &PredefinedMenuItem::separator(),
            &startstop,
            &next,
            &previous,
            &pause,
            &PredefinedMenuItem::separator(),
        ])
        .ok()?;
        // Items de seek par ecran (vide si n_ecrans == 0).
        for item in &seek_items {
            menu.append_items(&[item as &dyn tray_icon::menu::IsMenuItem])
                .ok()?;
        }
        // Items ban par ecran, juste apres les seeks (meme ordre d'ecrans).
        for item in &ban_items {
            menu.append_items(&[item as &dyn tray_icon::menu::IsMenuItem])
                .ok()?;
        }
        // Sous-menus historique par ecran, juste apres les items ban (meme
        // ordre d'ecrans).
        for submenu in &hist_submenus {
            menu.append_items(&[submenu as &dyn tray_icon::menu::IsMenuItem])
                .ok()?;
        }
        // Items favoris par ecran, juste apres les sous-menus historique
        // (meme ordre d'ecrans).
        for item in &favoris_items {
            menu.append_items(&[item as &dyn tray_icon::menu::IsMenuItem])
                .ok()?;
        }
        menu.append_items(&[
            &PredefinedMenuItem::separator(),
            &profils_submenu,
            &show,
            &review,
            &PredefinedMenuItem::separator(),
            &blackout,
            &quit,
        ])
        .ok()?;

        // Clone conserve avant transfert : partage le meme objet natif (Rc
        // interne a muda), permet d'inserer/retirer des items apres coup.
        let menu_conserve = menu.clone();

        let tooltip_initial = format!(
            "{} - {}",
            crate::APP_NAME,
            tr(lang, TrKey::TrayTooltipRotationPause)
        );
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(tooltip_initial)
            .with_icon(make_icon(true))
            .build()
            .ok()?;

        Some(Self {
            icon: tray,
            menu: menu_conserve,
            startstop_item: startstop,
            next_item: next,
            previous_item: previous,
            pause_item: pause,
            review_item: review,
            blackout_item: blackout,
            show_item: show,
            quit_item: quit,
            entete_id,
            startstop_id,
            next_id,
            previous_id,
            seek_items,
            icone_seek,
            ecrans_seek,
            lang_seek: lang,
            seek_ids: Arc::new(Mutex::new(seek_ids)),
            ban_items,
            icone_bannir,
            icone_debannir,
            ban_ids: Arc::new(Mutex::new(ban_ids)),
            etats_ban: etats_ban_init,
            hist_submenus,
            hist_children,
            icone_historique,
            hist_ids: Arc::new(Mutex::new(hist_ids)),
            entrees_hist: entrees_hist_init,
            favoris_items,
            icone_favori,
            icone_retirer_favori,
            favoris_ids: Arc::new(Mutex::new(favoris_ids)),
            etats_favoris: etats_favoris_init,
            profils_submenu,
            profil_children,
            profil_ids: Arc::new(Mutex::new(profil_ids)),
            pause_id,
            review_id,
            blackout_id,
            show_id,
            quit_id,
            last_running: false,
            last_pause: false,
            shared: Arc::new(SharedState {
                inner: Mutex::new(Inner {
                    pending: Vec::new(),
                    wake: false,
                }),
                cv: Condvar::new(),
            }),
        })
    }

    /// Installe le handler de menu et lance le thread waker (a appeler une seule
    /// fois via le flag `hotkey_handler_set` existant dans App).
    pub fn install_handler(&self, ctx: egui::Context) {
        // Thread waker : dort sur la Condvar, reveille la boucle eframe en
        // cross-thread quand une action arrive. Voir le commentaire de module.
        let shared_wake = Arc::clone(&self.shared);
        std::thread::spawn(move || loop {
            let mut guard = shared_wake.inner.lock().unwrap();
            while !guard.wake {
                guard = shared_wake.cv.wait(guard).unwrap();
            }
            guard.wake = false;
            drop(guard);
            ctx.request_repaint();
        });

        let shared = Arc::clone(&self.shared);
        let entete_id = self.entete_id.clone();
        let startstop_id = self.startstop_id.clone();
        let next_id = self.next_id.clone();
        let previous_id = self.previous_id.clone();
        let seek_ids = self.seek_ids.clone();
        let ban_ids = self.ban_ids.clone();
        let hist_ids = self.hist_ids.clone();
        let favoris_ids = self.favoris_ids.clone();
        let profil_ids = self.profil_ids.clone();
        let pause_id = self.pause_id.clone();
        let review_id = self.review_id.clone();
        let blackout_id = self.blackout_id.clone();
        let show_id = self.show_id.clone();
        let quit_id = self.quit_id.clone();

        MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
            let action = if ev.id == startstop_id {
                Some(TrayAction::StartStop)
            } else if ev.id == next_id {
                Some(TrayAction::Next)
            } else if ev.id == previous_id {
                Some(TrayAction::Previous)
            } else if let Some((screen, secs)) = {
                // Verrou tres court : recherche lineaire dans une poignee d'items,
                // relache avant tout traitement. Voir set_ecrans_actifs qui ecrit
                // ce meme mutex, egalement sur le fil principal.
                let guard = seek_ids.lock().unwrap();
                guard
                    .iter()
                    .find(|(id, _, _)| *id == ev.id)
                    .map(|&(_, screen, secs)| (screen, secs))
            } {
                Some(TrayAction::Seek { screen, secs })
            } else if let Some(screen) = {
                // Meme motif exact que seek_ids ci-dessus : verrou tres court,
                // recherche lineaire, relache avant tout traitement.
                let guard = ban_ids.lock().unwrap();
                guard
                    .iter()
                    .find(|(id, _)| *id == ev.id)
                    .map(|&(_, screen)| screen)
            } {
                Some(TrayAction::ToggleBan { screen })
            } else if let Some((screen, chemin, action)) = {
                // Meme motif exact que seek_ids/ban_ids ci-dessus : verrou
                // tres court, recherche lineaire, relache avant tout
                // traitement. Le chemin et l'action sont clones (pas Copy)
                // avant de relacher le verrou.
                let guard = hist_ids.lock().unwrap();
                guard
                    .iter()
                    .find(|(id, _, _, _)| *id == ev.id)
                    .map(|(_, screen, chemin, action)| (*screen, chemin.clone(), action.clone()))
            } {
                Some(TrayAction::Historique {
                    screen,
                    chemin,
                    action,
                })
            } else if let Some(screen) = {
                // Meme motif exact que ban_ids ci-dessus : verrou tres court,
                // recherche lineaire, relache avant tout traitement.
                let guard = favoris_ids.lock().unwrap();
                guard
                    .iter()
                    .find(|(id, _)| *id == ev.id)
                    .map(|&(_, screen)| screen)
            } {
                Some(TrayAction::Favori { ecran: screen })
            } else if let Some(cible) = {
                // Meme motif exact que seek_ids/ban_ids/hist_ids ci-dessus :
                // verrou tres court, recherche lineaire, relache avant tout
                // traitement.
                let guard = profil_ids.lock().unwrap();
                guard
                    .iter()
                    .find(|(id, _)| *id == ev.id)
                    .map(|(_, cible)| cible.clone())
            } {
                Some(TrayAction::Profil { cible })
            } else if ev.id == pause_id {
                Some(TrayAction::Pause)
            } else if ev.id == review_id {
                Some(TrayAction::ReviewCurrent)
            } else if ev.id == blackout_id {
                Some(TrayAction::Blackout)
            } else if ev.id == show_id || ev.id == entete_id {
                Some(TrayAction::Show)
            } else if ev.id == quit_id {
                Some(TrayAction::Quit)
            } else {
                None
            };
            if let Some(a) = action {
                let mut guard = shared.inner.lock().unwrap();
                guard.pending.push(a);
                guard.wake = true;
                drop(guard);
                shared.cv.notify_one();
            }
        }));
    }

    /// Draine les actions en attente et les renvoie.
    pub fn poll(&self) -> Vec<TrayAction> {
        let mut guard = self.shared.inner.lock().unwrap();
        std::mem::take(&mut guard.pending)
    }

    /// Met a jour l'icone et le tooltip selon l'etat de rotation.
    ///
    /// `running` : true = rotation active, false = en pause.
    /// `prochain` : heure locale du prochain changement (heures, minutes),
    ///   utilisee uniquement quand `running` est true. Si None et running,
    ///   tooltip generique "rotation active". `lang` : langue effective courante.
    pub fn set_state(&mut self, running: bool, prochain: Option<(u32, u32)>, lang: Lang) {
        let _ = self.icon.set_icon(Some(make_icon(!running)));
        // Libelle dynamique comme la maquette : "Arrêter" quand la rotation
        // tourne, "Démarrer" quand elle est arretee.
        self.startstop_item.set_text(tr(
            lang,
            if running {
                TrKey::BtnArreter
            } else {
                TrKey::BtnDemarrer
            },
        ));
        // ... et l'icone avec : carre "arreter" quand la rotation tourne,
        // triangle "demarrer" quand elle est arretee.
        self.startstop_item.set_icon(Some(charger_icone_menu(
            if running { "arreter" } else { "demarrer" },
            false,
        )));
        let _ = self
            .icon
            .set_tooltip(Some(Self::tooltip_texte(running, prochain, lang)));
        // Memorise pour que set_lang puisse retexter startstop_item sans
        // dependre d'un rappel de set_state par l'appelant.
        self.last_running = running;
    }

    /// Retexte l'item de pause du menu tray selon l'etat de pause courant :
    /// "Pause" quand la rotation tourne normalement, "Reprendre" quand elle
    /// est suspendue.
    pub fn set_pause(&mut self, en_pause: bool, lang: Lang) {
        self.pause_item.set_text(tr(
            lang,
            if en_pause {
                TrKey::TrayReprendre
            } else {
                TrKey::TrayPause
            },
        ));
        // Memorise pour que set_lang puisse retexter pause_item sans dependre
        // d'un rappel de set_pause par l'appelant.
        self.last_pause = en_pause;
    }

    /// Construit le texte du tooltip a partir de l'etat de rotation. Le nom du
    /// produit est un nom propre : jamais traduit, y compris dans le tooltip.
    fn tooltip_texte(running: bool, prochain: Option<(u32, u32)>, lang: Lang) -> String {
        let nom = crate::APP_NAME;
        if running {
            match prochain {
                Some((h, m)) => format!(
                    "{nom} - {}{:02}:{:02}",
                    tr(lang, TrKey::TrayTooltipProchainFondPrefixe),
                    h,
                    m
                ),
                None => format!("{nom} - {}", tr(lang, TrKey::TrayTooltipRotationActive)),
            }
        } else {
            format!("{nom} - {}", tr(lang, TrKey::TrayTooltipRotationPause))
        }
    }

    /// Reconstruit les items de seek ET ban du menu pour qu'ils ne listent que
    /// les ecrans actifs donnes (connectes et non exclus par l'utilisateur).
    ///
    /// Sans effet si `actifs` est identique a la liste deja representee (dans
    /// la langue deja construite). Sinon : delegue a `rebuild_items_ecrans`.
    pub fn set_ecrans_actifs(&mut self, actifs: &[usize]) {
        if actifs == self.ecrans_seek.as_slice() {
            return;
        }
        // Reconstruit dans la langue deja utilisee pour les items courants :
        // set_ecrans_actifs ne change pas la langue, seule la liste d'ecrans.
        self.rebuild_items_ecrans(self.lang_seek, actifs);
    }

    /// Met a jour les libelles ET les icones des items ban DEJA PRESENTS dans
    /// le menu, sans reconstruire celui-ci (contrairement a
    /// `rebuild_items_ecrans`).
    ///
    /// Le fond courant d'un ecran change a chaque rotation (toutes les
    /// quelques minutes) : reconstruire tout le menu a chaque fois serait
    /// couteux pour rien, alors que retexter/reicone les items existants est
    /// bon marche. Memorise `etats` dans `self.etats_ban` dans tous les cas
    /// (y compris quand le nombre ne correspond pas), pour que la
    /// reconstruction suivante (via `set_ecrans_actifs`) reparte de la bonne
    /// donnee. Si les ecrans de `etats` ne sont pas EXACTEMENT ceux que
    /// representent les items en place (`ecrans_seek`), ne touche a rien
    /// d'autre : la reconstruction viendra a la frame suivante. Comparer les
    /// indices d'ecran et pas seulement leur nombre est indispensable : deux
    /// listes de meme longueur mais d'ecrans differents (par ex. [0, 2] qui
    /// devient [1, 2]) poseraient un libelle "Ecran 2" sur un item dont
    /// l'identifiant est encore associe a l'ecran 1 dans `ban_ids`, donc un
    /// clic bannirait le fond d'un autre ecran que celui affiche.
    pub fn set_ban_etats(&mut self, lang: Lang, etats: &[EtatBanEcran]) {
        self.etats_ban = etats.to_vec();
        let memes_ecrans = etats.len() == self.ban_items.len()
            && etats.len() == self.ecrans_seek.len()
            && etats
                .iter()
                .zip(&self.ecrans_seek)
                .all(|(e, &ecran)| e.ecran == ecran);
        if !memes_ecrans {
            return;
        }
        let labels = ban_specs(lang, etats);
        for i in 0..self.ban_items.len() {
            self.ban_items[i].set_text(labels[i].1.clone());
            let icone = if etats[i].deja_banni {
                self.icone_debannir.clone()
            } else {
                self.icone_bannir.clone()
            };
            self.ban_items[i].set_icon(Some(icone));
        }
    }

    /// Met a jour les libelles ET les icones des items favoris DEJA PRESENTS
    /// dans le menu, sans reconstruire celui-ci (contrairement a
    /// `rebuild_items_ecrans`). STRICTEMENT calque sur `set_ban_etats` : voir
    /// son commentaire pour le detail du raisonnement (cout d'une
    /// reconstruction complete a chaque rotation, piege de la comparaison par
    /// longueur seule plutot que par indices d'ecran).
    pub fn set_favoris_etats(&mut self, lang: Lang, etats: &[EtatFavoriEcran]) {
        self.etats_favoris = etats.to_vec();
        let memes_ecrans = etats.len() == self.favoris_items.len()
            && etats.len() == self.ecrans_seek.len()
            && etats
                .iter()
                .zip(&self.ecrans_seek)
                .all(|(e, &ecran)| e.ecran == ecran);
        if !memes_ecrans {
            return;
        }
        let labels = favoris_specs(lang, etats);
        for i in 0..self.favoris_items.len() {
            self.favoris_items[i].set_text(labels[i].1.clone());
            let icone = if etats[i].deja_favori {
                self.icone_retirer_favori.clone()
            } else {
                self.icone_favori.clone()
            };
            self.favoris_items[i].set_icon(Some(icone));
        }
    }

    /// Retexte tous les items conserves dans la nouvelle langue et reconstruit
    /// les items de seek (meme liste d'ecrans, nouveaux libelles). A appeler
    /// par `App::update` quand la langue effective change ; l'appelant doit
    /// rappeler `set_state` juste apres pour que le tooltip refletee le
    /// `prochain` fond exact (non connu ici), solution la plus simple retenue
    /// plutot que de faire porter cette donnee par `set_lang`.
    pub fn set_lang(&mut self, lang: Lang) {
        self.startstop_item.set_text(tr(
            lang,
            if self.last_running {
                TrKey::BtnArreter
            } else {
                TrKey::BtnDemarrer
            },
        ));
        self.next_item.set_text(tr(lang, TrKey::BtnFondSuivant));
        self.previous_item
            .set_text(tr(lang, TrKey::BtnFondPrecedent));
        self.pause_item.set_text(tr(
            lang,
            if self.last_pause {
                TrKey::TrayReprendre
            } else {
                TrKey::TrayPause
            },
        ));
        self.review_item.set_text(tr(lang, TrKey::BtnRevoirEnCours));
        self.blackout_item
            .set_text(tr(lang, TrKey::TrayEcranNoirQuitter));
        self.show_item.set_text(tr(lang, TrKey::TrayOuvrirFenetre));
        self.quit_item.set_text(tr(lang, TrKey::BtnQuitter));
        self.profils_submenu
            .set_text(tr(lang, TrKey::TrayProfilsSousMenu));

        // Reconstruction forcee des items de seek et ban pour la nouvelle
        // langue : meme liste d'ecrans, mais rebuild_items_ecrans ecrit
        // lang_seek = lang, ce qui rend le prochain set_ecrans_actifs coherent.
        let actifs = self.ecrans_seek.clone();
        self.rebuild_items_ecrans(lang, &actifs);

        let _ = self
            .icon
            .set_tooltip(Some(Self::tooltip_texte(self.last_running, None, lang)));
    }

    /// Corps commun de reconstruction des QUATRE groupes d'items par ecran
    /// (seek, ban, historique, favoris), partage par `set_ecrans_actifs`
    /// (memes ecrans, langue inchangee) et `set_lang` (memes ecrans, nouvelle
    /// langue).
    ///
    /// Retire du menu TOUS les items seek, PUIS tous les items ban, PUIS tous
    /// les sous-menus historique, PUIS tous les items favoris ; reconstruit
    /// chaque groupe depuis sa fonction `*_specs` (en composant les etats :
    /// pour chaque ecran de `actifs`, l'etat memorise dans le champ dedie
    /// s'il existe, sinon un etat par defaut), puis reinsere dans l'ordre :
    /// items seek a `SEEK_INSERT_POS + i`, items ban a `SEEK_INSERT_POS +
    /// seek_items.len() + j`, sous-menus historique a `... + ban_items.len()
    /// + k`, items favoris a `... + hist_submenus.len() + m`. Le nombre
    /// d'items de chaque groupe suit celui des items de seek (un par ecran
    /// actif, sauf seek qui en a trois) : pas de constante fixe, voir le
    /// commentaire de `SEEK_INSERT_POS`.
    fn rebuild_items_ecrans(&mut self, lang: Lang, actifs: &[usize]) {
        for item in &self.seek_items {
            let _ = self.menu.remove(item as &dyn tray_icon::menu::IsMenuItem);
        }
        for item in &self.ban_items {
            let _ = self.menu.remove(item as &dyn tray_icon::menu::IsMenuItem);
        }
        for submenu in &self.hist_submenus {
            let _ = self
                .menu
                .remove(submenu as &dyn tray_icon::menu::IsMenuItem);
        }
        for item in &self.favoris_items {
            let _ = self.menu.remove(item as &dyn tray_icon::menu::IsMenuItem);
        }

        let mut nouveaux_seek_items: Vec<IconMenuItem> = Vec::new();
        let mut nouveaux_seek_ids: Vec<(MenuId, usize, i64)> = Vec::new();
        for (ecran, secs, label) in seek_specs(lang, actifs) {
            let item = IconMenuItem::new(label, true, Some(self.icone_seek.clone()), None);
            nouveaux_seek_ids.push((item.id().clone(), ecran, secs));
            nouveaux_seek_items.push(item);
        }

        let nouveaux_etats_ban: Vec<EtatBanEcran> = actifs
            .iter()
            .map(|&ecran| {
                self.etats_ban
                    .iter()
                    .find(|e| e.ecran == ecran)
                    .cloned()
                    .unwrap_or(EtatBanEcran {
                        ecran,
                        nom: String::new(),
                        deja_banni: false,
                    })
            })
            .collect();
        let mut nouveaux_ban_items: Vec<IconMenuItem> = Vec::new();
        let mut nouveaux_ban_ids: Vec<(MenuId, usize)> = Vec::new();
        for (etat, (ecran, label)) in nouveaux_etats_ban
            .iter()
            .zip(ban_specs(lang, &nouveaux_etats_ban))
        {
            let icone = if etat.deja_banni {
                self.icone_debannir.clone()
            } else {
                self.icone_bannir.clone()
            };
            let item = IconMenuItem::new(label, true, Some(icone), None);
            nouveaux_ban_ids.push((item.id().clone(), ecran));
            nouveaux_ban_items.push(item);
        }

        // Troisieme groupe : sous-menus historique. Meme composition que les
        // etats ban ci-dessus : pour chaque ecran de `actifs`, l'entree
        // memorisee dans `self.entrees_hist` s'il en existe une, sinon un
        // historique vide.
        let nouvelles_entrees_hist: Vec<EntreeHistorique> = actifs
            .iter()
            .map(|&ecran| {
                self.entrees_hist
                    .iter()
                    .find(|e| e.ecran == ecran)
                    .cloned()
                    .unwrap_or(EntreeHistorique {
                        ecran,
                        medias: Vec::new(),
                    })
            })
            .collect();
        let mut nouveaux_hist_submenus: Vec<Submenu> = Vec::new();
        let mut nouveaux_hist_children: Vec<Vec<Submenu>> = Vec::new();
        let mut nouveaux_hist_ids: Vec<IdActionHistorique> = Vec::new();
        for (ecran, label, enfants) in historique_specs(lang, &nouvelles_entrees_hist) {
            let submenu = Submenu::new(label, !enfants.is_empty());
            let mut children_submenus: Vec<Submenu> = Vec::new();
            for (chemin, nom, deja_favori, deja_banni) in enfants {
                let (entree_submenu, mut ids) = self.construire_entree_historique(
                    lang,
                    ecran,
                    chemin,
                    nom,
                    deja_favori,
                    deja_banni,
                );
                let _ = submenu.append(&entree_submenu as &dyn tray_icon::menu::IsMenuItem);
                nouveaux_hist_ids.append(&mut ids);
                children_submenus.push(entree_submenu);
            }
            nouveaux_hist_submenus.push(submenu);
            nouveaux_hist_children.push(children_submenus);
        }

        // Quatrieme groupe : items favoris. Meme composition que les etats
        // ban ci-dessus : pour chaque ecran de `actifs`, l'etat memorise dans
        // `self.etats_favoris` s'il existe, sinon un etat a nom vide et
        // `deja_favori` faux.
        let nouveaux_etats_favoris: Vec<EtatFavoriEcran> = actifs
            .iter()
            .map(|&ecran| {
                self.etats_favoris
                    .iter()
                    .find(|e| e.ecran == ecran)
                    .cloned()
                    .unwrap_or(EtatFavoriEcran {
                        ecran,
                        nom: String::new(),
                        deja_favori: false,
                    })
            })
            .collect();
        let mut nouveaux_favoris_items: Vec<IconMenuItem> = Vec::new();
        let mut nouveaux_favoris_ids: Vec<(MenuId, usize)> = Vec::new();
        for (etat, (ecran, label)) in nouveaux_etats_favoris
            .iter()
            .zip(favoris_specs(lang, &nouveaux_etats_favoris))
        {
            let icone = if etat.deja_favori {
                self.icone_retirer_favori.clone()
            } else {
                self.icone_favori.clone()
            };
            let item = IconMenuItem::new(label, true, Some(icone), None);
            nouveaux_favoris_ids.push((item.id().clone(), ecran));
            nouveaux_favoris_items.push(item);
        }

        for (offset, item) in nouveaux_seek_items.iter().enumerate() {
            let _ = self.menu.insert(
                item as &dyn tray_icon::menu::IsMenuItem,
                SEEK_INSERT_POS + offset,
            );
        }
        let ban_insert_base = SEEK_INSERT_POS + nouveaux_seek_items.len();
        for (offset, item) in nouveaux_ban_items.iter().enumerate() {
            let _ = self.menu.insert(
                item as &dyn tray_icon::menu::IsMenuItem,
                ban_insert_base + offset,
            );
        }
        let hist_insert_base = ban_insert_base + nouveaux_ban_items.len();
        for (offset, submenu) in nouveaux_hist_submenus.iter().enumerate() {
            let _ = self.menu.insert(
                submenu as &dyn tray_icon::menu::IsMenuItem,
                hist_insert_base + offset,
            );
        }
        let favoris_insert_base = hist_insert_base + nouveaux_hist_submenus.len();
        for (offset, item) in nouveaux_favoris_items.iter().enumerate() {
            let _ = self.menu.insert(
                item as &dyn tray_icon::menu::IsMenuItem,
                favoris_insert_base + offset,
            );
        }

        *self.seek_ids.lock().unwrap() = nouveaux_seek_ids;
        *self.ban_ids.lock().unwrap() = nouveaux_ban_ids;
        *self.hist_ids.lock().unwrap() = nouveaux_hist_ids;
        *self.favoris_ids.lock().unwrap() = nouveaux_favoris_ids;
        self.seek_items = nouveaux_seek_items;
        self.ban_items = nouveaux_ban_items;
        self.etats_ban = nouveaux_etats_ban;
        self.hist_submenus = nouveaux_hist_submenus;
        self.hist_children = nouveaux_hist_children;
        self.entrees_hist = nouvelles_entrees_hist;
        self.favoris_items = nouveaux_favoris_items;
        self.etats_favoris = nouveaux_etats_favoris;
        self.ecrans_seek = actifs.to_vec();
        self.lang_seek = lang;
    }

    /// Met a jour EN PLACE le libelle et les enfants des sous-menus
    /// historique DEJA PRESENTS dans le menu, sans reconstruire celui-ci
    /// (contrairement a `rebuild_items_ecrans`). Meme motif que
    /// `set_ban_etats` : le contenu de l'historique change a chaque rotation,
    /// reconstruire tout le menu a chaque fois serait couteux pour rien.
    ///
    /// Memorise `entrees` dans `self.entrees_hist` dans tous les cas (y
    /// compris quand les ecrans ne correspondent pas), pour que la
    /// reconstruction suivante (via `set_ecrans_actifs`) reparte de la bonne
    /// donnee. Si les ecrans de `entrees` ne sont pas EXACTEMENT ceux que
    /// representent les sous-menus en place (`ecrans_seek`), ne touche a rien
    /// d'autre : la reconstruction viendra a la frame suivante. Comparer les
    /// indices d'ecran et pas seulement leur nombre est indispensable, meme
    /// piege que documente sur `set_ban_etats` : deux listes de meme longueur
    /// mais d'ecrans differents poseraient les enfants d'un ecran sur le
    /// sous-menu d'un autre.
    ///
    /// Un ecran dont l'historique est vide donne un sous-menu desactive
    /// (`set_enabled(false)`) ; des qu'il a au moins une entree il redevient
    /// actif.
    pub fn set_historique(&mut self, lang: Lang, entrees: &[EntreeHistorique]) {
        self.entrees_hist = entrees.to_vec();
        let memes_ecrans = entrees.len() == self.hist_submenus.len()
            && entrees.len() == self.ecrans_seek.len()
            && entrees
                .iter()
                .zip(&self.ecrans_seek)
                .all(|(e, &ecran)| e.ecran == ecran);
        if !memes_ecrans {
            return;
        }
        let specs = historique_specs(lang, entrees);
        let mut nouveaux_hist_ids: Vec<IdActionHistorique> = Vec::new();
        for (i, (ecran, label, enfants)) in specs.into_iter().enumerate() {
            let submenu = &self.hist_submenus[i];
            submenu.set_text(&label);
            for ancien in self.hist_children[i].drain(..) {
                let _ = submenu.remove(&ancien as &dyn tray_icon::menu::IsMenuItem);
            }
            let mut nouveaux_enfants: Vec<Submenu> = Vec::new();
            let vide = enfants.is_empty();
            for (chemin, nom, deja_favori, deja_banni) in enfants {
                let (entree_submenu, mut ids) = self.construire_entree_historique(
                    lang,
                    ecran,
                    chemin,
                    nom,
                    deja_favori,
                    deja_banni,
                );
                let _ = submenu.append(&entree_submenu as &dyn tray_icon::menu::IsMenuItem);
                nouveaux_hist_ids.append(&mut ids);
                nouveaux_enfants.push(entree_submenu);
            }
            submenu.set_enabled(!vide);
            self.hist_children[i] = nouveaux_enfants;
        }
        *self.hist_ids.lock().unwrap() = nouveaux_hist_ids;
    }

    /// Construit le sous-menu d'ENTREE d'un media d'historique : ses quatre
    /// items d'action (Afficher, Favori, Ban, Ouvrir l'emplacement, voir
    /// `actions_historique_specs`), partage par `rebuild_items_ecrans` et
    /// `set_historique` pour ne jamais dupliquer cette construction.
    ///
    /// Renvoie le sous-menu ainsi que les identifiants de ses quatre items
    /// (id, ecran, chemin, action portee) a fusionner dans `hist_ids`.
    ///
    /// Icone : muda ne permet pas de poser une icone sur un `Submenu` -- voir
    /// le commentaire du champ `icone_historique`. Elle est donc posee sur
    /// l'item "Afficher" uniquement.
    fn construire_entree_historique(
        &self,
        lang: Lang,
        ecran: usize,
        chemin: PathBuf,
        nom: String,
        deja_favori: bool,
        deja_banni: bool,
    ) -> (Submenu, Vec<IdActionHistorique>) {
        let entree_submenu = Submenu::new(nom, true);
        let mut ids = Vec::with_capacity(4);
        for spec in actions_historique_specs(lang, deja_favori, deja_banni) {
            let icone = if spec.action == ActionHistorique::Afficher {
                Some(self.icone_historique.clone())
            } else {
                None
            };
            let item = IconMenuItem::new(spec.libelle, true, icone, None);
            let _ = entree_submenu.append(&item as &dyn tray_icon::menu::IsMenuItem);
            ids.push((item.id().clone(), ecran, chemin.clone(), spec.action));
        }
        (entree_submenu, ids)
    }

    /// Met a jour EN PLACE le libelle du sous-menu Profils et ses enfants
    /// (sous-lot 3b, puis profil virtuel Favoris au lot 4c-c). Meme motif que
    /// `set_historique` : retexte le sous-menu, retire les anciens enfants un
    /// a un puis ajoute les nouveaux, coche celui qui est actif.
    /// Contrairement a `set_historique`, ce sous-menu ne depend pas des
    /// ecrans : aucune condition sur `ecrans_seek` ici.
    ///
    /// `profil_ids` est rempli avec (id, cible) au meme index que les
    /// entrees de `profil_specs` : c'est cette cible typee qui identifie
    /// l'entree lors du clic, jamais son libelle traduit.
    ///
    /// Le sous-menu n'est PLUS JAMAIS grise : `profil_specs` ajoute toujours
    /// l'entree Favoris en derniere position, la liste de specs n'est donc
    /// jamais vide meme sans aucun profil reel.
    pub fn set_profils(
        &mut self,
        lang: Lang,
        profils: &[Profil],
        actif: &str,
        favoris_actif: bool,
    ) {
        self.profils_submenu
            .set_text(tr(lang, TrKey::TrayProfilsSousMenu));
        for ancien in self.profil_children.drain(..) {
            let _ = self
                .profils_submenu
                .remove(&ancien as &dyn tray_icon::menu::IsMenuItem);
        }
        let specs = profil_specs(lang, profils, actif, favoris_actif);
        let mut nouveaux_enfants: Vec<CheckMenuItem> = Vec::new();
        let mut nouveaux_ids: Vec<(MenuId, CibleProfil)> = Vec::new();
        for spec in specs {
            let item = CheckMenuItem::new(spec.libelle, true, spec.coche, None);
            let _ = self
                .profils_submenu
                .append(&item as &dyn tray_icon::menu::IsMenuItem);
            nouveaux_ids.push((item.id().clone(), spec.cible));
            nouveaux_enfants.push(item);
        }
        self.profils_submenu.set_enabled(true);
        self.profil_children = nouveaux_enfants;
        *self.profil_ids.lock().unwrap() = nouveaux_ids;
    }
}

/// Icone 32x32 de la zone de notification : RGBA brut embarque (aucun decodage).
///
/// Logo stitch (moniteur montagnes) : couleurs quand la rotation est active,
/// version grisee quand elle est en pause.
fn make_icon(paused: bool) -> Icon {
    let rgba = if paused {
        include_bytes!("../../assets/tray-pause-32.rgba").to_vec()
    } else {
        include_bytes!("../../assets/tray-active-32.rgba").to_vec()
    };
    Icon::from_rgba(rgba, 32, 32).expect("icone valide")
}

/// Charge une icone de menu 16x16 RGBA embarquee.
///
/// Maquette stitch : les actions de lecture sont ORANGE, les actions
/// utilitaires (seek, revoir, dossiers) VIOLETTES, memes couleurs dans les
/// deux themes (fichiers -color-16). L'icone applicative ("app") est en
/// couleurs natives. ecran-noir, quitter, bannir, debannir, favori et
/// retirer-favori restent monochromes et suivent le theme : `sombre` true ->
/// -light-16 (glyphe clair), false -> -dark-16 (glyphe fonce).
fn charger_icone_menu(nom: &str, sombre: bool) -> tray_icon::menu::Icon {
    // Les variantes de chaque icone sont embarquees a la compilation.
    // On ne peut pas construire le chemin dynamiquement avec include_bytes! ;
    // on utilise un match sur le nom pour selectionner les bons octets.
    let rgba: Vec<u8> = match nom {
        "app" => include_bytes!("../../assets/menu/app-16.rgba").to_vec(),
        "demarrer" => include_bytes!("../../assets/menu/demarrer-color-16.rgba").to_vec(),
        "arreter" => include_bytes!("../../assets/menu/arreter-color-16.rgba").to_vec(),
        "suivant" => include_bytes!("../../assets/menu/suivant-color-16.rgba").to_vec(),
        "precedent" => include_bytes!("../../assets/menu/precedent-color-16.rgba").to_vec(),
        "seek" => include_bytes!("../../assets/menu/seek-color-16.rgba").to_vec(),
        "pause" => include_bytes!("../../assets/menu/pause-color-16.rgba").to_vec(),
        "revoir" => include_bytes!("../../assets/menu/revoir-color-16.rgba").to_vec(),
        "fenetre" => include_bytes!("../../assets/menu/fenetre-color-16.rgba").to_vec(),
        "ecran-noir" if sombre => {
            include_bytes!("../../assets/menu/ecran-noir-light-16.rgba").to_vec()
        }
        "ecran-noir" => include_bytes!("../../assets/menu/ecran-noir-dark-16.rgba").to_vec(),
        "quitter" if sombre => include_bytes!("../../assets/menu/quitter-light-16.rgba").to_vec(),
        "quitter" => include_bytes!("../../assets/menu/quitter-dark-16.rgba").to_vec(),
        "bannir" if sombre => include_bytes!("../../assets/menu/bannir-light-16.rgba").to_vec(),
        "bannir" => include_bytes!("../../assets/menu/bannir-dark-16.rgba").to_vec(),
        "debannir" if sombre => include_bytes!("../../assets/menu/debannir-light-16.rgba").to_vec(),
        "debannir" => include_bytes!("../../assets/menu/debannir-dark-16.rgba").to_vec(),
        "favori" if sombre => include_bytes!("../../assets/menu/favori-light-16.rgba").to_vec(),
        "favori" => include_bytes!("../../assets/menu/favori-dark-16.rgba").to_vec(),
        "retirer-favori" if sombre => {
            include_bytes!("../../assets/menu/retirer-favori-light-16.rgba").to_vec()
        }
        "retirer-favori" => {
            include_bytes!("../../assets/menu/retirer-favori-dark-16.rgba").to_vec()
        }
        _ => vec![0u8; 1024],
    };
    tray_icon::menu::Icon::from_rgba(rgba, 16, 16).expect("icone menu valide")
}

/// Active le mode sombre pour les menus popup via l'API non documentee
/// `SetPreferredAppMode` (uxtheme.dll, ordinal 135).
///
/// Cette fonction est utilisee par de nombreuses applications open source
/// (ex. winit, tauri, everything) pour que les menus contextuels suivent
/// le theme sombre du systeme. L'ordinal 135 est stable depuis Windows 10 1903.
/// Signature C : int SetPreferredAppMode(int mode) ou mode=1 = AllowDark.
fn activer_menus_sombres() {
    use windows::core::PCSTR;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

    unsafe {
        // Charge uxtheme.dll ; deja charge par le systeme dans la plupart des cas.
        let Ok(hmod) = LoadLibraryA(PCSTR(c"uxtheme.dll".as_ptr() as *const u8)) else {
            return;
        };
        // Recupere SetPreferredAppMode par ordinal 135 (non exporte par nom).
        // PCSTR(135 as *const u8) est la convention Win32 pour un ordinal.
        let Some(proc) = GetProcAddress(hmod, PCSTR(135usize as *const u8)) else {
            return;
        };
        // Transmute vers la signature attendue et appel avec mode=1 (AllowDark).
        let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(proc);
        set_mode(1);
    }
}

/// Lit la preference de theme des applications depuis le registre Windows.
///
/// Cle : HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize
/// Valeur DWORD : AppsUseLightTheme ; 0 = sombre, 1 ou absent = clair.
/// Retourne true si le theme des applications est sombre.
fn theme_apps_sombre() -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

    let cle: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let valeur: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();

    let mut data: u32 = 1; // defaut = clair si lecture impossible
    let mut taille: u32 = std::mem::size_of::<u32>() as u32;

    let ok = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(cle.as_ptr()),
            PCWSTR(valeur.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut _),
            Some(&mut taille),
        )
    };

    // AppsUseLightTheme == 0 signifie theme sombre
    ok.is_ok() && data == 0
}
