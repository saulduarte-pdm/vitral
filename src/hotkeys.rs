//! Raccourcis clavier globaux (global-hotkey 0.6). Event-driven : aucun
//! polling actif. L'UI est réveillée même fenêtre masquée via un handler
//! qui appelle `ctx.request_repaint()`.
//!
//! # Limitation API
//! `GlobalHotKeyEvent::set_event_handler` utilise un `OnceCell` : il ne peut
//! être appelé qu'une seule fois. Une fois installé, le canal interne de la
//! crate n'est plus alimenté. On utilise donc un état partagé
//! (`Arc<SharedState>`) pour que le handler stocke les actions en attente et
//! les expose via `poll()`.

use crate::config::Hotkeys;
use global_hotkey::{hotkey::HotKey, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::{
    collections::HashMap,
    str::FromStr,
    sync::{Arc, Mutex},
};

/// Action déclenchée par un raccourci global.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HotkeyAction {
    /// Ouvre la revue des images actuellement affichées.
    ReviewCurrent,
    /// Ouvre la revue des images du lot précédent.
    ReviewPrevious,
    /// Passe immédiatement au lot suivant.
    Next,
    /// Bascule pause/reprise de la rotation.
    Pause,
}

/// État partagé entre le handler (thread OS) et le fil egui.
struct SharedState {
    /// Mapping id HotKey -> action.
    map: Mutex<HashMap<u32, HotkeyAction>>,
    /// Actions reçues depuis le dernier appel à `poll`.
    pending: Mutex<Vec<HotkeyAction>>,
}

/// Gère l'enregistrement des raccourcis et la distribution des actions.
pub struct HotkeyManager {
    manager: GlobalHotKeyManager,
    /// Hotkeys actuellement enregistrées (pour désenregistrement).
    registered: Vec<HotKey>,
    shared: Arc<SharedState>,
}

impl HotkeyManager {
    /// Crée le gestionnaire. Renvoie `None` si l'init système échoue.
    pub fn new() -> Option<Self> {
        let manager = GlobalHotKeyManager::new().ok()?;
        Some(Self {
            manager,
            registered: Vec::new(),
            shared: Arc::new(SharedState {
                map: Mutex::new(HashMap::new()),
                pending: Mutex::new(Vec::new()),
            }),
        })
    }

    /// Installe le handler d'événements egui (à appeler une seule fois).
    ///
    /// Le handler est stocké dans un `OnceCell` global : les appels suivants
    /// n'ont aucun effet. Prévoir le flag `hotkey_handler_set` dans l'App.
    pub fn install_handler(&self, ctx: egui::Context) {
        let shared = Arc::clone(&self.shared);
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state == HotKeyState::Pressed {
                if let Ok(map) = shared.map.lock() {
                    if let Some(&action) = map.get(&event.id) {
                        if let Ok(mut p) = shared.pending.lock() {
                            p.push(action);
                        }
                    }
                }
            }
            ctx.request_repaint();
        }));
    }

    /// Réenregistre tous les raccourcis depuis `hk`.
    ///
    /// Renvoie la liste des actions dont l'enregistrement a échoué
    /// (combo invalide ou déjà pris par une autre application).
    pub fn apply(&mut self, hk: &Hotkeys) -> Vec<HotkeyAction> {
        // Desenregistre l'ensemble des raccourcis précédents.
        if !self.registered.is_empty() {
            let _ = self.manager.unregister_all(&self.registered);
            self.registered.clear();
        }
        if let Ok(mut map) = self.shared.map.lock() {
            map.clear();
        }

        let mut failed = Vec::new();
        for (action, combo) in [
            (HotkeyAction::ReviewCurrent, &hk.review_current),
            (HotkeyAction::ReviewPrevious, &hk.review_previous),
            (HotkeyAction::Next, &hk.next),
            (HotkeyAction::Pause, &hk.pause),
        ] {
            match HotKey::from_str(combo) {
                Ok(key) => {
                    if self.manager.register(key).is_ok() {
                        self.registered.push(key);
                        if let Ok(mut map) = self.shared.map.lock() {
                            map.insert(key.id(), action);
                        }
                    } else {
                        failed.push(action);
                    }
                }
                Err(_) => failed.push(action),
            }
        }
        failed
    }

    /// Draine les actions en attente et les renvoie.
    pub fn poll(&self) -> Vec<HotkeyAction> {
        if let Ok(mut pending) = self.shared.pending.lock() {
            std::mem::take(&mut *pending)
        } else {
            Vec::new()
        }
    }
}
