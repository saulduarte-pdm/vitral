//! Icone de zone de notification et son menu. Event-driven : reveille l'UI.
//!
//! Deviation par rapport au code de reference : `MenuEvent::set_event_handler`
//! desactive le canal `MenuEvent::receiver()` (les deux sont mutuellement
//! exclusifs selon la doc muda). On suit donc le schema de `hotkeys.rs` :
//! handler global qui pousse dans un `Arc<SharedState>` ET appelle
//! `ctx.request_repaint()`, puis `poll()` qui draine le vecteur partage.

use std::sync::{Arc, Mutex};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// Action issue du menu tray.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Next,
    Pause,
    ReviewCurrent,
    Show,
    Quit,
}

/// Etat partage entre le handler (thread OS) et le fil egui.
struct SharedState {
    pending: Mutex<Vec<TrayAction>>,
}

/// Icone tray et son menu.
pub struct Tray {
    _icon: TrayIcon,
    /// Identifiants des elements de menu (copies a la creation, avant transfert).
    next_id: MenuId,
    pause_id: MenuId,
    review_id: MenuId,
    show_id: MenuId,
    quit_id: MenuId,
    shared: Arc<SharedState>,
}

impl Tray {
    /// Cree l'icone tray et son menu. Renvoie None si la creation echoue.
    pub fn new() -> Option<Self> {
        let menu = Menu::new();
        let next = MenuItem::new("Image suivante", true, None);
        let pause = MenuItem::new("Pause / Reprise", true, None);
        let review = MenuItem::new("Revoir en cours", true, None);
        let show = MenuItem::new("Afficher la fenetre", true, None);
        let quit = MenuItem::new("Quitter", true, None);

        // Copies des identifiants avant que les items soient consommes par append_items.
        let next_id = next.id().clone();
        let pause_id = pause.id().clone();
        let review_id = review.id().clone();
        let show_id = show.id().clone();
        let quit_id = quit.id().clone();

        menu.append_items(&[
            &next,
            &pause,
            &review,
            &PredefinedMenuItem::separator(),
            &show,
            &quit,
        ])
        .ok()?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Wallpaper Rotator")
            .with_icon(make_icon())
            .build()
            .ok()?;

        Some(Self {
            _icon: tray,
            next_id,
            pause_id,
            review_id,
            show_id,
            quit_id,
            shared: Arc::new(SharedState {
                pending: Mutex::new(Vec::new()),
            }),
        })
    }

    /// Installe les handlers d'evenements (a appeler une seule fois via le flag
    /// `hotkey_handler_set` existant dans App).
    ///
    /// `MenuEvent::set_event_handler` desactive le canal receiver ; les actions
    /// sont donc stockees dans le SharedState partage et drainables via `poll()`.
    pub fn install_handler(&self, ctx: egui::Context) {
        let shared = Arc::clone(&self.shared);
        let next_id = self.next_id.clone();
        let pause_id = self.pause_id.clone();
        let review_id = self.review_id.clone();
        let show_id = self.show_id.clone();
        let quit_id = self.quit_id.clone();

        let ctx_menu = ctx.clone();
        MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
            let action = if ev.id == next_id {
                Some(TrayAction::Next)
            } else if ev.id == pause_id {
                Some(TrayAction::Pause)
            } else if ev.id == review_id {
                Some(TrayAction::ReviewCurrent)
            } else if ev.id == show_id {
                Some(TrayAction::Show)
            } else if ev.id == quit_id {
                Some(TrayAction::Quit)
            } else {
                None
            };
            if let Some(a) = action {
                if let Ok(mut p) = shared.pending.lock() {
                    p.push(a);
                }
            }
            ctx_menu.request_repaint();
        }));

        TrayIconEvent::set_event_handler(Some(move |_: TrayIconEvent| {
            ctx.request_repaint();
        }));
    }

    /// Draine les actions en attente et les renvoie.
    pub fn poll(&self) -> Vec<TrayAction> {
        if let Ok(mut pending) = self.shared.pending.lock() {
            std::mem::take(&mut *pending)
        } else {
            Vec::new()
        }
    }
}

/// Icone 32x32 generee en memoire (aucun fichier asset). Bleu plein.
fn make_icon() -> Icon {
    const N: u32 = 32;
    let mut rgba = vec![0u8; (N * N * 4) as usize];
    for px in rgba.chunks_exact_mut(4) {
        px[0] = 40;
        px[1] = 90;
        px[2] = 200;
        px[3] = 255;
    }
    Icon::from_rgba(rgba, N, N).expect("icone valide")
}
