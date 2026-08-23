//! Construction de l'icone tray et de son menu initial.
//!
//! Contient uniquement `Tray::new`, qui construit tous les items du menu dans
//! l'ordre de la maquette stitch et cree l'icone de zone de notification.

use tray_icon::menu::{CheckMenuItem, IconMenuItem, Menu, MenuId, PredefinedMenuItem, Submenu};
use tray_icon::TrayIconBuilder;

use crate::i18n::{tr, Lang, TrKey};

use std::sync::{Arc, Condvar, Mutex};

use super::icones::{activer_menus_sombres, charger_icone_menu, make_icon, theme_apps_sombre};
use super::{
    ban_specs, favoris_specs, historique_specs, seek_specs, CibleProfil, EntreeHistorique,
    EntreeMenuHistorique, EtatBanEcran, EtatFavoriEcran, IdActionHistorique, Inner, SharedState,
    Tray,
};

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
        let mut hist_children: Vec<Vec<EntreeMenuHistorique>> = Vec::new();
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

        // Etat reellement porte par les icones qui viennent d'etre posees :
        // les items ban sont tous crees avec `icone_bannir` et les items
        // favoris avec `icone_favori`, donc `false` partout. Calcule ici, avant
        // le litteral de structure, car `ban_items` et `favoris_items` y sont
        // deplaces.
        let ban_icones_posees = vec![false; ban_items.len()];
        let favoris_icones_posees = vec![false; favoris_items.len()];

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
            icones_running_posees: None,
            ban_icones_posees,
            favoris_icones_posees,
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
