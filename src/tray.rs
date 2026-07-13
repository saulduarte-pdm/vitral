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
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Action issue du menu tray.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    StartStop,
    Next,
    Previous,
    /// Seek relatif sur un ecran precis (screen = index 0-based, secs = secondes).
    Seek { screen: usize, secs: i64 },
    Pause,
    ReviewCurrent,
    Blackout,
    Show,
    Quit,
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
    /// Identifiants des elements de menu (copies a la creation, avant transfert).
    startstop_id: MenuId,
    next_id: MenuId,
    previous_id: MenuId,
    /// Items de seek par ecran : (id, index ecran 0-based, secondes).
    seek_ids: Vec<(MenuId, usize, i64)>,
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
        let menu = Menu::new();
        let startstop = MenuItem::new("Demarrer / Arreter", true, None);
        let next = MenuItem::new("Fond suivant", true, None);
        let previous = MenuItem::new("Fond precedent", true, None);

        // Construction dynamique des items de seek par ecran.
        // Chaque ecran i genere deux items : +1 min (60 s) et +10 min (600 s).
        let mut seek_items: Vec<MenuItem> = Vec::new();
        let mut seek_ids: Vec<(MenuId, usize, i64)> = Vec::new();
        for i in 0..n_ecrans {
            let item1 = MenuItem::new(format!("Ecran {} +1 min", i + 1), true, None);
            let item10 = MenuItem::new(format!("Ecran {} +10 min", i + 1), true, None);
            seek_ids.push((item1.id().clone(), i, 60));
            seek_ids.push((item10.id().clone(), i, 600));
            seek_items.push(item1);
            seek_items.push(item10);
        }

        let pause = MenuItem::new("Pause / Reprise", true, None);
        let review = MenuItem::new("Revoir en cours", true, None);
        let blackout = MenuItem::new("Ecran noir / Quitter", true, None);
        let show = MenuItem::new("Afficher la fenetre", true, None);
        let quit = MenuItem::new("Quitter", true, None);

        // Copies des identifiants avant que les items soient consommes par append_items.
        let startstop_id = startstop.id().clone();
        let next_id = next.id().clone();
        let previous_id = previous.id().clone();
        let pause_id = pause.id().clone();
        let review_id = review.id().clone();
        let blackout_id = blackout.id().clone();
        let show_id = show.id().clone();
        let quit_id = quit.id().clone();

        // Items fixes avant les seeks.
        menu.append_items(&[&startstop, &next, &previous]).ok()?;
        // Items de seek par ecran (vide si n_ecrans == 0).
        for item in &seek_items {
            menu.append_items(&[item as &dyn tray_icon::menu::IsMenuItem]).ok()?;
        }
        // Items fixes apres les seeks.
        menu.append_items(&[
            &pause,
            &review,
            &blackout,
            &PredefinedMenuItem::separator(),
            &show,
            &quit,
        ])
        .ok()?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Wallpaper Rotator - rotation en pause")
            .with_icon(make_icon(true))
            .build()
            .ok()?;

        Some(Self {
            icon: tray,
            startstop_id,
            next_id,
            previous_id,
            seek_ids,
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
            } else if let Some(&(_, screen, secs)) =
                seek_ids.iter().find(|(id, _, _)| *id == ev.id)
            {
                Some(TrayAction::Seek { screen, secs })
            } else if ev.id == pause_id {
                Some(TrayAction::Pause)
            } else if ev.id == review_id {
                Some(TrayAction::ReviewCurrent)
            } else if ev.id == blackout_id {
                Some(TrayAction::Blackout)
            } else if ev.id == show_id {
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
}

/// Icone 32x32 de la zone de notification : RGBA brut embarque (aucun decodage).
///
/// `paused` : true = icone orange (pause), false = icone gris (actif).
/// L'ancien assets/icon-32.rgba reste reference par d'autres modules (fenetre).
fn make_icon(paused: bool) -> Icon {
    let rgba = if paused {
        include_bytes!("../assets/tray-pause-32.rgba").to_vec()
    } else {
        include_bytes!("../assets/tray-active-32.rgba").to_vec()
    };
    Icon::from_rgba(rgba, 32, 32).expect("icone valide")
}
