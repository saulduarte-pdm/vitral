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
use tray_icon::menu::{IconMenuItem, Menu, MenuEvent, MenuId, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Action issue du menu tray.
#[derive(Clone, Copy, PartialEq, Eq)]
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
}

/// Calcule les items de seek attendus pour les ecrans actifs donnes.
///
/// Fonction pure (testable) : pour chaque ecran actif i (indice 0-based, dans
/// l'ordre de `actifs`), produit deux entrees (ecran, secondes, libelle) :
/// +1 min (60 s) puis +10 min (600 s). Utilisee a la fois par `Tray::new` et
/// par `Tray::set_ecrans_actifs` pour ne jamais dupliquer la regle de nommage.
pub(crate) fn seek_specs(actifs: &[usize]) -> Vec<(usize, i64, String)> {
    let mut specs = Vec::with_capacity(actifs.len() * 2);
    for &i in actifs {
        specs.push((i, 60, format!("Écran {} : +1 min", i + 1)));
        specs.push((i, 600, format!("Écran {} : +10 min", i + 1)));
    }
    specs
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
/// (voir l'ordre construit dans `Tray::new`).
const SEEK_INSERT_POS: usize = 7;

/// Icone tray et son menu.
pub struct Tray {
    icon: TrayIcon,
    /// Menu racine (clone partageant le meme objet natif que celui transmis a
    /// `TrayIconBuilder`), conserve pour inserer/retirer les items de seek.
    menu: Menu,
    /// Item Demarrer/Arreter conserve pour mettre a jour son libelle selon l'etat.
    startstop_item: IconMenuItem,
    /// Identifiants des elements de menu (copies a la creation, avant transfert).
    /// L'en-tete (icone + nom) ouvre la fenetre, comme "Afficher les dossiers".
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
    /// Identifiants des items de seek : (id, index ecran 0-based, secondes).
    /// Partage avec le handler de `install_handler` ; mis a jour par
    /// `set_ecrans_actifs`. Le verrou est tres court et les deux cotes
    /// tournent sur le fil principal : aucun blocage possible.
    seek_ids: Arc<Mutex<Vec<(MenuId, usize, i64)>>>,
    pause_id: MenuId,
    review_id: MenuId,
    blackout_id: MenuId,
    show_id: MenuId,
    quit_id: MenuId,
    shared: Arc<SharedState>,
}

impl Tray {
    /// Cree l'icone tray et son menu. Renvoie None si la creation echoue.
    ///
    /// `n_ecrans` : nombre de moniteurs connus au demarrage. Pour chaque ecran i,
    /// deux items de seek sont inseres apres "Fond precedent" :
    /// "Ecran {i+1} +1 min" et "Ecran {i+1} +10 min".
    pub fn new(n_ecrans: usize) -> Option<Self> {
        // Active le mode sombre pour les menus popup (uxtheme.dll ordinal 135).
        // Doit etre appele avant la creation du Menu.
        activer_menus_sombres();

        // Choix du jeu d'icones selon le theme des applications Windows.
        // Theme sombre -> icones claires (#E8E8E8) ; theme clair -> icones foncees (#404040).
        let sombre = theme_apps_sombre();

        let menu = Menu::new();
        // En-tete de la maquette stitch : icone applicative + nom. Cliquable
        // (ouvre la fenetre) car un item desactive serait grise par Windows,
        // icone comprise.
        let entete = IconMenuItem::new(
            "Wallpaper Rotator",
            true,
            Some(charger_icone_menu("app", sombre)),
            None,
        );
        let startstop = IconMenuItem::new(
            "Démarrer / Arrêter",
            true,
            Some(charger_icone_menu("demarrer", sombre)),
            None,
        );
        let next = IconMenuItem::new(
            "Fond suivant",
            true,
            Some(charger_icone_menu("suivant", sombre)),
            None,
        );
        let previous = IconMenuItem::new(
            "Fond précédent",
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
        for (ecran, secs, label) in seek_specs(&ecrans_seek) {
            let item = IconMenuItem::new(label, true, Some(icone_seek.clone()), None);
            seek_ids.push((item.id().clone(), ecran, secs));
            seek_items.push(item);
        }

        let pause = IconMenuItem::new(
            "Pause / Reprise",
            true,
            Some(charger_icone_menu("pause", sombre)),
            None,
        );
        let review = IconMenuItem::new(
            "Revoir en cours",
            true,
            Some(charger_icone_menu("revoir", sombre)),
            None,
        );
        let blackout = IconMenuItem::new(
            "Écran noir / Quitter",
            true,
            Some(charger_icone_menu("ecran-noir", sombre)),
            None,
        );
        let show = IconMenuItem::new(
            "Afficher les dossiers",
            true,
            Some(charger_icone_menu("fenetre", sombre)),
            None,
        );
        let quit = IconMenuItem::new(
            "Quitter",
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
        // ecran, Afficher les dossiers + Revoir, puis sortie.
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
        menu.append_items(&[
            &PredefinedMenuItem::separator(),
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

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Wallpaper Rotator - rotation en pause")
            .with_icon(make_icon(true))
            .build()
            .ok()?;

        Some(Self {
            icon: tray,
            menu: menu_conserve,
            startstop_item: startstop,
            entete_id,
            startstop_id,
            next_id,
            previous_id,
            seek_items,
            icone_seek,
            ecrans_seek,
            seek_ids: Arc::new(Mutex::new(seek_ids)),
            pause_id,
            review_id,
            blackout_id,
            show_id,
            quit_id,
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
    ///   tooltip generique "rotation active".
    pub fn set_state(&self, running: bool, prochain: Option<(u32, u32)>) {
        let _ = self.icon.set_icon(Some(make_icon(!running)));
        // Libelle dynamique comme la maquette : "Arrêter" quand la rotation
        // tourne, "Démarrer" quand elle est arretee.
        self.startstop_item
            .set_text(if running { "Arrêter" } else { "Démarrer" });
        let tooltip = if running {
            match prochain {
                Some((h, m)) => format!("Wallpaper Rotator - prochain fond a {:02}:{:02}", h, m),
                None => "Wallpaper Rotator - rotation active".to_owned(),
            }
        } else {
            "Wallpaper Rotator - rotation en pause".to_owned()
        };
        let _ = self.icon.set_tooltip(Some(tooltip));
    }

    /// Reconstruit les items de seek du menu pour qu'ils ne listent que les
    /// ecrans actifs donnes (connectes et non exclus par l'utilisateur).
    ///
    /// Sans effet si `actifs` est identique a la liste deja representee.
    /// Sinon : retire les anciens items du menu, recree les items depuis
    /// `seek_specs`, les insere aux memes positions (SEEK_INSERT_POS et
    /// suivantes) et met a jour la table partagee avec le handler de menu.
    /// Les erreurs de retrait/insertion sont ignorees silencieusement, comme
    /// le reste du code de ce module.
    pub fn set_ecrans_actifs(&mut self, actifs: &[usize]) {
        if actifs == self.ecrans_seek.as_slice() {
            return;
        }

        for item in &self.seek_items {
            let _ = self.menu.remove(item as &dyn tray_icon::menu::IsMenuItem);
        }

        let mut nouveaux_items: Vec<IconMenuItem> = Vec::new();
        let mut nouveaux_ids: Vec<(MenuId, usize, i64)> = Vec::new();
        for (ecran, secs, label) in seek_specs(actifs) {
            let item = IconMenuItem::new(label, true, Some(self.icone_seek.clone()), None);
            nouveaux_ids.push((item.id().clone(), ecran, secs));
            nouveaux_items.push(item);
        }

        for (offset, item) in nouveaux_items.iter().enumerate() {
            let _ = self.menu.insert(
                item as &dyn tray_icon::menu::IsMenuItem,
                SEEK_INSERT_POS + offset,
            );
        }

        *self.seek_ids.lock().unwrap() = nouveaux_ids;
        self.seek_items = nouveaux_items;
        self.ecrans_seek = actifs.to_vec();
    }
}

/// Icone 32x32 de la zone de notification : RGBA brut embarque (aucun decodage).
///
/// Logo stitch (moniteur montagnes) : couleurs quand la rotation est active,
/// version grisee quand elle est en pause.
fn make_icon(paused: bool) -> Icon {
    let rgba = if paused {
        include_bytes!("../assets/tray-pause-32.rgba").to_vec()
    } else {
        include_bytes!("../assets/tray-active-32.rgba").to_vec()
    };
    Icon::from_rgba(rgba, 32, 32).expect("icone valide")
}

/// Charge une icone de menu 16x16 RGBA embarquee.
///
/// Maquette stitch : les actions de lecture sont ORANGE, les actions
/// utilitaires (seek, revoir, dossiers) VIOLETTES, memes couleurs dans les
/// deux themes (fichiers -color-16). L'icone applicative ("app") est en
/// couleurs natives. Seuls ecran-noir et quitter restent monochromes et
/// suivent le theme : `sombre` true -> -light-16 (glyphe clair), false ->
/// -dark-16 (glyphe fonce).
fn charger_icone_menu(nom: &str, sombre: bool) -> tray_icon::menu::Icon {
    // Les variantes de chaque icone sont embarquees a la compilation.
    // On ne peut pas construire le chemin dynamiquement avec include_bytes! ;
    // on utilise un match sur le nom pour selectionner les bons octets.
    let rgba: Vec<u8> = match nom {
        "app" => include_bytes!("../assets/menu/app-16.rgba").to_vec(),
        "demarrer" => include_bytes!("../assets/menu/demarrer-color-16.rgba").to_vec(),
        "suivant" => include_bytes!("../assets/menu/suivant-color-16.rgba").to_vec(),
        "precedent" => include_bytes!("../assets/menu/precedent-color-16.rgba").to_vec(),
        "seek" => include_bytes!("../assets/menu/seek-color-16.rgba").to_vec(),
        "pause" => include_bytes!("../assets/menu/pause-color-16.rgba").to_vec(),
        "revoir" => include_bytes!("../assets/menu/revoir-color-16.rgba").to_vec(),
        "fenetre" => include_bytes!("../assets/menu/fenetre-color-16.rgba").to_vec(),
        "ecran-noir" if sombre => {
            include_bytes!("../assets/menu/ecran-noir-light-16.rgba").to_vec()
        }
        "ecran-noir" => include_bytes!("../assets/menu/ecran-noir-dark-16.rgba").to_vec(),
        "quitter" if sombre => include_bytes!("../assets/menu/quitter-light-16.rgba").to_vec(),
        "quitter" => include_bytes!("../assets/menu/quitter-dark-16.rgba").to_vec(),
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

#[cfg(test)]
mod seek_specs_tests {
    use super::seek_specs;

    #[test]
    fn liste_vide_renvoie_vec_vide() {
        assert!(seek_specs(&[]).is_empty());
    }

    #[test]
    fn deux_ecrans_contigus() {
        let specs = seek_specs(&[0, 1]);
        assert_eq!(
            specs,
            vec![
                (0, 60, "Écran 1 : +1 min".to_owned()),
                (0, 600, "Écran 1 : +10 min".to_owned()),
                (1, 60, "Écran 2 : +1 min".to_owned()),
                (1, 600, "Écran 2 : +10 min".to_owned()),
            ]
        );
    }

    #[test]
    fn indices_non_contigus() {
        let specs = seek_specs(&[2]);
        assert_eq!(
            specs,
            vec![
                (2, 60, "Écran 3 : +1 min".to_owned()),
                (2, 600, "Écran 3 : +10 min".to_owned()),
            ]
        );
    }
}
