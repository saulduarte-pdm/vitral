//! Etapes de bookkeeping fenetre : resolution du HWND, autoplay, handlers,
//! reveil d'instance, fermeture/minimisation, capture de touche.

use crate::app_interface::ModeFenetre;
use crate::diag;
use crate::hotkeys;
use crate::App;

pub(in crate::app_update) fn resoudre_hwnd(app: &mut App, frame: &mut eframe::Frame) {
    // Resolution du HWND Win32, une seule fois : degrade silencieusement
    // (reste a None) si le backend ne fournit pas de RawWindowHandle::Win32
    // (voir App::hwnd). Des que connu, applique l'etat masque/visible
    // courant : au demarrage --tray la fenetre nait masquee sans passer
    // par hide_to_tray, il faut donc appliquer le style ici.
    if app.interface.hwnd.is_none() {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(handle) = frame.window_handle() {
            if let RawWindowHandle::Win32(h) = handle.as_raw() {
                let hwnd_raw = h.hwnd.get();
                app.interface.hwnd = Some(hwnd_raw);
                crate::window::appliquer_ex_style_masquage(hwnd_raw, app.interface.hidden);
            }
        }
    }
}

pub(in crate::app_update) fn autoplay(app: &mut App) {
    // Auto-play au lancement : consomme le drapeau une seule fois, a la
    // premiere frame, en repliquant exactement l'action du bouton
    // Demarrer/Arreter (voir ui_panneau_bas).
    if app.rotation.wants_autoplay {
        app.rotation.wants_autoplay = false;
        app.rotation.running = true;
        diag::log("running=true cause=autoplay");
        super::bascule::executer_bascule(app, true);
    }
}

pub(in crate::app_update) fn installer_handlers(app: &mut App, ctx: &egui::Context) {
    // Installe les handlers une seule fois (OnceCell interne).
    // NB : fontes et style sont installes dans la closure de run_native,
    // avant la premiere frame (voir main).
    if !app.interface.hotkey_handler_set {
        if let Some(mgr) = app.interface.hotkeys.as_ref() {
            mgr.install_handler(ctx.clone());
        }
        if let Some(t) = app.interface.tray.as_ref() {
            t.install_handler(ctx.clone());
        }
        app.interface.instance.install_waker(ctx.clone());
        app.interface.veille.install(ctx.clone());
        app.acp.installer_waker(ctx.clone());
        app.interface.hotkey_handler_set = true;
    }
}

pub(in crate::app_update) fn reveil_instance(app: &mut App, ctx: &egui::Context) {
    // Reveil demande par une seconde instance : ramener la fenetre.
    if app.interface.instance.take_show_request() {
        app.show_from_tray(ctx);
    }
}

pub(in crate::app_update) fn fermeture_minimisation(app: &mut App, ctx: &egui::Context) {
    // Fermeture (X) ou minimisation -> masquer dans le tray (sauf si on quitte).
    if ctx.input(|i| i.viewport().close_requested()) && !app.interface.quitting {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        app.hide_to_tray(ctx);
    }
    if !app.interface.hidden && ctx.input(|i| i.viewport().minimized == Some(true)) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        app.hide_to_tray(ctx);
    }
}

pub(in crate::app_update) fn capture_touche(app: &mut App, ctx: &egui::Context) {
    // Capture de touche : la combinaison est lue TELLE QU'ELLE EST FRAPPEE.
    // Les modificateurs viennent de l'evenement egui, la touche Windows de
    // l'etat clavier Win32 (egui ne la remonte pas). Echap annule sans rien
    // ecrire ; une touche sans code connu laisse la capture ouverte.
    if app.interface.capturing.is_none() {
        return;
    }
    let win = hotkeys::touche_win_enfoncee();
    let issue = ctx.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => match hotkeys::issue_frappe(*key, modifiers, win) {
                hotkeys::IssueCapture::Ignoree => None,
                autre => Some(autre),
            },
            _ => None,
        })
    });
    let combo = match issue {
        Some(hotkeys::IssueCapture::Validee(combo)) => combo,
        Some(hotkeys::IssueCapture::Annulee) => {
            app.interface.capturing = None;
            return;
        }
        _ => return,
    };
    if let Some(action) = app.interface.capturing.take() {
        match action {
            hotkeys::HotkeyAction::ReviewCurrent => {
                app.config.hotkeys.review_current = combo;
            }
            hotkeys::HotkeyAction::ReviewPrevious => {
                app.config.hotkeys.review_previous = combo;
            }
            hotkeys::HotkeyAction::Next => {
                app.config.hotkeys.next = combo;
            }
            hotkeys::HotkeyAction::Previous => {
                app.config.hotkeys.previous = combo;
            }
            hotkeys::HotkeyAction::Pause => {
                app.config.hotkeys.pause = combo;
            }
            hotkeys::HotkeyAction::ToggleWindow => {
                app.config.hotkeys.window = combo;
            }
            hotkeys::HotkeyAction::Favorite => {
                app.config.hotkeys.favorite = combo;
            }
            hotkeys::HotkeyAction::Ban => {
                app.config.hotkeys.ban = combo;
            }
        }
        app.reapply_hotkeys();
    }
}

impl crate::App {
    /// Surface actuellement affichee, pour la memoriser au masquage.
    pub(crate) fn mode_fenetre_courant(&self) -> ModeFenetre {
        ModeFenetre {
            compact: self.config.compact,
            parametres: self
                .interface
                .show_settings
                .then_some(self.interface.onglet_parametres),
        }
    }

    /// Repose la fenetre sur `mode`. Ne persiste rien : le masquage et le
    /// reveil ne sont pas des actions de configuration (disque silencieux).
    pub(crate) fn appliquer_mode_fenetre(&mut self, mode: ModeFenetre) {
        self.config.compact = mode.compact;
        match mode.parametres {
            Some(onglet) => {
                self.interface.show_settings = true;
                self.interface.onglet_parametres = onglet;
            }
            None => self.interface.show_settings = false,
        }
    }

    /// Ouvre la page Parametres (remplace les panneaux habituels).
    pub(crate) fn action_ouvrir_parametres(&mut self) {
        self.interface.ouvrir_parametres();
    }

    /// Ferme Parametres et retourne a la console.
    pub(crate) fn action_fermer_parametres(&mut self) {
        self.interface.show_settings = false;
    }
}
