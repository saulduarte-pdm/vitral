//! Raccourcis clavier globaux (global-hotkey 0.11). Event-driven : aucun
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
    /// Revient au lot précédent.
    Previous,
    /// Bascule pause/reprise de la rotation.
    Pause,
    /// Affiche ou masque la fenêtre (aller-retour avec le tray).
    ToggleWindow,
    /// Bascule le favori du fond sous le curseur.
    Favorite,
    /// Bannit ou débannit le fond sous le curseur.
    Ban,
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
            (HotkeyAction::Previous, &hk.previous),
            (HotkeyAction::Pause, &hk.pause),
            (HotkeyAction::ToggleWindow, &hk.window),
            (HotkeyAction::Favorite, &hk.favorite),
            (HotkeyAction::Ban, &hk.ban),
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

/// Issue d'une frappe clavier pendant la capture d'un raccourci.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueCapture {
    /// Touche sans code physique connu (modificateur seul, touche systeme) :
    /// la capture reste ouverte.
    Ignoree,
    /// Echap : la capture s'arrete sans rien ecrire dans la config.
    Annulee,
    /// Combinaison complete, prete a etre enregistree.
    Validee(String),
}

/// Decide du sort d'une frappe pendant une capture. `win` porte l'etat de la
/// touche Windows : egui 0.29 ne la remonte pas dans `Modifiers` (aucun champ
/// `super` ; `command` vaut `ctrl` hors macOS) et `egui::Key` n'a aucune
/// variante modificatrice. Voir `touche_win_enfoncee`.
pub fn issue_frappe(key: egui::Key, modifiers: &egui::Modifiers, win: bool) -> IssueCapture {
    if key == egui::Key::Escape {
        return IssueCapture::Annulee;
    }
    match egui_key_to_code(key) {
        Some(code) => IssueCapture::Validee(build_combo_str(
            modifiers.ctrl,
            modifiers.alt,
            modifiers.shift,
            win,
            code,
        )),
        None => IssueCapture::Ignoree,
    }
}

/// Etat instantane de la touche Windows gauche ou droite, lu directement dans
/// l'etat clavier Win32 : c'est la seule voie, egui ne l'expose pas.
#[cfg(windows)]
pub fn touche_win_enfoncee() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LWIN, VK_RWIN};
    // Bit de poids fort = touche actuellement enfoncee.
    let enfoncee = |vk: u16| unsafe { (GetAsyncKeyState(vk as i32) as u16) & 0x8000 != 0 };
    enfoncee(VK_LWIN.0) || enfoncee(VK_RWIN.0)
}

/// Repli hors Windows : aucune touche Windows a lire.
#[cfg(not(windows))]
pub fn touche_win_enfoncee() -> bool {
    false
}

/// Convertit une touche egui en code physique global-hotkey ("KeyV", "Space", etc.).
/// Renvoie None pour les touches non prises en charge (modificateurs, touches systeme, etc.).
pub fn egui_key_to_code(key: egui::Key) -> Option<&'static str> {
    use egui::Key::*;
    match key {
        A => Some("KeyA"),
        B => Some("KeyB"),
        C => Some("KeyC"),
        D => Some("KeyD"),
        E => Some("KeyE"),
        F => Some("KeyF"),
        G => Some("KeyG"),
        H => Some("KeyH"),
        I => Some("KeyI"),
        J => Some("KeyJ"),
        K => Some("KeyK"),
        L => Some("KeyL"),
        M => Some("KeyM"),
        N => Some("KeyN"),
        O => Some("KeyO"),
        P => Some("KeyP"),
        Q => Some("KeyQ"),
        R => Some("KeyR"),
        S => Some("KeyS"),
        T => Some("KeyT"),
        U => Some("KeyU"),
        V => Some("KeyV"),
        W => Some("KeyW"),
        X => Some("KeyX"),
        Y => Some("KeyY"),
        Z => Some("KeyZ"),
        Num0 => Some("Digit0"),
        Num1 => Some("Digit1"),
        Num2 => Some("Digit2"),
        Num3 => Some("Digit3"),
        Num4 => Some("Digit4"),
        Num5 => Some("Digit5"),
        Num6 => Some("Digit6"),
        Num7 => Some("Digit7"),
        Num8 => Some("Digit8"),
        Num9 => Some("Digit9"),
        Space => Some("Space"),
        ArrowDown => Some("ArrowDown"),
        ArrowLeft => Some("ArrowLeft"),
        ArrowRight => Some("ArrowRight"),
        ArrowUp => Some("ArrowUp"),
        _ => None,
    }
}

/// Formate un combo de raccourci pour l'affichage (notation technique -> lisible).
/// "super+shift+KeyV" -> "Win+Maj+V", "super+shift+Space" -> "Win+Maj+Espace".
pub fn display_combo(combo: &str) -> String {
    combo
        .split('+')
        .map(|p| match p {
            "super" => "Win".to_string(),
            "shift" => "Maj".to_string(),
            "control" => "Ctrl".to_string(),
            "alt" => "Alt".to_string(),
            "Space" => "Espace".to_string(),
            "Enter" => "Entree".to_string(),
            "Escape" => "Echap".to_string(),
            "Backspace" => "Retarr".to_string(),
            "Delete" => "Suppr".to_string(),
            "Tab" => "Tab".to_string(),
            "ArrowUp" => "Haut".to_string(),
            "ArrowDown" => "Bas".to_string(),
            "ArrowLeft" => "Gauche".to_string(),
            "ArrowRight" => "Droite".to_string(),
            other => other
                .strip_prefix("Key")
                .or_else(|| other.strip_prefix("Digit"))
                .unwrap_or(other)
                .to_string(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Construit la chaine combo global-hotkey a partir des modificateurs et du code.
/// Ordre des modificateurs : super (Win), shift, control, alt.
pub fn build_combo_str(ctrl: bool, alt: bool, shift: bool, win: bool, code: &str) -> String {
    let mut s = String::new();
    if win {
        s.push_str("super+");
    }
    if shift {
        s.push_str("shift+");
    }
    if ctrl {
        s.push_str("control+");
    }
    if alt {
        s.push_str("alt+");
    }
    s.push_str(code);
    s
}

#[cfg(test)]
mod hotkey_ui_tests {
    use super::{build_combo_str, display_combo, egui_key_to_code, issue_frappe, IssueCapture};

    #[test]
    fn mappe_lettres_et_espace() {
        assert_eq!(egui_key_to_code(egui::Key::V), Some("KeyV"));
        assert_eq!(egui_key_to_code(egui::Key::Space), Some("Space"));
    }

    #[test]
    fn mappe_chiffres() {
        assert_eq!(egui_key_to_code(egui::Key::Num0), Some("Digit0"));
        assert_eq!(egui_key_to_code(egui::Key::Num9), Some("Digit9"));
    }

    #[test]
    fn mappe_fleches() {
        assert_eq!(egui_key_to_code(egui::Key::ArrowUp), Some("ArrowUp"));
        assert_eq!(egui_key_to_code(egui::Key::ArrowDown), Some("ArrowDown"));
    }

    #[test]
    fn build_combo_super_shift() {
        assert_eq!(
            build_combo_str(false, false, true, true, "KeyV"),
            "super+shift+KeyV"
        );
    }

    #[test]
    fn build_combo_ctrl_alt() {
        assert_eq!(
            build_combo_str(true, true, false, false, "KeyN"),
            "control+alt+KeyN"
        );
    }

    #[test]
    fn display_combo_super_shift_key() {
        assert_eq!(display_combo("super+shift+KeyV"), "Win+Maj+V");
    }

    /// Modificateurs reels -> combo, sans passer par des cases a cocher.
    #[test]
    fn issue_frappe_construit_le_combo_frappe() {
        let mods = |ctrl, alt, shift| egui::Modifiers {
            alt,
            ctrl,
            shift,
            mac_cmd: false,
            command: ctrl,
        };
        let cas: [(egui::Modifiers, bool, egui::Key, &str); 4] = [
            (mods(false, false, false), false, egui::Key::X, "KeyX"),
            (
                mods(true, false, false),
                false,
                egui::Key::Z,
                "control+KeyZ",
            ),
            (
                mods(true, true, false),
                false,
                egui::Key::X,
                "control+alt+KeyX",
            ),
            (
                mods(false, false, true),
                true,
                egui::Key::V,
                "super+shift+KeyV",
            ),
        ];
        for (m, win, key, attendu) in cas {
            assert_eq!(
                issue_frappe(key, &m, win),
                IssueCapture::Validee(attendu.to_string()),
                "combo attendu pour {key:?} (win={win})"
            );
        }
    }

    /// Une touche sans code physique connu laisse la capture ouverte. egui n'a
    /// aucune variante de `Key` pour Ctrl / Alt / Maj / Win : les modificateurs
    /// seuls n'emettent donc jamais d'evenement terminant la capture.
    #[test]
    fn issue_frappe_ignore_les_touches_non_mappees() {
        let m = egui::Modifiers::default();
        assert_eq!(
            issue_frappe(egui::Key::F1, &m, false),
            IssueCapture::Ignoree
        );
        assert_eq!(
            issue_frappe(egui::Key::Tab, &m, false),
            IssueCapture::Ignoree
        );
    }

    /// Echap annule : aucune combinaison produite, l'appelant laisse la config
    /// inchangee.
    #[test]
    fn issue_frappe_echap_annule() {
        let m = egui::Modifiers::default();
        assert_eq!(
            issue_frappe(egui::Key::Escape, &m, false),
            IssueCapture::Annulee
        );
    }

    #[test]
    fn display_combo_espace() {
        assert_eq!(display_combo("super+shift+Space"), "Win+Maj+Espace");
    }
}
