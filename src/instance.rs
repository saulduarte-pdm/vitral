//! Garde mono-instance et reveil de l'instance existante.
//!
//! Empeche deux instances simultanees, qui dupliqueraient l'icone tray et
//! entreraient en conflit sur les raccourcis globaux. Au second lancement, on
//! signale a la premiere instance d'afficher sa fenetre, puis on sort.
//!
//! Mecanique : un mutex nomme detecte la coexistence ; un event nomme auto-reset
//! sert de signal. Comme pour le menu tray, le reveil de la boucle eframe passe
//! par un thread tiers qui appelle `ctx.request_repaint()` (un appel depuis le
//! fil principal en attente ne reveillerait pas winit).

use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
    INFINITE,
};

/// Mutex nomme : portee `Local\` = session/utilisateur (app HKCU, sans privilege).
const MUTEX_NAME: PCWSTR = w!("Local\\Vitral_SingleInstance");
/// Event nomme de reveil (auto-reset).
const EVENT_NAME: PCWSTR = w!("Local\\Vitral_Show");

/// Resultat de la tentative d'acquisition de l'unicite.
pub enum InstanceState {
    /// Premiere instance : detient le mutex (et l'event si disponible).
    Primary(Primary),
    /// Une instance tourne deja (signalee) : l'appelant doit sortir.
    AlreadyRunning,
}

/// Drapeau partage entre le thread waker et le fil egui.
struct Shared {
    show_requested: Mutex<bool>,
}

/// Premiere instance : conserve les handles vivants tout le process et expose le
/// reveil de la fenetre.
pub struct Primary {
    mutex: HANDLE,
    /// `None` si la creation de l'event a echoue (reveil indisponible, mais
    /// l'unicite reste assuree).
    event: Option<HANDLE>,
    shared: Arc<Shared>,
}

impl Primary {
    /// Lance le thread waker : dort sur l'event, reveille la boucle eframe en
    /// cross-thread quand une seconde instance le signale. Sans effet si l'event
    /// n'a pas pu etre cree.
    ///
    /// Note : tant que ce thread n'est pas demarre (entre `acquire()` dans
    /// `main()` et le premier `update()`), un signal d'une seconde instance est
    /// consomme par l'event auto-reset sans personne en attente, donc perdu. La
    /// fenetre temporelle est negligeable (demarrage seul).
    pub fn install_waker(&self, ctx: egui::Context) {
        // HANDLE n'est pas Send : on transporte la valeur brute (isize) et on
        // reconstruit le handle dans le thread. Le thread est detache ; a l'arret
        // du process, Drop peut fermer l'event pendant qu'il attend (voir SAFETY).
        let Some(event) = self.event else {
            return;
        };
        let event_raw = event.0 as isize;
        let shared = Arc::clone(&self.shared);
        std::thread::spawn(move || {
            let event = HANDLE(event_raw as *mut c_void);
            loop {
                // SAFETY: WaitForSingleObject valide le handle cote noyau ; l'appel
                // reste sain meme si Drop a ferme l'event entre-temps (il retourne
                // alors WAIT_FAILED, et la boucle sort via le `break` ci-dessous).
                let r = unsafe { WaitForSingleObject(event, INFINITE) };
                if r != WAIT_OBJECT_0 {
                    break; // event ferme (arret du process) ou erreur.
                }
                if let Ok(mut g) = shared.show_requested.lock() {
                    *g = true;
                }
                ctx.request_repaint();
            }
        });
    }

    /// Renvoie true si un affichage a ete demande depuis le dernier appel, et
    /// remet le drapeau a zero.
    pub fn take_show_request(&self) -> bool {
        match self.shared.show_requested.lock() {
            Ok(mut g) => std::mem::replace(&mut *g, false),
            Err(_) => false,
        }
    }
}

impl Drop for Primary {
    fn drop(&mut self) {
        // SAFETY: handles crees par Create*W, fermes une seule fois ici.
        unsafe {
            if let Some(ev) = self.event {
                let _ = CloseHandle(ev);
            }
            let _ = CloseHandle(self.mutex);
        }
    }
}

/// Tente d'etre l'instance unique. Si une instance tourne deja, la signale
/// (affichage de sa fenetre) et renvoie `AlreadyRunning` ; l'appelant doit alors
/// sortir sans rien initialiser d'autre.
pub fn acquire() -> InstanceState {
    // Bloc unsafe restreint aux seuls appels Win32 ; la construction du Primary
    // (pur Rust) est faite en dehors.
    let (mutex, event) = unsafe {
        // SAFETY: noms d'objets valides ; les handles renvoyes sont confies a
        // Primary (et fermes par son Drop) ou fermes ici dans les chemins de
        // sortie anticipee.

        // CreateMutexW renvoie un handle meme si le mutex existe deja ; c'est
        // GetLastError qui distingue le cas "deja cree".
        let mutex = match CreateMutexW(None, false, MUTEX_NAME) {
            Ok(h) => h,
            // Par prudence, un echec de creation est traite comme "deja la" :
            // on n'ouvre pas une seconde interface.
            Err(_) => return InstanceState::AlreadyRunning,
        };

        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Une instance tourne deja : la reveiller puis sortir.
            if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, EVENT_NAME) {
                let _ = SetEvent(ev);
                let _ = CloseHandle(ev);
            }
            let _ = CloseHandle(mutex);
            return InstanceState::AlreadyRunning;
        }

        // Premiere instance : creer l'event auto-reset (manual_reset=false,
        // initial_state=false). En cas d'echec, on reste l'instance unique mais
        // sans reveil (event = None).
        let event = CreateEventW(None, false, false, EVENT_NAME).ok();
        (mutex, event)
    };

    InstanceState::Primary(Primary {
        mutex,
        event,
        shared: Arc::new(Shared {
            show_requested: Mutex::new(false),
        }),
    })
}

#[cfg(test)]
impl Primary {
    /// Handles anonymes (aucun nom Win32) : ne peut jamais entrer en
    /// collision avec le mutex nomme global `Local\Vitral_SingleInstance`
    /// utilise par une instance reelle de l'application en cours
    /// d'execution. Reserve aux tests qui doivent construire un `App`
    /// (voir `app_update::tests_support::fixture_test`).
    pub(crate) fn dummy_pour_tests() -> Self {
        // SAFETY : CreateMutexW avec nom = PCWSTR::null() cree un objet
        // prive au process, sans risque de collision inter-process.
        let mutex = unsafe { CreateMutexW(None, false, windows::core::PCWSTR::null()) }
            .expect("mutex anonyme de test");
        Self {
            mutex,
            event: None,
            shared: Arc::new(Shared {
                show_requested: Mutex::new(false),
            }),
        }
    }
}
