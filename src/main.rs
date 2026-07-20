//! Wallpaper Rotator — rotation discrète de fonds d'écran multiécran.
//!
//! Conçu pour une machine de MAO : aucune boucle CPU active pendant l'attente
//! (egui dort via `request_repaint_after`), aucune activité disque entre deux
//! ticks, aucune image chargée en RAM (décodage délégué au shell Windows).

#![windows_subsystem = "windows"] // pas de console au lancement

mod app_media;
mod config;
mod diag;
mod ds;
mod folders;
mod hotkeys;
mod i18n;
mod instance;
mod paths;
mod rotation;
mod scanner;
mod shellops;
mod startup;
mod state;
mod tray;
mod ui;
mod video;
mod wallpaper;
mod window;
mod workerw;

use config::{Config, ThemeMode};
use scanner::{scan_folders, Playlist};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::IDesktopWallpaper;

use crate::ds::*;
use crate::folders::FolderInfo;
use crate::i18n::{tr, TrKey};

use paths::{config_path, state_path};
use rotation::{indices_ecrans_actifs, rotation_status, RotationStatus};
use window::{
    ancrage_atteint, clamp_pos_to_work_area, compensation_ancrage, pos_preserving_bottom_right,
    predicted_outer_size, tray_anchor_pos, tray_anchor_pos_from_rect, work_area_rect,
    OFFSCREEN_POS, TRAY_ANCHOR_MAX_FRAMES,
};

/// Quel lot le panneau de revue affiche.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReviewKind {
    Current,
    Previous,
}

/// État de l'application maintenu par egui entre les frames.
struct App {
    config: Config,
    config_path: PathBuf,
    dw: IDesktopWallpaper,
    monitor_count: u32,
    playlist: Option<Playlist>,
    /// Historique persiste des images deja affichees.
    state: state::State,
    /// Chemin du fichier d'etat (a cote de l'executable).
    state_path: PathBuf,
    /// Ensemble en memoire des images vues, pour des tests d'appartenance O(1).
    seen: HashSet<PathBuf>,
    /// Ensemble en memoire des images que le shell n'a pas su appliquer (illisibles).
    /// Exclues du compteur et de la rotation jusqu'a une reinitialisation complete.
    unreadable: HashSet<PathBuf>,
    /// Images non bannies scannees par dossier (parallele a config.folders),
    /// rempli au refresh ; sert au compteur vues/total sans relecture disque.
    folder_images: Vec<Vec<PathBuf>>,
    /// Cache des infos par dossier (vues/total) calcule une seule fois par frame
    /// quand folder_infos_dirty est vrai. Evite le double recomptage par frame.
    folder_infos: Vec<FolderInfo>,
    /// Vrai quand le cache folder_infos doit etre recalcule (mutation de seen
    /// ou de folder_images depuis le dernier calcul).
    folder_infos_dirty: bool,
    running: bool,
    next_tick: Instant,
    status: String,
    interval_input: String,
    launch_at_startup: bool,
    /// Lot actuellement affiché (un chemin par moniteur).
    current_batch: Vec<PathBuf>,
    /// Lot précédemment affiché.
    previous_batch: Vec<PathBuf>,
    /// Lot affiché par le panneau de revue, le cas échéant.
    review: Option<ReviewKind>,
    /// Dimensions des ecrans au moment de l'ouverture de la revue (calcule une seule
    /// fois via COM a l'ouverture, reutilise a chaque frame pendant que la revue est ouverte).
    review_dims: Vec<String>,
    /// Largeur interieure de fenetre necessaire pour afficher la ligne la plus
    /// longue de la revue sans elision (mesuree pendant le rendu, voir ui.rs).
    /// Sert au dimensionnement automatique revue ouverte (closure `largeur`),
    /// bornee entre la largeur du mode et REVIEW_W. None avant le premier rendu.
    review_needed_w: Option<f32>,
    /// Cache des durees des videos affichees dans la revue, par chemin.
    /// Rempli a la demande (un seul appel COM par fichier, jamais par frame) :
    /// le lot courant peut changer pendant que la revue est ouverte (rotation,
    /// Fond suivant), un instantane indexe par position serait perime.
    /// Chaine vide si la propriete est indisponible. Vide a la fermeture.
    review_durations: std::collections::HashMap<PathBuf, String>,
    /// Gestionnaire de raccourcis globaux (None si init échoue).
    hotkeys: Option<hotkeys::HotkeyManager>,
    /// Actions dont l'enregistrement a échoué (conflit ou combo invalide).
    hotkey_conflicts: Vec<hotkeys::HotkeyAction>,
    /// Vrai une fois le handler GlobalHotKeyEvent installé (OnceCell).
    hotkey_handler_set: bool,
    /// Action en cours de capture (attend la prochaine touche pressée).
    capturing: Option<hotkeys::HotkeyAction>,
    /// Modificateurs sélectionnés dans l'UI de capture.
    capture_ctrl: bool,
    capture_alt: bool,
    capture_shift: bool,
    /// Touche Windows / Super (non remontée par egui, gérée via case à cocher).
    capture_win: bool,
    /// Filtre textuel de la liste des dossiers (non persiste).
    filter_input: String,
    /// Confirmation en attente pour "Tout retirer" (les dossiers).
    confirm_remove_all: bool,
    /// Panneau tri+filtre visible (bascule par le bouton Filtrer, non persiste).
    show_filter: bool,
    /// Page Parametres affichee a la place des panneaux habituels (non persiste,
    /// toujours false a l'ouverture de l'application).
    show_settings: bool,
    /// Vrai a l'init si `config.autoplay` est actif et que des dossiers sont
    /// configures : consomme au debut de la premiere frame de `update` pour
    /// demarrer la rotation (replique exactement l'action du bouton Demarrer).
    wants_autoplay: bool,
    /// Icone de zone de notification (None si creation echoue).
    tray: Option<tray::Tray>,
    /// Vrai quand l'utilisateur a demande a quitter (autorise la fermeture).
    quitting: bool,
    /// Vrai quand la fenetre est "masquee" (deplacee hors ecran). eframe ne tourne
    /// pas la boucle d'une fenetre reellement cachee (Visible(false)) : on garde
    /// donc la fenetre visible mais hors ecran pour que rotation et menu tray
    /// continuent de fonctionner en arriere-plan.
    hidden: bool,
    wants_tray_anchor: bool,
    /// Frames passees a attendre que l'ancrage tray soit effectivement
    /// observe (voir `ancrage_atteint`). Garde-fou : au-dela de
    /// TRAY_ANCHOR_MAX_FRAMES, on rend la main meme si l'OS n'a pas applique
    /// la position demandee.
    tray_anchor_frames: u8,
    /// Vrai apres un auto-resize : une fois la taille stabilisee, replace la
    /// fenetre dans la zone de travail (une section depliee en mode compact
    /// agrandit la fenetre vers le bas, qui sortirait sinon sous la barre des
    /// taches).
    wants_clamp: bool,
    /// Coin bas-droit (outer, points logiques) memorise au debut d'un
    /// auto-resize, restitue une fois la taille stabilisee : la fenetre
    /// grandit et retrecit par le haut et par la gauche, son coin bas-droit
    /// restant pose au meme endroit (au-dessus de la barre des taches, cote
    /// tray).
    clamp_anchor_br: Option<egui::Pos2>,
    last_auto_size: Option<egui::Vec2>,
    bottom_used_h: f32,
    central_used_h: f32,
    /// Garde mono-instance : conserve les handles vivants et reveille la fenetre
    /// quand une seconde instance est lancee.
    instance: instance::Primary,
    /// Sessions video actives (au plus une par ecran ; vide si aucune video ne tourne).
    videos: Vec<video::VideoSession>,
    /// Dernier etat envoye au tray (running, next_tick). Evite les appels
    /// set_icon/set_tooltip a chaque frame quand rien n'a change.
    tray_state_envoye: Option<(bool, Instant)>,
    /// Derniers ecrans actifs envoyes au tray pour les items de seek. Evite de
    /// reconstruire le menu a chaque frame quand rien n'a change.
    tray_ecrans_envoyes: Option<Vec<usize>>,
    /// Textures bitmap stitch (icone appli + icones +1/+10 min). None avant le premier
    /// rendu (egui::Context requis pour creer les textures).
    stitch_tex: Option<ui::StitchTextures>,
    /// Langue effective de l'interface : config.language si deja choisie,
    /// sinon locale systeme detectee au demarrage. Source unique pour l'UI et
    /// le tray, mise a jour par le selecteur de langue.
    lang: i18n::Lang,
    /// Derniere langue envoyee au tray (via `Tray::set_lang`). Meme cache que
    /// `tray_ecrans_envoyes` : evite de reconstruire le menu tray a chaque
    /// frame quand la langue n'a pas change.
    tray_lang_envoyee: Option<i18n::Lang>,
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
        let state = state::State::load(&state_path);
        let seen: HashSet<PathBuf> = state.seen.iter().cloned().collect();
        let unreadable: HashSet<PathBuf> = state.unreadable.iter().cloned().collect();
        let (dw, monitor_count) = match wallpaper::create_desktop_wallpaper() {
            Ok(pair) => pair,
            Err(e) => {
                rfd::MessageDialog::new()
                    .set_title(format!(
                        "Wallpaper Rotator - {}",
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
        Self {
            config,
            config_path,
            dw,
            monitor_count,
            playlist: None,
            state,
            state_path,
            seen,
            unreadable,
            folder_images: Vec::new(),
            folder_infos: Vec::new(),
            folder_infos_dirty: true,
            running: false,
            next_tick: Instant::now(),
            status: format!(
                "{monitor_count}{}",
                tr(lang, TrKey::StatutEcransDetectesSuffixe)
            ),
            interval_input,
            launch_at_startup,
            current_batch: Vec::new(),
            previous_batch: Vec::new(),
            review: None,
            review_dims: Vec::new(),
            review_needed_w: None,
            review_durations: std::collections::HashMap::new(),
            hotkeys: hk,
            hotkey_conflicts,
            hotkey_handler_set: false,
            capturing: None,
            capture_ctrl: false,
            capture_alt: false,
            capture_shift: true,
            capture_win: true,
            filter_input: String::new(),
            confirm_remove_all: false,
            show_filter: false,
            show_settings: false,
            wants_autoplay,
            tray: tray::Tray::new(monitor_count as usize, lang),
            quitting: false,
            hidden: start_hidden,
            // Lancement normal (fenetre visible) : ancrer en bas a droite,
            // comme une ouverture depuis le tray (choix utilisateur 2026-07-10).
            wants_tray_anchor: !start_hidden,
            tray_anchor_frames: 0,
            wants_clamp: false,
            clamp_anchor_br: None,
            last_auto_size: None,
            bottom_used_h: 0.0,
            central_used_h: 0.0,
            instance,
            videos: Vec::new(),
            tray_state_envoye: None,
            tray_ecrans_envoyes: None,
            stitch_tex: None,
            lang,
            tray_lang_envoyee: None,
        }
    }

    /// Masque la fenetre en la deplacant hors ecran (la boucle continue de tourner,
    /// contrairement a un vrai masquage qui figerait rotation et menu tray).
    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(OFFSCREEN_POS));
        self.hidden = true;
    }

    /// Ramene la fenetre a l'ecran (position memorisee) et lui donne le focus.
    fn show_from_tray(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.hidden = false;
        self.last_auto_size = None;
        // OuterPosition differe jusqu'a ce que l'auto-sizing ait stabilise la taille
        // (wants_tray_anchor = true). Si on positionnait ici, la taille courante
        // (hors-ecran) pourrait ne pas correspondre a la taille finale.
        self.wants_tray_anchor = true;
        self.tray_anchor_frames = 0;
    }

    /// Logique commune de fermeture demandee par l'utilisateur (bouton Quitter
    /// dans la fenetre ou menu tray) : coupe la rotation avant tout tick
    /// supplementaire, passe tous les ecrans au noir, tue les videos, puis
    /// ferme la fenetre. `cause` alimente le log de diagnostic pour distinguer
    /// l'origine du clic.
    pub(crate) fn action_quitter(&mut self, ctx: &egui::Context, cause: &str) {
        self.running = false;
        diag::log(&format!("running=false cause={cause}"));
        // Noircir AVANT de tuer les videos (meme ordre que Blackout) : le noir
        // se pose sous les hotes mpv encore vivants, leur destruction revele
        // alors du noir sur chaque ecran au lieu de laisser un etat depareille
        // (noir.png sur les ecrans video, derniere image sur les autres).
        self.blacken_all_screens();
        self.kill_all_videos();
        self.quitting = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Ouvre le dialogue natif de selection de dossiers (multi) et ajoute les resultats.
    fn pick_folders(&mut self) {
        if let Some(folders) = rfd::FileDialog::new().pick_folders() {
            // HashSet des chemins deja presents (minuscules) : test O(1) au lieu
            // d'un scan lineaire par dossier ajoute.
            let mut existing: HashSet<String> = self
                .config
                .folders
                .iter()
                .map(|f| f.to_string_lossy().to_lowercase())
                .collect();
            let mut changed = false;
            for folder in folders {
                let lower = folder.to_string_lossy().to_lowercase();
                // existing.insert renvoie false si la cle etait deja presente :
                // deduplique aussi les doublons dans la selection courante.
                if existing.insert(lower) {
                    self.config.folders.push(folder);
                    changed = true;
                }
            }
            if changed {
                self.persist();
                // Nouveau dossier visible immediatement dans la liste (0/0
                // tant que Rafraichir n'a pas scanne) : invalider le cache.
                self.folder_infos_dirty = true;
            }
        }
    }

    /// Synchronise `state.seen` depuis l'ensemble en memoire et sauvegarde
    /// l'etat. Tout echec d'ecriture est signale dans la barre de statut.
    fn persist_state(&mut self) {
        let mut seen: Vec<PathBuf> = self.seen.iter().cloned().collect();
        seen.sort();
        self.state.seen = seen;
        let mut unreadable: Vec<PathBuf> = self.unreadable.iter().cloned().collect();
        unreadable.sort();
        self.state.unreadable = unreadable;
        if let Err(e) = self.state.save(&self.state_path) {
            self.status = format!("{}{e}", tr(self.lang, TrKey::PrefixeErreurSauvegardeEtat));
        }
    }

    /// Sauvegarde la config et signale tout echec dans la barre de statut.
    fn persist(&mut self) {
        if let Err(e) = self.config.save(&self.config_path) {
            self.status = format!("{}{e}", tr(self.lang, TrKey::PrefixeErreurSauvegardeConfig));
        }
    }

    /// Reconstruit le cache folder_infos depuis folder_images et seen.
    /// Appelee au debut d'update() quand folder_infos_dirty est vrai.
    fn rebuild_folder_infos(&mut self) {
        self.folder_infos = self
            .config
            .folders
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let images = self.folder_images.get(i);
                let total = images.map(|v| v.len()).unwrap_or(0);
                let vues = images
                    .map(|v| v.iter().filter(|p| self.seen.contains(*p)).count())
                    .unwrap_or(0);
                FolderInfo {
                    chemin: f.display().to_string(),
                    vues,
                    total,
                }
            })
            .collect();
        self.folder_infos_dirty = false;
    }

    /// (Re)scanne les dossiers et reconstruit la playlist avec les seules images
    /// non bannies et non vues. Met a jour le cache par dossier, purge de
    /// l'historique les images qui ont disparu, puis fixe le statut.
    fn refresh(&mut self) {
        let banned = &self.config.banned;
        let unreadable = &self.unreadable;
        let recursive = self.config.recursive;

        // Scan par dossier : conserve la correspondance pour le compteur UI.
        // On ecarte les bannies et les illisibles : elles ne comptent ni dans le
        // total affiche, ni dans la rotation. Un dossier dont il ne reste que des
        // illisibles atteint donc bien "epuise" au lieu de rester bloque.
        let mut all: Vec<PathBuf> = Vec::new();
        self.folder_images = self
            .config
            .folders
            .iter()
            .map(|folder| {
                let imgs: Vec<PathBuf> = scan_folders(std::slice::from_ref(folder), recursive)
                    .into_iter()
                    .filter(|p| !banned.contains(p) && !unreadable.contains(p))
                    .collect();
                all.extend(imgs.iter().cloned());
                imgs
            })
            .collect();

        // Purge des chemins disparus dans les trois listes persistantes (bannies,
        // vues, illisibles). Garde-fou disque debranche : une entree n'est retiree
        // que si sa racine configuree est encore presente sur le disque ; une
        // racine momentanement absente (disque externe debranche) laisse ses
        // entrees intactes, voir folders::chemins_a_purger.
        let racines = self.config.folders.clone();
        let racine_existe = |p: &Path| p.is_dir();
        let fichier_existe = |p: &Path| p.exists();

        let banned_purge = folders::chemins_a_purger(
            &self.config.banned,
            &racines,
            &racine_existe,
            &fichier_existe,
        );
        let banned_changed = !banned_purge.is_empty();
        if banned_changed {
            self.config.banned.retain(|p| !banned_purge.contains(p));
        }

        let seen_vec: Vec<PathBuf> = self.seen.iter().cloned().collect();
        let seen_purge =
            folders::chemins_a_purger(&seen_vec, &racines, &racine_existe, &fichier_existe);
        let seen_changed = !seen_purge.is_empty();
        for p in &seen_purge {
            self.seen.remove(p);
        }

        let unreadable_vec: Vec<PathBuf> = self.unreadable.iter().cloned().collect();
        let unreadable_purge =
            folders::chemins_a_purger(&unreadable_vec, &racines, &racine_existe, &fichier_existe);
        let unreadable_changed = !unreadable_purge.is_empty();
        for p in &unreadable_purge {
            self.unreadable.remove(p);
        }

        if banned_changed {
            self.persist();
        }
        if seen_changed || unreadable_changed {
            self.persist_state();
        }
        if seen_changed {
            self.folder_infos_dirty = true;
        }
        let nb_banned = banned_purge.len();
        let nb_seen = seen_purge.len();
        let nb_unreadable = unreadable_purge.len();
        if nb_banned + nb_seen + nb_unreadable > 0 {
            diag::log(&format!(
                "purge refresh: {nb_banned} bannies, {nb_seen} vues, {nb_unreadable} illisibles"
            ));
        }

        // Images encore a voir = scannees, non vues.
        let unseen: Vec<PathBuf> = all
            .iter()
            .filter(|p| !self.seen.contains(*p))
            .cloned()
            .collect();
        let total = all.len();
        let remaining = unseen.len();
        self.playlist = Some(Playlist::new(unseen));
        diag::log(&format!("refresh: {total} medias, {remaining} non vus"));

        // Ne rien poser sur les ecrans ici : un ecran noir volontaire
        // (epuisement, Blackout) doit rester noir pendant un Rafraichir ou un
        // ajout de dossiers. Les fonds ne changent qu'au moment ou un lot est
        // reellement applique (voir apply_batch_on).

        // folder_images et seen ont pu changer : invalider le cache.
        self.folder_infos_dirty = true;

        self.status = match rotation_status(total, remaining) {
            RotationStatus::NoImages => tr(self.lang, TrKey::StatutAucuneImage).to_owned(),
            RotationStatus::AllSeen => tr(self.lang, TrKey::StatutToutesVues).to_owned(),
            RotationStatus::Remaining(n) => {
                format!("{n}{}", tr(self.lang, TrKey::StatutImagesAVoirSuffixe))
            }
        };
    }

    /// Calcule les dimensions de chaque ecran (appel COM), retourne un Vec<String>
    /// de la forme "WxH" pour les n premiers ecrans. Appele une seule fois a
    /// l'ouverture de la revue ; le resultat est cache dans review_dims.
    fn compute_review_dims(&self, n: usize) -> Vec<String> {
        (0..n)
            .map(|i| {
                wallpaper::monitor_rect(&self.dw, i as u32)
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
        self.review_durations
            .entry(path.to_path_buf())
            .or_insert_with(|| {
                shellops::media_duration_secs(path)
                    .map(rotation::format_duration)
                    .unwrap_or_default()
            })
            .clone()
    }

    /// Réenregistre les raccourcis depuis la config et sauvegarde.
    fn reapply_hotkeys(&mut self) {
        if let Some(mgr) = self.hotkeys.as_mut() {
            self.hotkey_conflicts = mgr.apply(&self.config.hotkeys);
        }
        self.persist();
    }

    /// Traite une action issue d'un raccourci global.
    fn handle_hotkey(&mut self, action: hotkeys::HotkeyAction, ctx: &egui::Context) {
        use hotkeys::HotkeyAction::*;
        match action {
            ReviewCurrent => {
                self.review_dims = self.compute_review_dims(self.current_batch.len());
                self.review = Some(ReviewKind::Current);
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            ReviewPrevious => {
                self.review_dims = self.compute_review_dims(self.previous_batch.len());
                self.review = Some(ReviewKind::Previous);
            }
            Next => {
                self.action_next();
            }
            Previous => {
                self.action_previous();
            }
            Pause => {
                self.running = !self.running;
                diag::log(&format!("running={} cause=hotkey pause", self.running));
                if !self.running {
                    self.kill_all_videos();
                }
            }
            ToggleWindow => {
                if self.hidden {
                    self.show_from_tray(ctx);
                } else {
                    self.hide_to_tray(ctx);
                }
            }
        }
    }

    /// Avance la lecture de la video sur l'ecran `screen` de `secs` secondes
    /// (best effort, no-op si aucune session ne tourne sur cet ecran).
    pub(crate) fn seek_video_on(&self, screen: usize, secs: i64) {
        for v in &self.videos {
            if v.screen == screen {
                v.seek(secs);
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Auto-play au lancement : consomme le drapeau une seule fois, a la
        // premiere frame, en repliquant exactement l'action du bouton
        // Demarrer/Arreter (voir ui_panneau_bas).
        if self.wants_autoplay {
            self.wants_autoplay = false;
            self.running = true;
            diag::log("running=true cause=autoplay");
            if self.playlist.is_none() {
                self.refresh();
            }
            self.apply_next();
            self.rearm_timer();
        }

        // Applique la préférence de thème (clair / sombre / suivi système).
        ctx.set_theme(egui::ThemePreference::from(self.config.theme));

        // Installe les handlers une seule fois (OnceCell interne).
        // NB : fontes et style sont installes dans la closure de run_native,
        // avant la premiere frame (voir main).
        if !self.hotkey_handler_set {
            if let Some(mgr) = self.hotkeys.as_ref() {
                mgr.install_handler(ctx.clone());
            }
            if let Some(t) = self.tray.as_ref() {
                t.install_handler(ctx.clone());
            }
            self.instance.install_waker(ctx.clone());
            self.hotkey_handler_set = true;
        }

        // Draine les raccourcis en attente et dispatch.
        let actions: Vec<hotkeys::HotkeyAction> =
            self.hotkeys.as_ref().map(|m| m.poll()).unwrap_or_default();
        for action in actions {
            self.handle_hotkey(action, ctx);
        }

        // Draine et dispatch les actions du menu tray.
        let tray_actions: Vec<tray::TrayAction> =
            self.tray.as_ref().map(|t| t.poll()).unwrap_or_default();
        for action in tray_actions {
            match action {
                tray::TrayAction::Next => {
                    self.action_next();
                }
                tray::TrayAction::Previous => {
                    self.action_previous();
                }
                tray::TrayAction::Seek { screen, secs } => {
                    self.seek_video_on(screen, secs);
                }
                tray::TrayAction::StartStop => {
                    self.running = !self.running;
                    diag::log(&format!("running={} cause=tray startstop", self.running));
                    if self.running {
                        if self.playlist.is_none() {
                            self.refresh();
                        }
                        self.apply_next();
                        self.rearm_timer();
                    } else {
                        // On passe a l'arret : ecrans au noir, images statiques
                        // comprises, puis tuer la video active (meme ordre que
                        // Blackout : la destruction des hotes revele du noir).
                        self.blacken_all_screens();
                        self.kill_all_videos();
                    }
                }
                tray::TrayAction::Pause => {
                    self.running = !self.running;
                    diag::log(&format!("running={} cause=tray pause", self.running));
                    if !self.running {
                        self.kill_all_videos();
                    }
                }
                tray::TrayAction::ReviewCurrent => {
                    self.review_dims = self.compute_review_dims(self.current_batch.len());
                    self.review = Some(ReviewKind::Current);
                    self.show_from_tray(ctx);
                }
                tray::TrayAction::Show => {
                    self.show_from_tray(ctx);
                }
                tray::TrayAction::Blackout => {
                    // Arreter la rotation AVANT la mise au noir : sinon un
                    // tick du au meme moment re-applique un lot dans cette
                    // meme frame (le bloc timer tourne apres ce dispatch) et
                    // annule l'ecran noir juste avant de quitter.
                    self.running = false;
                    diag::log("running=false cause=blackout");
                    // Noircir AVANT de tuer les videos : le noir se pose
                    // derriere les fenetres hotes encore visibles, leur
                    // destruction revele alors du noir (pas l'ancienne image).
                    self.blacken_all_screens();
                    self.kill_all_videos();
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                tray::TrayAction::Quit => {
                    // Meme protection que Blackout : plus aucun tick ne doit
                    // s'appliquer une fois la fermeture demandee.
                    self.action_quitter(ctx, "quit");
                }
            }
        }

        // Reveil demande par une seconde instance : ramener la fenetre.
        if self.instance.take_show_request() {
            self.show_from_tray(ctx);
        }

        // Fermeture (X) ou minimisation -> masquer dans le tray (sauf si on quitte).
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
        }
        if !self.hidden && ctx.input(|i| i.viewport().minimized == Some(true)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            self.hide_to_tray(ctx);
        }

        // Capture de touche pour redéfinir un raccourci : lit la prochaine
        // Event::Key pressée et construit la chaîne combo.
        if self.capturing.is_some() {
            let pressed_code: Option<&'static str> = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key {
                        key, pressed: true, ..
                    } => hotkeys::egui_key_to_code(*key),
                    _ => None,
                })
            });
            if let Some(code) = pressed_code {
                let combo = hotkeys::build_combo_str(
                    self.capture_ctrl,
                    self.capture_alt,
                    self.capture_shift,
                    self.capture_win,
                    code,
                );
                if let Some(action) = self.capturing.take() {
                    match action {
                        hotkeys::HotkeyAction::ReviewCurrent => {
                            self.config.hotkeys.review_current = combo;
                        }
                        hotkeys::HotkeyAction::ReviewPrevious => {
                            self.config.hotkeys.review_previous = combo;
                        }
                        hotkeys::HotkeyAction::Next => {
                            self.config.hotkeys.next = combo;
                        }
                        hotkeys::HotkeyAction::Previous => {
                            self.config.hotkeys.previous = combo;
                        }
                        hotkeys::HotkeyAction::Pause => {
                            self.config.hotkeys.pause = combo;
                        }
                        hotkeys::HotkeyAction::ToggleWindow => {
                            self.config.hotkeys.window = combo;
                        }
                    }
                    self.reapply_hotkeys();
                }
            }
        }

        // Timer : on n'agit que si l'instant prévu est dépassé. Jamais quand
        // la fermeture est engagée (ceinture : running est deja remis a false
        // par Blackout/Quit, mais aucun lot ne doit partir apres un ecran noir
        // de sortie).
        if self.running && !self.quitting && Instant::now() >= self.next_tick {
            self.apply_next();
            self.rearm_timer();
        }

        // Mise a jour des items de seek du menu tray : ne doivent lister que
        // les ecrans actifs (connectes ET non exclus par l'utilisateur), et
        // se mettre a jour quand cette liste change (case "Utiliser l'ecran N"
        // dans les Parametres, branchement/debranchement d'ecran).
        let actifs =
            indices_ecrans_actifs(self.monitor_count as usize, |i| self.ecran_utilisable(i));
        if self.tray_ecrans_envoyes.as_deref() != Some(actifs.as_slice()) {
            if let Some(t) = self.tray.as_mut() {
                t.set_ecrans_actifs(&actifs);
            }
            self.tray_ecrans_envoyes = Some(actifs);
        }

        // Mise a jour de la langue du menu tray si elle a change (selecteur de
        // langue) : retexte tous les items conserves et reconstruit les items
        // de seek dans la nouvelle langue (Tray::set_lang). Le cache ne
        // connait pas le prochain fond exact (donnee qui vit dans App, pas
        // dans Tray) : on invalide tray_state_envoye pour forcer le
        // set_state qui suit a rafraichir le tooltip avec la bonne heure.
        if self.tray_lang_envoyee != Some(self.lang) {
            if let Some(t) = self.tray.as_mut() {
                t.set_lang(self.lang);
            }
            self.tray_lang_envoyee = Some(self.lang);
            self.tray_state_envoye = None;
        }

        // Mise a jour de l'icone et du tooltip tray si l'etat a change.
        // On compare (running, next_tick) : tout changement de bascule ou de
        // rearmement du timer est couvert sans toucher aux blocs individuels.
        if self.tray_state_envoye != Some((self.running, self.next_tick)) {
            if let Some(t) = self.tray.as_mut() {
                let prochain = if self.running {
                    let remaining = self.next_tick.saturating_duration_since(Instant::now());
                    Some(heure_locale_dans(remaining.as_secs()))
                } else {
                    None
                };
                t.set_state(self.running, prochain, self.lang);
            }
            self.tray_state_envoye = Some((self.running, self.next_tick));
        }

        // Sommeil réel : egui est event-driven. En rotation, on programme un
        // unique réveil a l'instant exact du prochain tick (et non un réveil par
        // seconde) : la boucle dort entièrement entre deux changements de fond.
        // Les raccourcis et le menu tray réveillent la boucle en cross-thread,
        // donc la réactivité reste intacte malgré l'absence de réveil périodique.
        if self.running {
            let remaining = self.next_tick.saturating_duration_since(Instant::now());
            ctx.request_repaint_after(remaining);
        }

        // Fin de video detectee entre deux ticks : remplacer immediatement
        // les seuls ecrans liberes, sans attendre le prochain tick ni faire
        // tourner les autres ecrans en avance (leur cadence est inchangee).
        // MEME rotation arretee : un "Fond suivant" manuel peut lancer des
        // videos avec running=false ; sans ce nettoyage, la session terminee
        // resterait dans self.videos et son hote (pinceau noir, mpv sorti)
        // couvrirait l'ecran en noir indefiniment.
        if !self.videos.is_empty() {
            let mut liberes: Vec<usize> = Vec::new();
            let mut unreadable_ajoute = false;
            for v in self.videos.iter_mut() {
                // Watchdog de fenetre : mpv reste vivant sans jamais creer sa
                // fenetre enfant dans l'hote (I/O bloquee sur un fichier
                // devenu illisible, dossier supprime pendant la lecture). Le
                // watchdog de duree (is_overdue ci-dessous) ne peut pas tirer
                // dans ce cas car la duree Shell est inconnue (None). Le
                // fichier n'a jamais rien affiche : il est exclu de la
                // rotation.
                if v.is_fenetre_manquante() {
                    let nom = v
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    diag::log(&format!(
                        "watchdog fenetre: kill {nom} ecran {} elapsed={}s (aucune fenetre mpv dans l'hote)",
                        v.screen,
                        v.elapsed().as_secs()
                    ));
                    self.unreadable.insert(v.path.clone());
                    unreadable_ajoute = true;
                    v.kill();
                }
                // Watchdog : mpv depassant la duree connue du fichier + marge est
                // repute bloque (fichier aux metadonnees cassees, demuxer qui ne
                // sort jamais) : on le tue, ce qui rend finished_success Some et
                // libere l'ecran ci-dessous. elapsed > marge (30 s) > seuil
                // failed_fast (10 s) : la video n'est PAS marquee unreadable.
                if v.is_overdue() {
                    let nom = v
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    diag::log(&format!(
                        "watchdog: kill {nom} ecran {} elapsed={}s duree={:?}s",
                        v.screen,
                        v.elapsed().as_secs(),
                        v.duration_secs()
                    ));
                    v.kill();
                }
                if v.finished_success().is_some() {
                    diag::log(&format!("video terminee ecran {}", v.screen));
                    liberes.push(v.screen);
                }
            }
            if !liberes.is_empty() {
                self.apply_batch_on(Some(&liberes));
            }
            if unreadable_ajoute {
                self.persist_state();
            }
        }

        // Pendant une video : filet de securite du z-order de la fenetre hote.
        // Le mecanisme principal est le hook WinEvent installe par VideoSession
        // (re-raise en quelques ms des que explorer recree le WorkerW du fond,
        // Windows 11 24H2+). Ce reveil a 250 ms couvre les cas ou le hook n'a
        // pas pu s'installer ou raterait un evenement ; raise() est desormais
        // no-op si l'hote est deja bien place, le cout est marginal. Il sert
        // aussi de scrutation des fins de video pour le bloc ci-dessus.
        if !self.videos.is_empty() {
            for v in &self.videos {
                v.raise();
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        // Barre de titre : outer - inner. Fallback 32 px si viewports pas encore remplis.
        let title_bar_h = ctx.input(|i| {
            i.viewport()
                .outer_rect
                .zip(i.viewport().inner_rect)
                .map(|(o, r)| (o.height() - r.height()).max(0.0))
                .unwrap_or(32.0)
        });

        // Mise a jour du cache des compteurs vues/total si necessaire.
        // Fait avant les panneaux pour eviter un emprunt mutable pendant les closures UI.
        if self.folder_infos_dirty {
            self.rebuild_folder_infos();
        }

        // Appel systeme unique par frame : RECT est Copy, reutilise aux deux
        // endroits qui en ont besoin (list_max_h et auto-sizing fenetre).
        let work_area = work_area_rect();

        if self.show_settings {
            self.ui_page_parametres(ctx);
        } else {
            self.ui_panneau_bas(ctx);
            self.ui_panneau_central(ctx, work_area, title_bar_h);
        }

        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if !self.hidden && !is_maximized {
            let work = work_area;
            let ppp = ctx.pixels_per_point();
            let bordure = compensation_ancrage(ppp);
            let work_h = (work.bottom - work.top) as f32 / ppp;
            // max_h = zone de travail - barre de titre - marges : garantit que la
            // fenetre (inner + title_bar) tient dans la zone et que l'ancrage tray
            // ne produit pas de position negative.
            let max_h = (work_h - title_bar_h - TRAY_MARGIN * 2.0).max(WINDOW_MIN_H);
            // Revue ouverte : la fenetre s'ajuste a la ligne la plus longue de
            // la revue (review_needed_w, mesuree au rendu), entre la largeur du
            // mode et REVIEW_W bornee a la zone de travail -- lisible sans
            // redimensionnement manuel ni espace vide superflu.
            let work_w = (work.right - work.left) as f32 / ppp;
            let largeur = |base: f32| {
                if self.review.is_some() {
                    let cap = REVIEW_W.min(work_w - TRAY_MARGIN * 2.0).max(base);
                    self.review_needed_w.map_or(cap, |w| w.clamp(base, cap))
                } else {
                    base
                }
            };
            let desired = if self.config.compact {
                // Mode compact : la fenetre se retracte a la hauteur reellement
                // occupee par les deux panels (central + bas) plus les marges.
                let compact_h = (self.central_used_h + self.bottom_used_h + COMPACT_PADDING_H)
                    .min(max_h)
                    .max(WINDOW_MIN_H);
                egui::vec2(largeur(COMPACT_W), compact_h)
            } else {
                // Mode etendu : du HAUT au BAS de la zone de travail (retour
                // utilisateur 2026-07-19), quel que soit le nombre de dossiers.
                // inner = zone - barre de titre + compensation de bordure :
                // l'ancrage bas-droite (bas visible 2-3 px en dedans, valide au
                // point 11) remonte alors la barre de titre exactement au bord
                // haut. `desired` etant constant d'une frame a l'autre, un
                // redimensionnement manuel n'est pas combattu.
                let etendu_h = (work_h - title_bar_h + bordure).max(WINDOW_MIN_H);
                egui::vec2(largeur(WINDOW_MIN_W), etendu_h)
            };
            let size_stable = Some(desired) == self.last_auto_size;
            if !size_stable {
                let (outer, inner) =
                    ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));
                if !self.wants_clamp {
                    // Debut d'une sequence de resize : memorise le coin
                    // bas-droit actuel, il sera restitue une fois la taille
                    // stabilisee.
                    self.clamp_anchor_br = outer.map(|r| r.max);
                    self.wants_clamp = true;
                }
                // Position PREDITE envoyee dans la MEME frame que le resize
                // (taille outer estimee = inner desiree + decorations
                // mesurees) : la fenetre bouge en un seul mouvement au lieu
                // de deux (resize a la frame N, repositionnement a la frame
                // N+1, visiblement saccade). Les branches de stabilisation
                // ci-dessous restent comme correctif si la prediction differe
                // du resultat reel (arrondi DPI, contraintes de l'OS).
                let predicted = predicted_outer_size(desired, outer, inner, title_bar_h);
                let pos = if self.wants_tray_anchor {
                    Some(tray_anchor_pos_from_rect(
                        (work.right as f32 / ppp).round() as i32,
                        (work.bottom as f32 / ppp).round() as i32,
                        predicted,
                        bordure,
                    ))
                } else {
                    outer.map(|o| {
                        clamp_pos_to_work_area(
                            (work.left as f32 / ppp).round() as i32,
                            (work.top as f32 / ppp).round() as i32,
                            (work.right as f32 / ppp).round() as i32,
                            (work.bottom as f32 / ppp).round() as i32,
                            predicted,
                            pos_preserving_bottom_right(
                                egui::Rect::from_min_size(o.min, predicted),
                                self.clamp_anchor_br,
                            ),
                            bordure,
                        )
                    })
                };
                if let Some(pos) = pos {
                    if outer.is_none_or(|o| pos != o.min) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                    }
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(desired));
                self.last_auto_size = Some(desired);
            } else if self.wants_tray_anchor {
                // Taille stabilisee : outer_rect reflete la vraie hauteur finale.
                // On peut maintenant placer la fenetre avec precision. Le flag
                // n'est rendu que lorsque la position OBSERVEE atteint la cible
                // (voir `ancrage_atteint`) : le consommer des le premier envoi
                // laissait une course ou un changement tardif de `desired`
                // (mesure reelle de la barre de titre remplacant le fallback,
                // hauteurs compactes ou logo stabilises apres coup) re-entrait
                // dans la branche clamp avec un outer_rect encore a la position
                // d'avant l'ancrage, et la restaurait -- la fenetre repartait
                // la ou l'utilisateur l'avait laissee au lieu du coin bas-droit.
                let pos = tray_anchor_pos(ctx);
                let outer_min = ctx.input(|i| i.viewport().outer_rect).map(|r| r.min);
                if ancrage_atteint(outer_min, pos)
                    || self.tray_anchor_frames >= TRAY_ANCHOR_MAX_FRAMES
                {
                    self.wants_tray_anchor = false;
                    self.wants_clamp = false;
                    self.clamp_anchor_br = None;
                    self.tray_anchor_frames = 0;
                } else {
                    self.tray_anchor_frames = self.tray_anchor_frames.saturating_add(1);
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                    // Une frame supplementaire pour verifier que la position a pris.
                    ctx.request_repaint();
                }
            } else if self.wants_clamp {
                // Auto-resize stabilise (ex : section depliee ou repliee en
                // mode compact, revue ouverte ou fermee) : restitue le coin
                // bas-droit memorise (la fenetre grandit et retrecit par le
                // haut et par la gauche) puis clampe dans la zone de travail.
                self.wants_clamp = false;
                if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                    let pos = clamp_pos_to_work_area(
                        (work.left as f32 / ppp).round() as i32,
                        (work.top as f32 / ppp).round() as i32,
                        (work.right as f32 / ppp).round() as i32,
                        (work.bottom as f32 / ppp).round() as i32,
                        outer.size(),
                        pos_preserving_bottom_right(outer, self.clamp_anchor_br),
                        bordure,
                    );
                    if pos != outer.min {
                        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                    }
                }
                self.clamp_anchor_br = None;
            }
        }
    }
}

/// Calcule l'heure locale dans `secs` secondes a partir de maintenant.
///
/// Utilise GetLocalTime (Win32) pour obtenir l'heure locale courante, ajoute
/// `secs` secondes, et renvoie (heures, minutes) modulo 24h.
fn heure_locale_dans(secs: u64) -> (u32, u32) {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY : GetLocalTime n'a aucune precondition et renvoie la valeur directement.
    let st = unsafe { GetLocalTime() };
    let secondes_jour = (st.wHour as u64) * 3600 + (st.wMinute as u64) * 60 + (st.wSecond as u64);
    let total = (secondes_jour + secs) % 86400;
    ((total / 3600) as u32, ((total % 3600) / 60) as u32)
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
        "Wallpaper Rotator",
        options,
        Box::new(move |cc| {
            // Fontes installees AVANT la premiere frame : ctx.set_fonts ne prend
            // effet qu'au debut de la frame suivante, or la famille "accent"
            // (libelles Ecran/Theme) est utilisee des le premier rendu — l'installer
            // dans update() paniquerait ("not bound to any fonts").
            crate::ds::install_fonts(&cc.egui_ctx);
            crate::ds::apply_style(&cc.egui_ctx);
            Ok(Box::new(App::new(start_hidden, primary)))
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
