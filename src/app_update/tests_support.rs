//! Infrastructure de test du cycle `app_update` : trace thread-locale de
//! l'ordre reel des six etapes nommees, et construction d'une `App` minimale
//! pour le test d'ordre (`tests_ordre_cycle` dans `mod.rs`).
//!
//! Module entierement `#[cfg(test)]` (voir la declaration dans `mod.rs`) :
//! absent du binaire release, n'ajoute donc rien au compte de lignes de
//! production de `app_update`.

use std::cell::RefCell;
use std::collections::HashSet;
use std::time::Instant;

use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

use crate::app_historique::HistoriqueState;
use crate::app_interface::InterfaceState;
use crate::app_media_state::MediaState;
use crate::app_profils::ProfilsState;
use crate::app_review::ReviewState;
use crate::app_rotation::RotationState;
use crate::{config::Config, extinction, i18n, instance, mpv_integrite, plein_ecran, state, App};

thread_local! {
    static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// Remet la trace a zero. A appeler en tete de chaque test qui l'utilise.
pub(in crate::app_update) fn reset_trace() {
    TRACE.with(|t| t.borrow_mut().clear());
}

/// Enregistre le passage d'une des six etapes nommees du cycle. Appelee
/// exclusivement par les six hooks #[cfg(test)] en premiere ligne des
/// fonctions de production (extinction, rafraichissement, bascule,
/// minuterie, videos, mise_en_page).
pub(in crate::app_update) fn trace_etape(nom: &'static str) {
    TRACE.with(|t| t.borrow_mut().push(nom));
}

/// Lit la trace accumulee, pour l'assertion finale du test d'ordre.
pub(in crate::app_update) fn lire_trace() -> Vec<&'static str> {
    TRACE.with(|t| t.borrow().clone())
}

/// App minimal pour les tests d'ordre du cycle : pas de fenetre, pas de
/// tray, pas de raccourcis, pas de video, chemins temporaires uniques par
/// test (jamais config.json/state.json de l'utilisateur).
///
/// Visibilite `pub(crate)` (et non plus limitee a `app_update`) : reutilisee
/// telle quelle par les tests de `app_media` (lot P1-5) qui exercent
/// `apply_media_on`/`apply_batch_on` sur une vraie instance COM
/// `IDesktopWallpaper`, exactement comme le fait deja le test d'ordre du
/// cycle ici.
pub(crate) fn fixture_test() -> App {
    static COMPTEUR_FIXTURE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = COMPTEUR_FIXTURE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let suffixe = format!("{}_{}", std::process::id(), n);
    let dossier_temp = std::env::temp_dir();

    // COM en STA : chaque thread de test du harness `cargo test` est
    // distinct du thread `main` qui l'initialise habituellement (voir
    // `main()`). CoInitializeEx est idempotent par thread (renvoie S_FALSE
    // si deja initialise sur ce thread) ; l'erreur est ignoree
    // volontairement, seul `create_desktop_wallpaper` ci-dessous doit faire
    // echouer le test si COM reste indisponible.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let (dw, monitor_count) = crate::wallpaper::create_desktop_wallpaper()
        .expect("COM IDesktopWallpaper indisponible pour le test d'ordre du cycle");

    App {
        config: Config::default(),
        config_path: dossier_temp.join(format!("vitral_test_config_{suffixe}.json")),
        state: state::State::default(),
        state_path: dossier_temp.join(format!("vitral_test_state_{suffixe}.json")),
        historique_state: HistoriqueState::default(),
        review_state: ReviewState::default(),
        profils_state: ProfilsState::default(),
        rotation: RotationState {
            running: false,
            next_tick: Instant::now(),
            interval_input: String::new(),
            pause_reste: None,
            ecran_noir: false,
            zap_visuel: None,
            pending_bascule: None,
            pending_frames: 0,
            bascule_inerte_jusqu_a: None,
            demarrage_apres_refresh: false,
            refresh_lance_a: None,
            wants_autoplay: false,
            ecrans_plein_ecran: Vec::new(),
            derniere_sonde_plein_ecran: Instant::now() - plein_ecran::CADENCE_SONDE,
            extinction: std::sync::Arc::new(extinction::SignalExtinction::new()),
        },
        media: MediaState {
            dw,
            monitor_count,
            ecrans_actifs: Vec::new(),
            ecrans_actifs_maj: None,
            ecrans_actifs_cle: None,
            playlist: None,
            seen: HashSet::new(),
            unreadable: HashSet::new(),
            folder_images: Vec::new(),
            folder_infos: Vec::new(),
            folder_infos_dirty: false,
            current_batch: Vec::new(),
            previous_batch: Vec::new(),
            refresh_rx: None,
            refresh_generation: 0,
            videos: Vec::new(),
            integrite_mpv: mpv_integrite::nouveau_resultat_partage(),
            integrite_mpv_lancee: false,
            integrite_mpv_journalisee: false,
            mpv_absent: false,
            voies: Default::default(),
        },
        interface: InterfaceState {
            lang: i18n::Lang::Fr,
            coquille: crate::config::Coquille::Legacy,
            status: crate::app_interface::Statut::default(),
            launch_at_startup: false,
            screen_saver_enabled: false,
            filter_input: String::new(),
            confirm_remove_all: false,
            confirm_reset_all: false,
            confirm_historique_memoire: false,
            confirm_effacer_session: false,
            saisie_intervalle: false,
            show_filter: false,
            show_settings: false,
            fontes_toutes_ecritures: false,
            jetons_ouverts: false,
            onglet_parametres: crate::app_interface::OngletParametres::General,
            filtre_etendu: crate::app_interface::FiltreEtendu::Tout,
            quitting: false,
            hidden: true,
            mode_avant_masquage: None,
            wants_tray_anchor: false,
            tray_anchor_frames: 0,
            wants_foreground_apres_tray: false,
            wants_clamp: false,
            clamp_anchor_br: None,
            last_auto_size: None,
            dernier_centre_physique: None,
            bottom_used_h: 0.0,
            central_used_h: 0.0,
            cached_palette: None,
            stitch_tex: None,
            hwnd: None,
            tray: None,
            tray_state_envoye: None,
            tray_lang_envoyee: None,
            tray_ecrans_envoye: None,
            tray_coquille_envoyee: None,
            flyout_tray_ouvert: false,
            flyout_tray_ancre: (0, 0),
            flyout_tray_frames: 0,
            hotkeys: None,
            hotkey_conflicts: Vec::new(),
            hotkey_handler_set: false,
            capturing: None,
            cycle_epuise: false,
            instance: instance::Primary::dummy_pour_tests(),
            veille: crate::screensaver::Host::new(),
        },
        acp: crate::acp::AcpEtat::inactif(),
    }
}

/// Prealable identique a celui applique en production (voir la closure de
/// run_native dans main()) avant la premiere frame egui : les fontes
/// doivent etre installees, faute de quoi la famille "accent" utilisee par
/// les panneaux de mise_en_page ferait paniquer egui.
pub(in crate::app_update) fn preparer_contexte_egui(ctx: &egui::Context, lang: i18n::Lang) {
    crate::ds::install_fonts(ctx, lang);
    crate::ds::apply_style(ctx, crate::ds::Palette::graphite());
    ctx.begin_pass(egui::RawInput::default());
}
