//! Installation des handlers d'evenements tray et drainage des actions.
//!
//! Contient `Tray::install_handler` (thread waker + handlers `MenuEvent` et
//! `TrayIconEvent`) et `Tray::poll`, qui draine les actions en attente pour
//! `App::update`.

use std::sync::Arc;

use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

use crate::config::Coquille;

use super::{SharedState, Tray, TrayAction};

fn enfiler(shared: &Arc<SharedState>, action: TrayAction) {
    let mut guard = shared.inner.lock().unwrap();
    guard.pending.push(action);
    guard.wake = true;
    drop(guard);
    shared.cv.notify_one();
}

impl Tray {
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
        let profil_ids = self.profil_ids.clone();
        let ecran_ids = self.ecran_ids.clone();
        let pause_id = self.pause_id.clone();
        let blackout_id = self.blackout_id.clone();
        let quit_id = self.quit_id.clone();
        let legacy_id = self.legacy_item.id().clone();
        let moderne_id = self.moderne_item.id().clone();

        MenuEvent::set_event_handler(Some(Arc::new(move |ev: MenuEvent| {
            let action = if ev.id == startstop_id {
                Some(TrayAction::StartStop)
            } else if ev.id == next_id {
                Some(TrayAction::Next)
            } else if ev.id == previous_id {
                Some(TrayAction::Previous)
            } else if let Some(cible) = {
                // Verrou tres court : recherche lineaire dans une poignee
                // d'items, relache avant tout traitement.
                let guard = profil_ids.lock().unwrap();
                guard
                    .iter()
                    .find(|(id, _)| *id == ev.id)
                    .map(|(_, cible)| cible.clone())
            } {
                Some(TrayAction::Profil { cible })
            } else if let Some((ecran, action)) = {
                // Verrou tres court : recherche lineaire, relachee avant tout
                // traitement, meme motif que profil_ids ci-dessus.
                let guard = ecran_ids.lock().unwrap();
                guard
                    .iter()
                    .find(|(id, _, _)| *id == ev.id)
                    .map(|(_, ecran, action)| (*ecran, action.clone()))
            } {
                Some(TrayAction::Ecran { ecran, action })
            } else if ev.id == pause_id {
                Some(TrayAction::Pause)
            } else if ev.id == blackout_id {
                Some(TrayAction::Blackout)
            } else if ev.id == entete_id {
                Some(TrayAction::Show)
            } else if ev.id == quit_id {
                Some(TrayAction::Quit)
            } else if ev.id == legacy_id {
                Some(TrayAction::Coquille(Coquille::Legacy))
            } else if ev.id == moderne_id {
                Some(TrayAction::Coquille(Coquille::Moderne))
            } else {
                None
            };
            if let Some(a) = action {
                enfiler(&shared, a);
            }
        })));

        let shared_icone = Arc::clone(&self.shared);
        TrayIconEvent::set_event_handler(Some(move |event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                position,
                ..
            } => {
                enfiler(
                    &shared_icone,
                    TrayAction::ToggleFlyout {
                        x_physique: position.x.round() as i32,
                        y_physique: position.y.round() as i32,
                    },
                );
            }
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => {
                enfiler(&shared_icone, TrayAction::Show);
            }
            _ => {}
        }));
    }

    /// Draine les actions en attente et les renvoie.
    pub fn poll(&self) -> Vec<TrayAction> {
        let mut guard = self.shared.inner.lock().unwrap();
        std::mem::take(&mut guard.pending)
    }
}
