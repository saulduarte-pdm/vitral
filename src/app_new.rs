//! Construction de `App` (`App::new`).
//! Extraite de `main.rs` pour le plafond de 800 lignes de production.

use std::collections::HashSet;
use std::time::Instant;

use crate::app_historique::HistoriqueState;
use crate::app_interface::{InterfaceState, Statut};
use crate::app_media_state::MediaState;
use crate::app_profils::ProfilsState;
use crate::app_review::ReviewState;
use crate::app_rotation::RotationState;
use crate::config::Config;
use crate::i18n::{tr, TrKey};
use crate::paths::{config_path, state_path};
use crate::{i18n, App, APP_NAME};

impl App {
    /// Initialise l'app : instance wallpaper (COM déjà init), config chargée.
    /// `start_hidden` : la fenetre demarre hors ecran (lancement `--tray`).
    /// `coquille_forcee` : interface imposee a cette session par la ligne de
    /// commande, jamais persistee.
    pub(crate) fn new(
        start_hidden: bool,
        instance: crate::instance::Primary,
        coquille_forcee: Option<crate::config::Coquille>,
    ) -> Self {
        crate::diag::init();
        let config_path = config_path();
        let mut config = Config::load(&config_path);
        // Mode d'ouverture deterministe (point 15) : compact au lancement, sauf
        // option "Toujours demarrer en vue etendue". Pas de persist ici : la
        // config n'est ecrite que sur action utilisateur.
        config.compact = config.compact_au_demarrage();
        let lang = config.language.unwrap_or_else(i18n::detect_system_lang);
        let coquille = coquille_forcee.unwrap_or(config.coquille);
        let state_path = state_path();
        let mut state = crate::state::State::load(&state_path);
        let seen: HashSet<std::path::PathBuf> = state.seen.iter().cloned().collect();
        let unreadable: HashSet<std::path::PathBuf> = state.unreadable.iter().cloned().collect();
        let (dw, monitor_count) = match crate::wallpaper::create_desktop_wallpaper() {
            Ok(pair) => pair,
            Err(e) => {
                rfd::MessageDialog::new()
                    .set_title(format!(
                        "{APP_NAME} - {}",
                        tr(lang, TrKey::ErreurFataleTitreSuffixe)
                    ))
                    .set_description(format!(
                        "{}{e}",
                        tr(lang, TrKey::ErreurFataleDescriptionPrefixe)
                    ))
                    .set_buttons(rfd::MessageButtons::Ok)
                    .show();
                std::process::exit(1);
            }
        };
        let interval_input = config.interval_secs.to_string();
        let launch_at_startup = crate::startup::is_enabled();
        let screen_saver_enabled = crate::screensaver::is_enabled();
        let wants_autoplay = config.autoplay && !config.folders.is_empty();
        let mut hk = crate::hotkeys::HotkeyManager::new();
        let mut hotkey_conflicts = Vec::new();
        if let Some(mgr) = hk.as_mut() {
            hotkey_conflicts = mgr.apply(&config.hotkeys);
        }
        // Capture avant que `config` ne soit deplace dans `Self` ci-dessous.
        let profil_nom_input = config.profil_actif.clone();
        // Historiques restaures au demarrage (docs/archive/specs/2026-07-25-historique-
        // par-profil.md) : capture avant que `state` et `config` ne soient
        // deplaces dans `Self` ci-dessous. Memoire seule : pas de restauration,
        // et on efface ce qui etait deja sur disque.
        let signal_extinction = std::sync::Arc::new(crate::extinction::SignalExtinction::new());
        signal_extinction.definir_option(config.fermer_avec_windows);
        let hors_cloud = config.hors_cloud;
        if hors_cloud {
            crate::paths::appliquer_hors_cloud(&crate::paths::data_dir());
        }
        let n_ecrans = monitor_count as usize;
        let historique_initial = if config.historique_memoire {
            vec![Vec::new(); n_ecrans]
        } else {
            crate::historique::lire(
                &state.historiques,
                &crate::historique::cle_courante(&config.profil_actif, config.favoris_actif),
                n_ecrans,
                crate::app_media::HISTORIQUE_MAX,
            )
        };
        if config.historique_memoire && (!state.historiques.is_empty() || !state.poses.is_empty()) {
            state.historiques.clear();
            state.poses.clear();
            let _ = state.save(&state_path);
        }
        Self {
            config,
            config_path,
            state,
            state_path,
            historique_state: HistoriqueState {
                historique: historique_initial,
                historique_dirty: false,
                recul_index: 0,
                lot_avant_recul: Vec::new(),
                session: Default::default(),
            },
            review_state: ReviewState::default(),
            profils_state: ProfilsState {
                profil_nom_input,
                ..ProfilsState::default()
            },
            rotation: RotationState {
                running: false,
                next_tick: Instant::now(),
                interval_input,
                pause_reste: None,
                ecran_noir: false,
                zap_visuel: None,
                pending_bascule: None,
                pending_frames: 0,
                bascule_inerte_jusqu_a: None,
                demarrage_apres_refresh: false,
                refresh_lance_a: None,
                wants_autoplay,
                ecrans_plein_ecran: Vec::new(),
                // Decale d'une cadence pleine dans le passe : la premiere frame
                // sonde immediatement au lieu d'attendre une seconde apres le
                // lancement.
                derniere_sonde_plein_ecran: Instant::now() - crate::plein_ecran::CADENCE_SONDE,
                extinction: signal_extinction,
            },
            media: MediaState {
                dw,
                monitor_count,
                ecrans_actifs: Vec::new(),
                ecrans_actifs_maj: None,
                ecrans_actifs_cle: None,
                playlist: None,
                seen,
                unreadable,
                folder_images: Vec::new(),
                folder_infos: Vec::new(),
                folder_infos_dirty: true,
                current_batch: Vec::new(),
                previous_batch: Vec::new(),
                refresh_rx: None,
                refresh_generation: 0,
                videos: Vec::new(),
                integrite_mpv: crate::mpv_integrite::nouveau_resultat_partage(),
                integrite_mpv_lancee: false,
                integrite_mpv_journalisee: false,
                mpv_absent: false,
                voies: Default::default(),
            },
            interface: InterfaceState {
                lang,
                coquille,
                status: {
                    let mut s = Statut::default();
                    s.journaliser(&format!(
                        "{monitor_count}{}",
                        tr(lang, TrKey::StatutEcransDetectesSuffixe)
                    ));
                    s
                },
                launch_at_startup,
                screen_saver_enabled,
                filter_input: String::new(),
                confirm_remove_all: false,
                confirm_reset_all: false,
                confirm_historique_memoire: false,
                confirm_effacer_session: false,
                saisie_intervalle: false,
                show_filter: false,
                show_settings: false,
                // Demarrage : seule l'ecriture de `lang` est installee, ce
                // que fait install_fonts juste avant la premiere frame.
                fontes_toutes_ecritures: false,
                jetons_ouverts: false,
                onglet_parametres: crate::app_interface::OngletParametres::General,
                filtre_etendu: crate::app_interface::FiltreEtendu::Tout,
                quitting: false,
                hidden: start_hidden,
                mode_avant_masquage: None,
                // Lancement normal (fenetre visible) : ancrer en bas a droite,
                // comme une ouverture depuis le tray (choix utilisateur 2026-07-10).
                wants_tray_anchor: !start_hidden,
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
                tray: crate::tray::Tray::new(monitor_count as usize, lang),
                tray_state_envoye: None,
                tray_lang_envoyee: None,
                tray_ecrans_envoye: None,
                tray_coquille_envoyee: None,
                flyout_tray_ouvert: false,
                flyout_tray_ancre: (0, 0),
                flyout_tray_frames: 0,
                hotkeys: hk,
                hotkey_conflicts,
                hotkey_handler_set: false,
                capturing: None,
                cycle_epuise: false,
                instance,
                veille: crate::screensaver::Host::new(),
            },
            acp: crate::acp::AcpEtat::demarrer(hors_cloud),
        }
    }
}
