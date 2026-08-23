//! Installation du handler d'evenements de menu et drainage des actions.
//!
//! Contient `Tray::install_handler` (thread waker + handler `MenuEvent`) et
//! `Tray::poll`, qui draine les actions en attente pour `App::update`.

use std::sync::Arc;

use tray_icon::menu::MenuEvent;

use super::{Tray, TrayAction};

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
}
