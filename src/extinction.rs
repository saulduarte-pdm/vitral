//! Fermeture propre de vitral a l'extinction, au redemarrage ou a la
//! fermeture de session de Windows (voir
//! docs/archive/specs/2026-07-26-gestion-extinction-windows.md).
//!
//! Le module est coupe en deux parties, meme decoupage que
//! `plein_ecran.rs` / `sonde_plein_ecran.rs` :
//! - `SignalExtinction` (debut du fichier) est un noyau pur base sur des
//!   `AtomicBool`, sans aucun appel Win32 : testable sans environnement
//!   graphique.
//! - `ecouter` (partie basse du fichier) est la seule partie Win32 : elle
//!   cree une fenetre de premier plan jamais affichee pour recevoir
//!   `WM_QUERYENDSESSION`, diffuse aux fenetres de premier niveau (une
//!   fenetre "message-only" HWND_MESSAGE ne le recevrait pas).
//!
//! # Deux threads, un signal partage
//! La fenetre d'ecoute tourne sur son PROPRE thread (elle pompe ses propres
//! messages Windows, independamment de la boucle egui). `SignalExtinction`
//! est le seul canal entre ce thread et le thread UI : le thread d'ecoute
//! POSE la demande d'extinction et ATTEND que le thread UI signale que le
//! nettoyage (ecrans noircis, mpv tue) est termine, avant de repondre a
//! Windows.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetWindowLongPtrW,
    RegisterClassW, SetWindowLongPtrW, TranslateMessage, CREATESTRUCTW, GWLP_USERDATA, MSG,
    WM_ENDSESSION, WM_NCCREATE, WM_QUERYENDSESSION, WNDCLASSW, WS_OVERLAPPED,
};

/// Signal partage entre le thread d'ecoute Win32 (`ecouter`) et le thread UI
/// (boucle `update` d'egui, voir `app_update.rs`).
///
/// Trois etats independants :
/// - `demandee` : le thread d'ecoute a recu `WM_QUERYENDSESSION` avec
///   l'option active et demande au thread UI de nettoyer.
/// - `nettoyage_termine` : le thread UI a fini son nettoyage (ecrans noirs,
///   mpv tue) et autorise le thread d'ecoute a repondre a Windows.
/// - `option_active` : reflet de `Config::fermer_avec_windows`. Le thread
///   d'ecoute ne peut pas lire `Config` directement (elle vit sur le thread
///   UI, protegee par aucun verrou) ; c'est donc `App` qui pousse la valeur
///   ici a la construction et a chaque changement dans les Parametres.
pub struct SignalExtinction {
    demandee: AtomicBool,
    nettoyage_termine: AtomicBool,
    option_active: AtomicBool,
}

impl SignalExtinction {
    /// Cree un signal a l'etat initial : rien demande, rien termine, option
    /// active par defaut (reflete `default_fermer_avec_windows` avant que
    /// `App::new` n'appelle `definir_option` avec la vraie valeur de config).
    pub fn new() -> Self {
        Self {
            demandee: AtomicBool::new(false),
            nettoyage_termine: AtomicBool::new(false),
            option_active: AtomicBool::new(true),
        }
    }

    /// Pose la demande d'extinction. Idempotent : un second appel est sans
    /// effet observable.
    pub fn demander(&self) {
        self.demandee.store(true, Ordering::SeqCst);
    }

    /// Vrai si une extinction a ete demandee (et pas encore consommee par le
    /// thread UI, voir `app_update.rs`).
    pub fn est_demandee(&self) -> bool {
        self.demandee.load(Ordering::SeqCst)
    }

    /// Signale que le nettoyage (ecrans noircis, mpv tue) est termine.
    /// Idempotent : un second appel est sans effet observable.
    pub fn signaler_nettoyage_termine(&self) {
        self.nettoyage_termine.store(true, Ordering::SeqCst);
    }

    /// Attend que `signaler_nettoyage_termine` ait ete appele, jusqu'a
    /// `delai_max`. Rend `true` si le nettoyage a ete signale, `false` si le
    /// delai a expire sans signal.
    ///
    /// Attente par petits sommeils (pas d'attente active) : cette fonction
    /// tourne sur le thread d'ecoute Win32, en reponse a
    /// `WM_QUERYENDSESSION`, PENDANT que Windows attend une reponse. Un
    /// `delai_max` est indispensable : si le thread UI est bloque (deadlock,
    /// travail long) le nettoyage ne sera jamais signale, et sans plafond
    /// vitral retarderait indefiniment l'extinction demandee par
    /// l'utilisateur -- au lieu de cela, la fonction rend `false` au bout du
    /// delai et l'appelant repond quand meme TRUE a Windows (voir
    /// `extinction_wndproc`), pour ne jamais bloquer l'extinction.
    pub fn attendre_nettoyage(&self, delai_max: Duration) -> bool {
        let debut = Instant::now();
        loop {
            if self.nettoyage_termine.load(Ordering::SeqCst) {
                return true;
            }
            if debut.elapsed() >= delai_max {
                return false;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Reflete l'etat de `Config::fermer_avec_windows` dans le signal
    /// partage (voir doc du champ `option_active`).
    pub fn definir_option(&self, actif: bool) {
        self.option_active.store(actif, Ordering::SeqCst);
    }

    /// Vrai si l'extinction propre doit etre geree (sinon `Decision A` :
    /// laisser Windows proceder sans aucun nettoyage).
    pub fn option_active(&self) -> bool {
        self.option_active.load(Ordering::SeqCst)
    }
}

impl Default for SignalExtinction {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------
// Partie Win32 : ecoute de WM_QUERYENDSESSION / WM_ENDSESSION.
//
// Non testable unitairement (fenetre reelle, message systeme, contexte
// egui) : aucun test factice n'est ajoute ici, voir le rapport du lot.
// ---------------------------------------------------------------------

/// Nom de classe unique pour la fenetre d'ecoute (jamais affichee).
const CLASSE_EXTINCTION: PCWSTR = w!("vitral_extinction_listener");

/// Delai maximum accorde au nettoyage (noircir les ecrans, tuer mpv) avant
/// de repondre a Windows.
///
/// Windows n'attend pas indefiniment qu'une application traite
/// `WM_QUERYENDSESSION` : au-dela d'un delai qui varie selon les versions
/// (de l'ordre de quelques secondes), il peut afficher "cette application
/// empeche l'arret" et proposer de la forcer, voire la terminer lui-meme.
/// Le nettoyage de vitral est court (poser du noir sur chaque ecran, tuer
/// les process mpv) : 3 secondes laisse une marge tres confortable pour ce
/// travail tout en restant nettement sous les delais habituels de Windows,
/// de sorte que meme un nettoyage anormalement lent ne bloque jamais
/// l'extinction que l'utilisateur a demandee.
const DELAI_MAX_NETTOYAGE: Duration = Duration::from_secs(3);

/// Etat passe a la fenetre d'ecoute a sa creation, recupere dans la
/// procedure de fenetre via `GWLP_USERDATA` (motif classique Win32 : le
/// pointeur est transmis en `lpCreateParams` de `CreateWindowExW`, range
/// dans `GWLP_USERDATA` au premier message `WM_NCCREATE`, puis relu a
/// chaque message suivant). Choisi plutot qu'une variable statique dediee
/// car une seule fenetre d'ecoute existe par processus et ce motif evite
/// tout etat global supplementaire.
struct EtatFenetre {
    signal: Arc<SignalExtinction>,
    ctx: egui::Context,
}

/// Procedure de la fenetre d'ecoute. Traite `WM_QUERYENDSESSION` et
/// `WM_ENDSESSION`, delegue tout le reste a `DefWindowProcW`.
unsafe extern "system" fn extinction_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCCREATE => {
            // lparam pointe vers CREATESTRUCTW, dont lpCreateParams porte le
            // pointeur EtatFenetre passe a CreateWindowExW ci-dessous.
            let cs = lparam.0 as *const CREATESTRUCTW;
            if !cs.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as isize);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_QUERYENDSESSION => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const EtatFenetre;
            if ptr.is_null() {
                // Etat introuvable (ne devrait pas arriver, WM_NCCREATE est
                // toujours livre avant tout autre message) : ne pas bloquer
                // l'extinction demandee par l'utilisateur.
                return LRESULT(1);
            }
            let etat = &*ptr;
            if !etat.signal.option_active() {
                // Decision A : option decochee = comportement inchange, on
                // laisse Windows proceder sans nettoyage.
                crate::diag::log(
                    "extinction: WM_QUERYENDSESSION recu, option inactive, aucun nettoyage",
                );
                return LRESULT(1);
            }
            etat.signal.demander();
            // Reveille la boucle egui : sans ce reveil, le thread UI peut
            // dormir (request_repaint_after) et ne jamais executer la frame
            // qui declenche action_quitter.
            etat.ctx.request_repaint();
            if etat.signal.attendre_nettoyage(DELAI_MAX_NETTOYAGE) {
                crate::diag::log(
                    "extinction: WM_QUERYENDSESSION, nettoyage termine avant reponse a Windows",
                );
            } else {
                crate::diag::log(
                    "extinction: WM_QUERYENDSESSION, delai de nettoyage expire, extinction non bloquee",
                );
            }
            // TRUE dans tous les cas : on ne bloque jamais l'extinction que
            // l'utilisateur a demandee, que le nettoyage ait abouti ou non.
            LRESULT(1)
        }
        WM_ENDSESSION => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Demarre le thread d'ecoute de `WM_QUERYENDSESSION` / `WM_ENDSESSION`.
///
/// A appeler une seule fois, des que le contexte egui est disponible (voir
/// la fabrique de `run_native` dans `main.rs`). Le thread enregistre une
/// classe de fenetre dediee, cree une fenetre de PREMIER NIVEAU jamais
/// affichee (une fenetre "message-only" HWND_MESSAGE ne recevrait pas les
/// diffusions de WM_QUERYENDSESSION), puis pompe ses messages indefiniment.
///
/// Aucun `unwrap` sur un appel Win32 : tout echec est journalise via
/// `crate::diag::log` et le thread se termine sans paniquer, vitral
/// continuant a fonctionner normalement (seule l'extinction propre n'est
/// alors plus geree, comme si l'option etait decochee).
pub fn ecouter(signal: Arc<SignalExtinction>, ctx: egui::Context) {
    let resultat = std::thread::Builder::new()
        .name("vitral-extinction".to_string())
        .spawn(move || ecouter_boucle(signal, ctx));
    if let Err(e) = resultat {
        crate::diag::log(&format!(
            "extinction: impossible de demarrer le thread d'ecoute: {e}"
        ));
    }
}

/// Corps du thread d'ecoute : enregistrement de la classe, creation de la
/// fenetre, boucle de messages. Ne panique jamais (voir `ecouter`).
fn ecouter_boucle(signal: Arc<SignalExtinction>, ctx: egui::Context) {
    unsafe {
        // Classe fenetre minimale : pas de fond, pas de curseur specifique,
        // la fenetre n'etant jamais peinte ni affichee.
        let wc = WNDCLASSW {
            lpfnWndProc: Some(extinction_wndproc),
            lpszClassName: CLASSE_EXTINCTION,
            ..Default::default()
        };
        let atom = RegisterClassW(&wc);
        if atom == 0 {
            let err = windows::core::Error::from_win32();
            // 0x80070582 = ERROR_CLASS_ALREADY_EXISTS : acceptable (meme
            // tolerance que workerw::create_host), on continue.
            if err.code().0 != 0x80070582u32 as i32 {
                crate::diag::log(&format!("extinction: RegisterClassW a echoue: {err}"));
                return;
            }
        }

        // Etat transmis via lpCreateParams, recupere en GWLP_USERDATA des
        // WM_NCCREATE (voir extinction_wndproc). Fuite volontaire : la
        // fenetre et son etat vivent jusqu'a la fin du processus, il n'y a
        // rien a liberer avant.
        let etat = Box::new(EtatFenetre { signal, ctx });
        let etat_ptr = Box::into_raw(etat);

        let cree = CreateWindowExW(
            Default::default(),
            CLASSE_EXTINCTION,
            PCWSTR::null(),
            // Fenetre de premier niveau (parent = None) jamais affichee :
            // WS_OVERLAPPED sans WS_VISIBLE, aucun ShowWindow. Necessaire
            // pour recevoir WM_QUERYENDSESSION, diffuse aux fenetres de
            // premier niveau (une fenetre HWND_MESSAGE ne le recevrait pas).
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            Some(etat_ptr as *const core::ffi::c_void),
        );
        let hwnd = match cree {
            Ok(h) => h,
            Err(e) => {
                crate::diag::log(&format!("extinction: CreateWindowExW a echoue: {e}"));
                drop(Box::from_raw(etat_ptr));
                return;
            }
        };
        let _ = hwnd;

        // Boucle de messages standard : GetMessageW bloque (sans consommer
        // de CPU) jusqu'au message suivant ; renvoie 0 pour WM_QUIT, -1 en
        // cas d'erreur (fenetre invalide notamment).
        let mut msg = MSG::default();
        loop {
            let res = GetMessageW(&mut msg, None, 0, 0);
            if res.0 <= 0 {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attendre_nettoyage_rend_faux_au_bout_du_delai_sans_signal() {
        let signal = SignalExtinction::new();
        assert!(!signal.attendre_nettoyage(Duration::from_millis(30)));
    }

    #[test]
    fn attendre_nettoyage_rend_vrai_quand_un_autre_thread_signale_pendant_l_attente() {
        let signal = std::sync::Arc::new(SignalExtinction::new());
        let autre = std::sync::Arc::clone(&signal);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(10));
            autre.signaler_nettoyage_termine();
        });
        assert!(signal.attendre_nettoyage(Duration::from_millis(200)));
    }

    #[test]
    fn est_demandee_faux_au_depart_puis_vrai_apres_demander() {
        let signal = SignalExtinction::new();
        assert!(!signal.est_demandee());
        signal.demander();
        assert!(signal.est_demandee());
    }

    #[test]
    fn demander_est_idempotent() {
        let signal = SignalExtinction::new();
        signal.demander();
        signal.demander();
        assert!(signal.est_demandee());
    }

    #[test]
    fn signaler_nettoyage_termine_est_idempotent() {
        let signal = SignalExtinction::new();
        signal.signaler_nettoyage_termine();
        signal.signaler_nettoyage_termine();
        assert!(signal.attendre_nettoyage(Duration::from_millis(30)));
    }

    #[test]
    fn option_par_defaut_puis_apres_definir_option() {
        let signal = SignalExtinction::new();
        assert!(signal.option_active());
        signal.definir_option(false);
        assert!(!signal.option_active());
        signal.definir_option(true);
        assert!(signal.option_active());
    }
}
