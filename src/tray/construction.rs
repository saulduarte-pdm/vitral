//! Construction de l'icone tray et de son menu initial.
//!
//! Contient uniquement `Tray::new`, qui construit les items globaux du menu
//! (plus d'actions par ecran) et cree l'icone de zone de notification.

use tray_icon::menu::{CheckMenuItem, IconMenuItem, Menu, PredefinedMenuItem, Submenu};
use tray_icon::TrayIconBuilder;

use crate::i18n::{tr, Lang, TrKey};

use std::sync::{Arc, Condvar, Mutex};

use super::icones::{activer_menus_sombres, charger_icone_menu, make_icon, theme_apps_sombre};
use super::{CibleProfil, Inner, SharedState, Tray};

impl Tray {
    /// Cree l'icone tray et son menu. Renvoie None si la creation echoue.
    ///
    /// `_n_ecrans` : nombre de moniteurs connus au demarrage (conserve pour
    /// ne pas changer le site d'appel ; plus utilise depuis que le menu n'a
    /// plus d'actions par ecran). `lang` : langue effective au demarrage
    /// (voir `App::lang`) ; les libelles sont retextables ensuite via
    /// `set_lang`.
    pub fn new(_n_ecrans: usize, lang: Lang) -> Option<Self> {
        // Active le mode sombre pour les menus popup (uxtheme.dll ordinal 135).
        // Doit etre appele avant la creation du Menu.
        activer_menus_sombres();

        // Choix du jeu d'icones selon le theme des applications Windows.
        // Theme sombre -> icones claires (#E8E8E8) ; theme clair -> icones foncees (#404040).
        let sombre = theme_apps_sombre();

        let menu = Menu::new();
        // En-tete : icone applicative + nom. Cliquable (ouvre la fenetre) car
        // un item desactive serait grise par Windows, icone comprise. Nom
        // propre : jamais traduit, jamais retexte.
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

        // Sous-menu "Profils" : cree vide et desactive, aucun profil connu a
        // ce stade. Corrige a la premiere frame par `set_profils`.
        let profils_submenu = Submenu::new(tr(lang, TrKey::TrayProfilsSousMenu), false);
        let profil_children: Vec<CheckMenuItem> = Vec::new();
        let profil_ids: Vec<(tray_icon::menu::MenuId, CibleProfil)> = Vec::new();

        let pause = IconMenuItem::new(
            tr(lang, TrKey::TrayPause),
            true,
            Some(charger_icone_menu("pause", sombre)),
            None,
        );
        let blackout = IconMenuItem::new(
            tr(lang, TrKey::TrayEcranNoirQuitter),
            true,
            Some(charger_icone_menu("ecran-noir", sombre)),
            None,
        );
        let quit = IconMenuItem::new(
            tr(lang, TrKey::BtnQuitter),
            true,
            Some(charger_icone_menu("quitter", sombre)),
            None,
        );

        // Coches corrigees a la premiere frame par `set_coquille`.
        let interface_submenu = Submenu::new(tr(lang, TrKey::TrayInterface), true);
        let legacy = CheckMenuItem::new(tr(lang, TrKey::PilleLegacy), true, false, None);
        let moderne = CheckMenuItem::new(tr(lang, TrKey::PilleModerne), true, false, None);
        interface_submenu.append_items(&[&legacy, &moderne]).ok()?;

        // Copies des identifiants avant que les items soient consommes par append_items.
        let entete_id = entete.id().clone();
        let startstop_id = startstop.id().clone();
        let next_id = next.id().clone();
        let previous_id = previous.id().clone();
        let pause_id = pause.id().clone();
        let blackout_id = blackout.id().clone();
        let quit_id = quit.id().clone();

        // Menu plat : actions globales uniquement, plus d'items par ecran
        // ni d'"Ouvrir la fenetre" / "Revoir en cours". L'en-tete ouvre
        // la fenetre (voir `TrayAction::Show`).
        menu.append_items(&[
            &entete,
            &PredefinedMenuItem::separator(),
            &startstop,
            &next,
            &previous,
            &pause,
            &PredefinedMenuItem::separator(),
            &profils_submenu,
            &PredefinedMenuItem::separator(),
            &blackout,
            &quit,
            &PredefinedMenuItem::separator(),
            &interface_submenu,
        ])
        .ok()?;

        // Clone AVANT le transfert a with_menu ci-dessous : sinon la
        // poignee du menu principal serait perdue et le lot 2 (sous-menus
        // par ecran) ne pourrait plus y inserer/retirer quoi que ce soit
        // apres la construction (Menu derive Clone, poignee Rc bon marche).
        let menu_clone = menu.clone();

        let tooltip_initial = format!(
            "{} - {}",
            crate::APP_NAME,
            tr(lang, TrKey::TrayTooltipRotationPause)
        );
        // Clic droit : menu contextuel. Clic gauche : pas de menu (le
        // defaut de tray-icon ouvrirait le menu au premier clic d'un
        // double-clic, ce qui empecherait d'ouvrir le compact).
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(tooltip_initial)
            .with_icon(make_icon(true))
            .build()
            .ok()?;

        Some(Self {
            icon: tray,
            menu: menu_clone,
            startstop_item: startstop,
            next_item: next,
            previous_item: previous,
            pause_item: pause,
            blackout_item: blackout,
            quit_item: quit,
            entete_id,
            startstop_id,
            next_id,
            previous_id,
            profils_submenu,
            profil_children,
            profil_ids: Arc::new(Mutex::new(profil_ids)),
            ecrans_submenus: Vec::new(),
            ecran_ids: Arc::new(Mutex::new(Vec::new())),
            pause_id,
            blackout_id,
            quit_id,
            interface_submenu,
            legacy_item: legacy,
            moderne_item: moderne,
            last_running: false,
            last_pause: false,
            icones_running_posees: None,
            shared: Arc::new(SharedState {
                inner: Mutex::new(Inner {
                    pending: Vec::new(),
                    wake: false,
                }),
                cv: Condvar::new(),
            }),
        })
    }
}
