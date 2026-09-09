//! Vitral — rotation discrète de fonds d'écran multiécran.
//!
//! Conçu pour une machine de MAO : aucune boucle CPU active pendant l'attente
//! (egui dort via `request_repaint_after`), aucune activité disque entre deux
//! ticks, aucune image chargée en RAM (décodage délégué au shell Windows).

#![windows_subsystem = "windows"] // pas de console au lancement

/// Nom affiche du produit (titre de fenetre, en-tete tray, titres de dialogues).
/// Nom propre : jamais traduit, jamais compose par template, d'ou une constante
/// unique plutot que des litteraux disperses.
pub(crate) const APP_NAME: &str = "Vitral";

mod amorce;
mod app_historique;
mod app_interface;
mod app_media;
mod app_media_state;
mod app_profils;
mod app_review;
mod app_rotation;
mod app_update;
mod config;
mod diag;
mod ds;
mod extinction;
mod favoris;
mod folders;
mod historique;
mod hotkeys;
mod i18n;
mod instance;
mod journal;
mod mpv_integrite;
mod paths;
mod plein_ecran;
mod profil;
mod refresh;
mod rotation;
mod scanner;
mod shellops;
mod sonde_plein_ecran;
mod startup;
mod state;
mod tray;
mod ui;
mod ui_bas;
mod ui_central;
mod ui_parametres;
mod video;
mod wallpaper;
mod window;
mod workerw;

use config::{Config, ThemeMode};
use scanner::Playlist;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Instant;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};

use app_historique::HistoriqueState;
use app_interface::{InterfaceState, ModeFenetre, NiveauStatut, Statut};
use app_media_state::MediaState;
use app_profils::ProfilsState;
pub(crate) use app_review::ReviewKind;
use app_review::ReviewState;
use app_rotation::RotationState;

use crate::ds::*;
use crate::folders::FolderInfo;
use crate::i18n::{tr, TrKey};

use paths::{config_path, state_path};
use rotation::{rotation_status, RotationStatus};
use window::OFFSCREEN_POS;

/// État de l'application maintenu par egui entre les frames : assemblage des
/// six blocs de domaine (revue, historique, profils, rotation, media,
/// interface) et de la racine persistee (`config`, `config_path`, `state`,
/// `state_path`) ; ne porte plus aucun champ de domaine a plat.
struct App {
    config: Config,
    config_path: PathBuf,
    /// Historique persiste des images deja affichees.
    state: state::State,
    /// Chemin du fichier d'etat (a cote de l'executable).
    state_path: PathBuf,
    /// Bloc de domaine historique (etat en memoire de l'historique par
    /// profil et du cache tray qu'il alimente), voir
    /// `app_historique::HistoriqueState`.
    historique_state: HistoriqueState,
    /// Bloc de domaine revue (etat de rendu du panneau de revue detaillee),
    /// voir `app_review::ReviewState`.
    review_state: ReviewState,
    /// Bloc de domaine profils/favoris (saisie UI et caches tray du profil
    /// actif et du profil virtuel Favoris), voir `app_profils::ProfilsState`.
    pub(crate) profils_state: ProfilsState,
    /// Bloc de domaine rotation (pilotage temporel et transitions du cycle :
    /// minuterie, bascule, pause selective plein ecran, extinction), voir
    /// `app_rotation::RotationState`.
    pub(crate) rotation: RotationState,
    /// Bloc de domaine media (contenu a faire tourner, sessions video,
    /// caches de scan, integrite mpv, handle COM d'ancrage bureau), voir
    /// `app_media_state::MediaState`.
    pub(crate) media: MediaState,
    /// Bloc de domaine interface (fenetre, mise en page et panneaux), voir
    /// `app_interface::InterfaceState`.
    pub(crate) interface: InterfaceState,
}

impl From<ThemeMode> for egui::ThemePreference {
    fn from(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => egui::ThemePreference::Light,
            ThemeMode::Dark => egui::ThemePreference::Dark,
            ThemeMode::Auto => egui::ThemePreference::System,
        }
    }
}

impl App {
    /// Initialise l'app : instance wallpaper (COM déjà init), config chargée.
    /// `start_hidden` : la fenetre demarre hors ecran (lancement `--tray`).
    fn new(start_hidden: bool, instance: instance::Primary) -> Self {
        diag::init();
        let config_path = config_path();
        let mut config = Config::load(&config_path);
        // Mode d'ouverture deterministe (point 15) : compact au lancement, sauf
        // option "Toujours demarrer en vue etendue". Pas de persist ici : la
        // config n'est ecrite que sur action utilisateur.
        config.compact = config.compact_au_demarrage();
        let lang = config.language.unwrap_or_else(i18n::detect_system_lang);
        let state_path = state_path();
        let mut state = state::State::load(&state_path);
        let seen: HashSet<PathBuf> = state.seen.iter().cloned().collect();
        let unreadable: HashSet<PathBuf> = state.unreadable.iter().cloned().collect();
        let (dw, monitor_count) = match wallpaper::create_desktop_wallpaper() {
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
        let launch_at_startup = startup::is_enabled();
        let wants_autoplay = config.autoplay && !config.folders.is_empty();
        let mut hk = hotkeys::HotkeyManager::new();
        let mut hotkey_conflicts = Vec::new();
        if let Some(mgr) = hk.as_mut() {
            hotkey_conflicts = mgr.apply(&config.hotkeys);
        }
        // Capture avant que `config` ne soit deplace dans `Self` ci-dessous.
        let profil_nom_input = config.profil_actif.clone();
        // Historiques restaures au demarrage (docs/specs/2026-07-25-historique-
        // par-profil.md) : capture avant que `state` et `config` ne soient
        // deplaces dans `Self` ci-dessous. Memoire seule : pas de restauration,
        // et on efface ce qui etait deja sur disque.
        let signal_extinction = std::sync::Arc::new(extinction::SignalExtinction::new());
        signal_extinction.definir_option(config.fermer_avec_windows);
        if config.hors_cloud {
            crate::paths::appliquer_hors_cloud(&crate::paths::data_dir());
        }
        let n_ecrans = monitor_count as usize;
        let historique_initial = if config.historique_memoire {
            vec![Vec::new(); n_ecrans]
        } else {
            historique::lire(
                &state.historiques,
                &historique::cle_courante(&config.profil_actif, config.favoris_actif),
                n_ecrans,
                app_media::HISTORIQUE_MAX,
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
                pending_bascule: None,
                pending_frames: 0,
                bascule_inerte_jusqu_a: None,
                demarrage_apres_refresh: false,
                refresh_lance_a: None,
                wants_autoplay,
                ecran_plein_ecran: None,
                // Decale d'une cadence pleine dans le passe : la premiere frame
                // sonde immediatement au lieu d'attendre une seconde apres le
                // lancement.
                derniere_sonde_plein_ecran: Instant::now() - plein_ecran::CADENCE_SONDE,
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
                integrite_mpv: mpv_integrite::nouveau_resultat_partage(),
                integrite_mpv_lancee: false,
                integrite_mpv_journalisee: false,
                mpv_absent: false,
            },
            interface: InterfaceState {
                lang,
                status: {
                    let mut s = Statut::default();
                    s.journaliser(&format!(
                        "{monitor_count}{}",
                        tr(lang, TrKey::StatutEcransDetectesSuffixe)
                    ));
                    s
                },
                launch_at_startup,
                filter_input: String::new(),
                confirm_remove_all: false,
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
                tray: tray::Tray::new(monitor_count as usize, lang),
                tray_state_envoye: None,
                tray_lang_envoyee: None,
                tray_ecrans_envoye: None,
                flyout_tray_ouvert: false,
                flyout_tray_ancre: (0, 0),
                flyout_tray_frames: 0,
                hotkeys: hk,
                hotkey_conflicts,
                hotkey_handler_set: false,
                capturing: None,
                cycle_epuise: false,
                instance,
            },
        }
    }

    /// Masque la fenetre en la deplacant hors ecran (la boucle continue de tourner,
    /// contrairement a un vrai masquage qui figerait rotation et menu tray).
    /// Surface actuellement affichee, pour la memoriser au masquage.
    fn mode_fenetre_courant(&self) -> ModeFenetre {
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
    fn appliquer_mode_fenetre(&mut self, mode: ModeFenetre) {
        self.config.compact = mode.compact;
        match mode.parametres {
            Some(onglet) => {
                self.interface.show_settings = true;
                self.interface.onglet_parametres = onglet;
            }
            None => self.interface.show_settings = false,
        }
    }

    pub(crate) fn hide_to_tray(&mut self, ctx: &egui::Context) {
        // Memorise la surface avant de la quitter : c'est elle que le tray
        // retrouvera. Capture AVANT la fermeture de la revue ci-dessous, qui
        // ne fait pas partie du mode.
        self.interface.mode_avant_masquage = Some(self.mode_fenetre_courant());
        // La revue est fermee au masquage et n'est PAS restauree au reveil :
        // elle liste le lot en cours, qui aura tourne entre-temps. La rouvrir
        // sur un lot perime serait un mensonge, et elle elargit la fenetre.
        self.fermer_revue();
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(OFFSCREEN_POS));
        self.interface.hidden = true;
        self.interface.wants_foreground_apres_tray = false;
        // Retire la fenetre d'Alt+Tab et de la barre des taches pendant qu'elle
        // est masquee (voir window::appliquer_ex_style_masquage). Position deja
        // envoyee hors ecran ci-dessus : la danse ShowWindow interne n'est donc
        // pas visible.
        if let Some(hwnd) = self.interface.hwnd {
            window::appliquer_ex_style_masquage(hwnd, true);
        }
    }

    /// Ramene la fenetre a l'ecran (position memorisee) et arme le foreground
    /// explicite une fois l'ancrage tray observe (voir `demander_foreground`).
    pub(crate) fn show_from_tray(&mut self, _ctx: &egui::Context) {
        // Redevient une fenetre normale (Alt+Tab, barre des taches) AVANT le
        // foreground : voir window::appliquer_ex_style_masquage.
        if let Some(hwnd) = self.interface.hwnd {
            window::appliquer_ex_style_masquage(hwnd, false);
        }
        // Restaure la surface quittee au dernier masquage : compact, etendu,
        // ou Parametres SUR SON ONGLET. Sans memoire (fenetre jamais masquee
        // dans cette session : lancement `--tray`, reveil d'une seconde
        // instance au tout premier lancement), on ouvre le compact, comme
        // avant ce lot.
        let mode = self.interface.mode_avant_masquage.take().unwrap_or({
            ModeFenetre {
                compact: true,
                parametres: None,
            }
        });
        self.appliquer_mode_fenetre(mode);
        self.interface.hidden = false;
        self.interface.last_auto_size = None;
        // OuterPosition differe jusqu'a ce que l'auto-sizing ait stabilise la taille
        // (wants_tray_anchor = true). Si on positionnait ici, la taille courante
        // (hors-ecran) pourrait ne pas correspondre a la taille finale.
        self.interface.wants_tray_anchor = true;
        self.interface.tray_anchor_frames = 0;
        self.interface.wants_foreground_apres_tray = true;
    }

    /// Bascule entre vue compacte et vue etendue ; persiste le mode et
    /// reinitialise le layout (auto-resize + ancrage tray).
    pub(crate) fn action_basculer_vue(&mut self, compact: bool) {
        if let Ok(n) = wallpaper::monitor_count(&self.media.dw) {
            let n = n as usize;
            if n != self.media.monitor_count as usize {
                self.media.monitor_count = n as u32;
                self.media
                    .current_batch
                    .resize(n, std::path::PathBuf::new());
                self.media
                    .previous_batch
                    .resize(n, std::path::PathBuf::new());
                self.historique_state.historique.resize(n, Vec::new());
            }
        }
        self.config.compact = compact;
        self.persist();
        self.interface.last_auto_size = None;
        self.interface.wants_tray_anchor = true;
    }

    /// Ouvre la page Parametres (remplace les panneaux habituels).
    pub(crate) fn action_ouvrir_parametres(&mut self) {
        self.interface.ouvrir_parametres();
    }

    /// Ferme Parametres et retourne a la console.
    pub(crate) fn action_fermer_parametres(&mut self) {
        self.interface.show_settings = false;
    }

    /// Logique commune de fermeture demandee par l'utilisateur (bouton Quitter
    /// dans la fenetre ou menu tray) : coupe la rotation avant tout tick
    /// supplementaire, passe tous les ecrans au noir, tue les videos, puis
    /// ferme la fenetre. `cause` alimente le log de diagnostic pour distinguer
    /// l'origine du clic.
    pub(crate) fn action_quitter(&mut self, ctx: &egui::Context, cause: &str) {
        self.rotation.running = false;
        diag::log(&format!("running=false cause={cause}"));
        // Noircir AVANT de tuer les videos (meme ordre que Blackout) : le noir
        // se pose sous les hotes mpv encore vivants, leur destruction revele
        // alors du noir sur chaque ecran au lieu de laisser un etat depareille
        // (noir.png sur les ecrans video, derniere image sur les autres).
        self.blacken_all_screens();
        self.kill_all_videos();
        self.interface.quitting = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Écran noir / quitter : même séquence que `TrayAction::Blackout`.
    pub(crate) fn action_blackout(&mut self, ctx: &egui::Context) {
        self.action_quitter(ctx, "blackout");
    }

    /// Ouvre le dialogue natif de selection de dossiers (multi) et ajoute les resultats.
    pub(crate) fn pick_folders(&mut self) {
        if let Some(folders) = rfd::FileDialog::new().pick_folders() {
            // HashSet des chemins deja presents (cle insensible a la casse,
            // sans perte via cle_comparaison) : test O(1) au lieu d'un scan
            // lineaire par dossier ajoute.
            let mut existing: HashSet<Vec<u16>> = self
                .config
                .folders
                .iter()
                .map(|f| crate::paths::cle_comparaison(f))
                .collect();
            let mut changed = false;
            for folder in folders {
                let cle = crate::paths::cle_comparaison(&folder);
                // existing.insert renvoie false si la cle etait deja presente :
                // deduplique aussi les doublons dans la selection courante.
                if existing.insert(cle) {
                    self.config.folders.push(folder);
                    changed = true;
                }
            }
            if changed {
                crate::profil::synchroniser_actif(&mut self.config);
                self.persist();
                // Nouveau dossier visible immediatement dans la liste (0/0
                // tant que Rafraichir n'a pas scanne) : invalider le cache.
                self.media.folder_infos_dirty = true;
            }
        }
    }

    /// Synchronise `state.seen` depuis l'ensemble en memoire et sauvegarde
    /// l'etat. Tout echec d'ecriture est signale dans la barre de statut.
    ///
    /// Recalcule aussi l'amorce (voir `amorce::doit_recalculer`) quand une
    /// playlist est chargee : cette fonction est appelee apres chaque fond
    /// applique, donc a chaque rotation, ce qui garantit que l'amorce
    /// persistee survit a un plantage, un kill ou une extinction Windows
    /// (docs/specs/2026-08-16-amorce-persistee-premiers-fonds.md). Quand
    /// aucune playlist n'est chargee (au demarrage, et lors de la pose de
    /// l'amorce elle-meme), l'amorce persistee est laissee telle quelle.
    pub(crate) fn persist_state(&mut self) {
        let mut seen: Vec<PathBuf> = self.media.seen.iter().cloned().collect();
        seen.sort();
        self.state.seen = seen;
        let mut unreadable: Vec<PathBuf> = self.media.unreadable.iter().cloned().collect();
        unreadable.sort();
        self.state.unreadable = unreadable;
        // Meme role que les deux recopies ci-dessus, pour l'historique de la
        // source active courante (voir `App::historique` et `src/historique.rs`).
        let cle = historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
        if self.config.historique_memoire {
            self.state.historiques.clear();
        } else {
            historique::ecrire(
                &mut self.state.historiques,
                &cle,
                &self.historique_state.historique,
            );
        }
        self.historique_state.historique_dirty = false;
        if amorce::doit_recalculer(self.media.playlist.is_some()) {
            if let Some(playlist) = &self.media.playlist {
                self.state.amorce = amorce::calculer(playlist, self.media.monitor_count as usize);
            }
        }
        let mut a_ecrire = self.state.clone();
        if self.config.historique_memoire {
            a_ecrire.historiques.clear();
            a_ecrire.poses.clear();
        }
        if let Err(e) = a_ecrire.save(&self.state_path) {
            self.interface.status.poser(
                format!(
                    "{}{e}",
                    tr(self.interface.lang, TrKey::PrefixeErreurSauvegardeEtat)
                ),
                NiveauStatut::Erreur,
            );
        }
    }

    /// Sauvegarde la config et signale tout echec dans la barre de statut.
    pub(crate) fn persist(&mut self) {
        if self.config.hors_cloud {
            crate::paths::appliquer_hors_cloud(&crate::paths::data_dir());
        }
        if let Err(e) = self.config.save(&self.config_path) {
            self.interface.status.poser(
                format!(
                    "{}{e}",
                    tr(self.interface.lang, TrKey::PrefixeErreurSauvegardeConfig)
                ),
                NiveauStatut::Erreur,
            );
        }
    }

    /// Reconstruit le cache folder_infos depuis folder_images et seen.
    /// Appelee au debut d'update() quand folder_infos_dirty est vrai.
    pub(crate) fn rebuild_folder_infos(&mut self) {
        self.media.folder_infos = self
            .config
            .folders
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let images = self.media.folder_images.get(i);
                let total = images.map(|v| v.len()).unwrap_or(0);
                let vues = images
                    .map(|v| v.iter().filter(|p| self.media.seen.contains(*p)).count())
                    .unwrap_or(0);
                FolderInfo {
                    chemin: f.display().to_string(),
                    vues,
                    total,
                }
            })
            .collect();
        self.media.folder_infos_dirty = false;
    }

    /// Arme un (re)scan des dossiers en tache de fond et retourne aussitot.
    ///
    /// Ne bloque plus le thread UI (docs/specs/2026-08-15-latence-demarrage-
    /// thread-ui.md, lot 2) : le calcul (disque + calcul sur chemins) est
    /// delegue a `refresh::lancer`, qui l'execute dans un thread separe et
    /// livre son resultat via un canal etiquete par generation. Ne touche NI
    /// `playlist`, NI `folder_images`, NI les purges : ce travail reste dans
    /// `appliquer_refresh`, appele depuis `update` a la reception. Une demande
    /// pendant un scan en cours remplace simplement le `Receiver` : le
    /// resultat de l'ancien scan sera ignore par la generation (voir
    /// `refresh::resultat_utilisable`).
    pub(crate) fn refresh(&mut self) {
        self.media.refresh_generation = self.media.refresh_generation.wrapping_add(1);
        let entrees = refresh::EntreesRefresh {
            folders: self.config.folders.clone(),
            recursive: self.config.recursive,
            banned: self.config.banned.clone(),
            seen: self.media.seen.clone(),
            unreadable: self.media.unreadable.clone(),
            favoris: self.state.favoris.clone(),
            favoris_actif: self.config.favoris_actif,
        };
        self.media.refresh_rx = Some(refresh::lancer(entrees, self.media.refresh_generation));
        self.interface
            .status
            .journaliser(tr(self.interface.lang, TrKey::StatutScanEnCours));
    }

    /// Applique a `App` le resultat d'un calcul de refresh (voir `refresh::calculer`).
    pub(crate) fn appliquer_refresh(&mut self, r: refresh::ResultatRefresh) {
        // Lecture unique : `Lang` est Copy, `lang` n'est jamais modifie dans
        // cette fonction (voir contrainte "plafond 800 lignes" du lot lang).
        let lang = self.interface.lang;
        self.media.folder_images = r.folder_images;

        let banned_changed = !r.banned_purge.is_empty();
        if banned_changed {
            self.config.banned.retain(|p| !r.banned_purge.contains(p));
        }

        let seen_changed = !r.seen_purge.is_empty();
        for p in &r.seen_purge {
            self.media.seen.remove(p);
        }

        let unreadable_changed = !r.unreadable_purge.is_empty();
        for p in &r.unreadable_purge {
            self.media.unreadable.remove(p);
        }

        let t = std::time::Instant::now();
        if banned_changed {
            self.persist();
        }
        if seen_changed || unreadable_changed {
            self.persist_state();
        }
        diag::compter("persist", t);
        if seen_changed {
            self.media.folder_infos_dirty = true;
        }

        let total = r.total;
        // Filtre les chemins vus entre le lancement du scan (thread de fond)
        // et la reception du resultat : `r.unseen` a ete calcule sur un clone
        // de `seen` pris au lancement, une image vue entre-temps (Fond
        // suivant pendant le scan) ne doit pas revenir dans la playlist.
        // Sans objet en mode favoris : le mode ignore deliberement `seen`
        // (voir src/favoris.rs), ce filtre retirerait justement les favoris
        // deja vus qu'on veut au contraire garder.
        let unseen = if self.config.favoris_actif {
            r.unseen
        } else {
            refresh::filtrer_unseen(r.unseen, &self.media.seen)
        };
        let remaining = unseen.len();
        self.media.playlist = Some(Playlist::new(unseen));

        // Ne rien poser sur les ecrans ici : un ecran noir volontaire
        // (epuisement, Blackout) doit rester noir pendant un Rafraichir ou un
        // ajout de dossiers. Les fonds ne changent qu'au moment ou un lot est
        // reellement applique (voir apply_batch_on).

        // folder_images et seen ont pu changer : invalider le cache.
        self.media.folder_infos_dirty = true;

        let statut_rotation = rotation_status(total, remaining);
        self.interface.cycle_epuise =
            rotation::cycle_epuise(statut_rotation, self.config.favoris_actif);
        match statut_rotation {
            RotationStatus::NoImages => {
                // Mode favoris avec un total de 0 : "aucune image" parlerait
                // a tort de dossiers scannes, alors que le probleme est
                // qu'aucun favori n'est marque.
                let texte = if self.config.favoris_actif {
                    tr(lang, TrKey::StatutAucunFavori).to_owned()
                } else {
                    tr(lang, TrKey::StatutAucuneImage).to_owned()
                };
                self.interface
                    .status
                    .poser(texte, NiveauStatut::Avertissement);
            }
            RotationStatus::AllSeen => {
                self.interface
                    .status
                    .journaliser(tr(lang, TrKey::StatutToutesVues));
            }
            RotationStatus::Remaining(n) => {
                self.interface
                    .status
                    .journaliser(&format!("{n}{}", tr(lang, TrKey::StatutImagesAVoirSuffixe)));
            }
        }
    }

    /// Calcule les dimensions de chaque ecran (appel COM), retourne un Vec<String>
    /// de la forme "WxH" pour les n premiers ecrans. Appele une seule fois a
    /// l'ouverture de la revue ; le resultat est cache dans review_dims.
    pub(crate) fn compute_review_dims(&self, n: usize) -> Vec<String> {
        (0..n)
            .map(|i| {
                wallpaper::monitor_rect(&self.media.dw, i as u32)
                    .map(|r| format!("{}x{}", r.right - r.left, r.bottom - r.top))
                    .unwrap_or_default()
            })
            .collect()
    }

    /// Duree formatee d'un media pour la revue, via le cache par chemin.
    ///
    /// Lit la propriete Shell System.Media.Duration au premier passage d'un
    /// chemin (un seul appel COM par fichier, jamais par frame), puis sert le
    /// cache. Chaine vide pour les images ou si la propriete est indisponible
    /// (l'echec est aussi cache : pas de nouvel essai a chaque frame).
    pub(crate) fn review_duration(&mut self, path: &Path) -> String {
        if !scanner::is_video(path) {
            return String::new();
        }
        self.review_state
            .review_durations
            .entry(path.to_path_buf())
            .or_insert_with(|| {
                shellops::media_duration_secs(path)
                    .map(rotation::format_duration)
                    .unwrap_or_default()
            })
            .clone()
    }

    /// Réenregistre les raccourcis depuis la config et sauvegarde.
    pub(crate) fn reapply_hotkeys(&mut self) {
        if let Some(mgr) = self.interface.hotkeys.as_mut() {
            self.interface.hotkey_conflicts = mgr.apply(&self.config.hotkeys);
        }
        self.persist();
    }

    /// Index `IDesktopWallpaper` de l'écran qui contient le curseur, s'il est utilisable.
    pub(crate) fn ecran_sous_curseur(&self) -> Option<usize> {
        let (x, y) = crate::window::position_curseur()?;
        let n = self.media.monitor_count as usize;
        let mut rects = Vec::with_capacity(n);
        let mut indices = Vec::with_capacity(n);
        for i in 0..n {
            if let Ok(r) = crate::wallpaper::monitor_rect(&self.media.dw, i as u32) {
                rects.push(r);
                indices.push(i);
            }
        }
        let k = crate::wallpaper::index_ecran_contenant(&rects, x, y)?;
        let i = indices[k];
        if self.ecran_utilisable(i) {
            Some(i)
        } else {
            None
        }
    }

    /// Traite une action issue d'un raccourci global.
    pub(crate) fn handle_hotkey(&mut self, action: hotkeys::HotkeyAction, ctx: &egui::Context) {
        use hotkeys::HotkeyAction::*;
        match action {
            ReviewCurrent => {
                self.review_state.review_dims =
                    self.compute_review_dims(self.media.current_batch.len());
                self.review_state.review = Some(ReviewKind::Current);
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            ReviewPrevious => {
                self.review_state.review_dims =
                    self.compute_review_dims(self.media.previous_batch.len());
                self.review_state.review = Some(ReviewKind::Previous);
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            Next => {
                self.action_next();
            }
            Previous => {
                self.action_previous();
            }
            Pause => {
                self.basculer_pause();
            }
            ToggleWindow => {
                if self.interface.hidden {
                    self.show_from_tray(ctx);
                } else {
                    self.hide_to_tray(ctx);
                }
            }
            Favorite => {
                if let Some(i) = self.ecran_sous_curseur() {
                    self.basculer_favori_ecran(i);
                } else {
                    crate::diag::log("hotkey favori ignore: pas d'ecran sous curseur");
                }
            }
            Ban => {
                if let Some(i) = self.ecran_sous_curseur() {
                    self.basculer_ban_ecran(i);
                } else {
                    crate::diag::log("hotkey ban ignore: pas d'ecran sous curseur");
                }
            }
        }
    }

    /// Avance la lecture de la video sur l'ecran `screen` de `secs` secondes
    /// (best effort, no-op si aucune session ne tourne sur cet ecran).
    pub(crate) fn seek_video_on(&self, screen: usize, secs: i64) {
        for v in &self.media.videos {
            if v.screen == screen {
                v.seek(secs);
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    // Journalise toute panique dans diagnostic.log avant l'abandon : l'appli
    // n'a pas de console, sans cela un crash au demarrage est muet.
    std::panic::set_hook(Box::new(|info| {
        diag::log(&format!("PANIQUE: {info}"));
    }));

    // Unicite : si une instance tourne deja, on la reveille et on sort sans rien
    // initialiser (ni COM, ni fenetre, ni tray).
    let primary = match instance::acquire() {
        instance::InstanceState::AlreadyRunning => return Ok(()),
        instance::InstanceState::Primary(p) => p,
    };

    // Nettoyage de l'entree Run laissee par les versions d'avant le renommage.
    // Place apres la garde d'unicite (inutile de le faire depuis une instance
    // secondaire qui va rendre la main immediatement) et avant COM, dont il ne
    // depend pas.
    startup::nettoyer_ancienne_entree();

    // COM en STA pour IDesktopWallpaper (compatible avec l'init STA de rfd).
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let start_hidden = std::env::args().any(|a| a == "--tray");

    // La fenetre n'apparait pas dans la barre des taches (ni Alt-Tab) : l'acces
    // passe par l'icone tray. Au demarrage masque (--tray), on la place hors ecran
    // plutot que de la cacher, sinon la boucle eframe ne tournerait pas (rotation
    // et menu tray inertes). Voir hide_to_tray / show_from_tray.
    // Icone de la fenetre (titre, Alt-Tab) : RGBA brut embarque, aucun decodage.
    let icon = egui::IconData {
        rgba: include_bytes!("../assets/icon-64.rgba").to_vec(),
        width: 64,
        height: 64,
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([WINDOW_MIN_W, WINDOW_MIN_H])
        .with_resizable(true)
        .with_icon(icon)
        .with_taskbar(false);
    if start_hidden {
        viewport = viewport.with_position(OFFSCREEN_POS);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let result = eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            // Fontes installees AVANT la premiere frame : ctx.set_fonts ne prend
            // effet qu'au debut de la frame suivante, or la famille "accent"
            // (libelles Ecran/Theme) est utilisee des le premier rendu — l'installer
            // dans update() paniquerait ("not bound to any fonts"). install_fonts a
            // maintenant besoin de la langue (pour charger la fonte non latine, ex.
            // devanagari en hindi), or celle-ci ne vient de la config qu'apres
            // App::new : on construit donc l'app d'abord, puis on installe les
            // fontes avec app.interface.lang, tout en restant dans cette meme closure, donc
            // toujours avant la premiere frame.
            let mut app = App::new(start_hidden, primary);
            crate::ds::install_fonts(&cc.egui_ctx, app.interface.lang);
            let sys_dark = cc.egui_ctx.theme() == egui::Theme::Dark;
            let pal = crate::ds::Palette::depuis_config(&app.config, sys_dark);
            crate::ds::apply_style(&cc.egui_ctx, pal);
            // Ecoute WM_QUERYENDSESSION/WM_ENDSESSION (extinction propre,
            // docs/specs/2026-07-26-gestion-extinction-windows.md) : demarree
            // une seule fois ici, ou le contexte egui est disponible.
            extinction::ecouter(
                std::sync::Arc::clone(&app.rotation.extinction),
                cc.egui_ctx.clone(),
            );
            // Pre-chauffage du scan (docs/specs/2026-08-15-latence-demarrage-
            // thread-ui.md) : le lot 2 a sorti refresh() du thread UI, donc le
            // clic sur Demarrer repond en 4 ms, mais le premier fond
            // n'apparaissait toujours qu'apres le scan (~2 s) puisque celui-ci
            // ne commencait qu'au clic. On l'arme des la construction : il
            // tourne pendant que l'utilisateur regarde la fenetre. Un clic
            // arrivant avant la fin s'accroche a ce scan au lieu d'en relancer
            // un second (voir refresh::decider_demarrage).
            app.refresh();
            Ok(Box::new(app))
        }),
    );

    unsafe {
        CoUninitialize();
    }
    result
}

#[cfg(test)]
mod hotkey_ui_tests {
    use super::{rotation_status, RotationStatus};

    #[test]
    fn statut_aucune_image_quand_total_nul() {
        assert_eq!(rotation_status(0, 0), RotationStatus::NoImages);
    }

    #[test]
    fn statut_toutes_vues_quand_aucune_restante() {
        assert_eq!(rotation_status(10, 0), RotationStatus::AllSeen);
    }

    #[test]
    fn statut_restantes_sinon() {
        assert_eq!(rotation_status(10, 3), RotationStatus::Remaining(3));
    }
}
