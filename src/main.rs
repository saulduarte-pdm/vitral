//! Wallpaper Rotator — rotation discrète de fonds d'écran multiécran.
//!
//! Conçu pour une machine de MAO : aucune boucle CPU active pendant l'attente
//! (egui dort via `request_repaint_after`), aucune activité disque entre deux
//! ticks, aucune image chargée en RAM (décodage délégué au shell Windows).

#![windows_subsystem = "windows"] // pas de console au lancement

mod config;
mod ds;
mod folders;
mod hotkeys;
mod instance;
mod scanner;
mod shellops;
mod startup;
mod state;
mod tray;
mod video;
mod wallpaper;
mod workerw;

use config::{Config, FolderSort, Hotkeys, ThemeMode, MIN_INTERVAL_SECS};
use scanner::{scan_folders, Playlist};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::IDesktopWallpaper;

use crate::ds::*;
use crate::folders::{ordre_bans, ordre_dossiers, FolderInfo};

/// Nombre maximal de tentatives de tirage par ecran dans plan_batch et replace_on_screen.
///
/// Garde-fou contre les boucles quasi-infinies quand la playlist ne contient que
/// des videos deferrees ou des chemins inacceptables.
const MAX_TENTATIVES_TIRAGE: usize = 1024;

/// Quel lot le panneau de revue affiche.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReviewKind {
    Current,
    Previous,
}

/// Resultat de l'evaluation de l'etat de rotation, pour le libelle de statut.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RotationStatus {
    /// Aucune image scannee (dossiers vides ou non rafraichis).
    NoImages,
    /// Des images existent mais toutes ont deja ete vues.
    AllSeen,
    /// Nombre d'images encore non vues a proposer.
    Remaining(usize),
}

/// Determine l'etat de rotation a partir du total d'images scannees (hors
/// bannies) et du nombre d'images non encore vues. Fonction pure (testable).
fn rotation_status(total: usize, unseen: usize) -> RotationStatus {
    if total == 0 {
        RotationStatus::NoImages
    } else if unseen == 0 {
        RotationStatus::AllSeen
    } else {
        RotationStatus::Remaining(unseen)
    }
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
    last_auto_size: Option<egui::Vec2>,
    bottom_used_h: f32,
    /// Garde mono-instance : conserve les handles vivants et reveille la fenetre
    /// quand une seconde instance est lancee.
    instance: instance::Primary,
    /// Sessions video actives (au plus une par ecran ; vide si aucune video ne tourne).
    videos: Vec<video::VideoSession>,
}

/// Position hors ecran (valeur utilisee par Windows pour les fenetres masquees).
const OFFSCREEN_POS: egui::Pos2 = egui::pos2(-32000.0, -32000.0);

fn tray_anchor_pos_from_rect(
    work_right: i32,
    work_bottom: i32,
    win_size: egui::Vec2,
) -> egui::Pos2 {
    egui::pos2(
        work_right as f32 - win_size.x - TRAY_MARGIN,
        work_bottom as f32 - win_size.y - TRAY_MARGIN,
    )
}

fn work_area_rect() -> windows::Win32::Foundation::RECT {
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut rect = windows::Win32::Foundation::RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(std::ptr::addr_of_mut!(rect) as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    rect
}

fn tray_anchor_pos(ctx: &egui::Context) -> egui::Pos2 {
    let work = work_area_rect();
    let ppp = ctx.pixels_per_point();
    let win_size = ctx
        .input(|i| i.viewport().outer_rect.map(|r| r.size()))
        .unwrap_or(egui::vec2(WINDOW_MIN_W, WINDOW_MIN_H));
    tray_anchor_pos_from_rect(
        (work.right as f32 / ppp).round() as i32,
        (work.bottom as f32 / ppp).round() as i32,
        win_size,
    )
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

/// Planifie le prochain lot de media a afficher (un par ecran dans `screens`).
///
/// Pour chaque ecran, tire un chemin via `draw()` :
/// - Si le chemin est une video et que `slots_restants == 0`, le chemin est
///   differe via `defer()` et on tente le tirage suivant pour cet ecran.
/// - Sinon, le chemin est accepte et ajoute au lot. Si c'est une video,
///   `slots_restants` est decremente.
///
/// `slots_video` indique le nombre de videos simultanees autorisees dans ce lot.
/// 0 = aucune video acceptee ; N = au plus N videos acceptees.
///
/// Garde-fou contre la boucle infinie : pour chaque ecran, le nombre de
/// tentatives est borne. Si tous les elements disponibles pour un ecran sont
/// des videos differees, on passe a l'ecran suivant avec un lot partiel. Ce
/// comportement est documente et attendu : le lot peut etre plus petit que
/// `screens.len()`.
///
/// Renvoie un Vec de (index_ecran, chemin). L'index correspond a l'element de
/// `screens`, pas a la position dans le lot.
fn plan_batch(
    draw: &mut dyn FnMut() -> Option<PathBuf>,
    defer: &mut dyn FnMut(PathBuf),
    is_video: &dyn Fn(&Path) -> bool,
    screens: &[usize],
    slots_video: usize,
) -> Vec<(usize, PathBuf)> {
    let mut lot: Vec<(usize, PathBuf)> = Vec::new();
    let mut slots_restants = slots_video;

    for &ecran in screens {
        // Borne : garde-fou conservateur, la boucle s'arrete en pratique bien
        // avant (epuisement de draw()).
        let mut tentatives = 0usize;
        loop {
            tentatives += 1;
            if tentatives > MAX_TENTATIVES_TIRAGE {
                // Garde-fou : trop de tentatives, on abandonne cet ecran.
                break;
            }
            let Some(chemin) = draw() else {
                // Source epuisee pour cet ecran.
                break;
            };
            if is_video(&chemin) && slots_restants == 0 {
                // Video refusee : differee pour un cycle ulterieur.
                defer(chemin);
                continue;
            }
            if is_video(&chemin) {
                slots_restants -= 1;
            }
            lot.push((ecran, chemin));
            break;
        }
    }
    lot
}

/// Calcule les ecrans a servir dans un lot.
///
/// Tous les ecrans (0..n) hors ecrans occupes par une video active,
/// eventuellement restreints a une liste d'ecrans demandes (`restrict`),
/// utilisee pour le remplacement immediat des seuls ecrans liberes en fin
/// de video, sans faire tourner les autres ecrans en avance.
fn ecrans_du_lot(
    n: usize,
    ecrans_video: &std::collections::HashSet<usize>,
    restrict: Option<&[usize]>,
) -> Vec<usize> {
    (0..n)
        .filter(|i| !ecrans_video.contains(i))
        .filter(|i| restrict.is_none_or(|r| r.contains(i)))
        .collect()
}

/// Construit le libelle d'affichage pour une entree du panneau de revue.
///
/// Format : "Ecran N (dims) -- [video] nom" si c'est une video,
///          "Ecran N (dims) -- nom" sinon.
fn review_label(screen: usize, dims: &str, path: &std::path::Path) -> String {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let prefix = if scanner::is_video(path) {
        "[video] "
    } else {
        ""
    };
    if dims.is_empty() {
        format!("Ecran {} -- {prefix}{name}", screen + 1)
    } else {
        format!("Ecran {} ({dims}) -- {prefix}{name}", screen + 1)
    }
}

impl App {
    /// Initialise l'app : instance wallpaper (COM déjà init), config chargée.
    /// `start_hidden` : la fenetre demarre hors ecran (lancement `--tray`).
    fn new(start_hidden: bool, instance: instance::Primary) -> Self {
        let config_path = config_path();
        let config = Config::load(&config_path);
        let state_path = state_path();
        let state = state::State::load(&state_path);
        let seen: HashSet<PathBuf> = state.seen.iter().cloned().collect();
        let unreadable: HashSet<PathBuf> = state.unreadable.iter().cloned().collect();
        let (dw, monitor_count) = match wallpaper::create_desktop_wallpaper() {
            Ok(pair) => pair,
            Err(e) => {
                rfd::MessageDialog::new()
                    .set_title("Wallpaper Rotator - erreur fatale")
                    .set_description(format!(
                        "Impossible d'initialiser le gestionnaire de fonds d'ecran \
                         Windows (IDesktopWallpaper). Verifiez que la session est \
                         interactive et que les pilotes graphiques fonctionnent \
                         correctement.\n\nDetail : {e}"
                    ))
                    .set_buttons(rfd::MessageButtons::Ok)
                    .show();
                std::process::exit(1);
            }
        };
        let interval_input = config.interval_secs.to_string();
        let launch_at_startup = startup::is_enabled();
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
            status: format!("{monitor_count} écran(s) détecté(s)"),
            interval_input,
            launch_at_startup,
            current_batch: Vec::new(),
            previous_batch: Vec::new(),
            review: None,
            review_dims: Vec::new(),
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
            tray: tray::Tray::new(),
            quitting: false,
            hidden: start_hidden,
            // Lancement normal (fenetre visible) : ancrer en bas a droite,
            // comme une ouverture depuis le tray (choix utilisateur 2026-07-10).
            wants_tray_anchor: !start_hidden,
            last_auto_size: None,
            bottom_used_h: 0.0,
            instance,
            videos: Vec::new(),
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
            self.status = format!("Erreur sauvegarde etat: {e}");
        }
    }

    /// Sauvegarde la config et signale tout echec dans la barre de statut.
    fn persist(&mut self) {
        if let Err(e) = self.config.save(&self.config_path) {
            self.status = format!("Erreur sauvegarde config: {e}");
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

        // Purge des orphelins : ne garder dans `seen` que des images encore
        // presentes au scan (fichier supprime ou dossier retire de la config).
        let present: HashSet<&PathBuf> = all.iter().collect();
        let before = self.seen.len();
        self.seen.retain(|p| present.contains(p));
        let seen_changed = self.seen.len() != before;

        // Purge des illisibles disparus du disque : `all` les exclut deja, donc on
        // teste l'existence du fichier (ensemble minuscule, cout negligeable).
        let before_unreadable = self.unreadable.len();
        self.unreadable.retain(|p| p.exists());
        let unreadable_changed = self.unreadable.len() != before_unreadable;

        if seen_changed || unreadable_changed {
            self.persist_state();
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

        // Ne rien poser sur les ecrans ici : un ecran noir volontaire
        // (epuisement, Blackout) doit rester noir pendant un Rafraichir ou un
        // ajout de dossiers. Les fonds ne changent qu'au moment ou un lot est
        // reellement applique (voir apply_batch_on).

        // folder_images et seen ont pu changer : invalider le cache.
        self.folder_infos_dirty = true;

        self.status = match rotation_status(total, remaining) {
            RotationStatus::NoImages => "Aucune image. Clique sur Rafraîchir.".into(),
            RotationStatus::AllSeen => "Toutes les images ont été vues. Recommencer ?".into(),
            RotationStatus::Remaining(n) => format!("{n} image(s) à voir"),
        };
    }

    /// Tue toutes les sessions video actives (mpv + fenetre hote).
    /// Utilisee pour : pause, quit, Fond suivant global, ecran noir global.
    fn kill_all_videos(&mut self) {
        for mut v in self.videos.drain(..) {
            v.kill();
        }
    }

    /// Tue la session video sur l'ecran `screen` si elle existe.
    /// Utilisee pour : ban et recyclage d'une video sur un ecran precis.
    /// Note : swap_remove est utilise pour l'efficacite ; l'ordre du Vec n'est
    /// pas significatif.
    fn kill_video_on_screen(&mut self, screen: usize) {
        if let Some(pos) = self.videos.iter().position(|v| v.screen == screen) {
            let mut session = self.videos.swap_remove(pos);
            session.kill();
        }
    }

    /// Passe au noir chaque ecran de `ecrans` qui affiche encore un media.
    ///
    /// Utilise quand le stock est epuise pour ces ecrans (typiquement pendant
    /// une longue video) : l'ecran ne doit pas rester fige sur sa derniere
    /// image. Le chemin vide dans current_batch marque un ecran deja noir
    /// (meme convention qu'au demarrage), ce qui rend l'appel idempotent et
    /// evite de re-poser le noir a chaque tick.
    fn blacken_screens(&mut self, ecrans: &[usize]) {
        let Some(noir) = black_image_path() else {
            return;
        };
        for &ecran in ecrans {
            if ecran >= self.current_batch.len() || self.current_batch[ecran].as_os_str().is_empty()
            {
                continue;
            }
            if wallpaper::set_wallpaper(&self.dw, ecran as u32, &noir).is_ok() {
                let old = std::mem::replace(&mut self.current_batch[ecran], PathBuf::new());
                if ecran < self.previous_batch.len() {
                    self.previous_batch[ecran] = old;
                }
            }
        }
    }

    /// Passe TOUS les ecrans au noir en posant l'image noire sur chacun.
    ///
    /// Contrairement a Enable(false) -- un etat volatil que Windows annule
    /// (nouvelle instance IDesktopWallpaper au lancement suivant, transitions)
    /// en re-affichant les dernieres images memorisees -- une image noire
    /// posee comme fond est un etat persistant : l'ecran reste noir apres
    /// redemarrage de l'app comme de la session.
    fn blacken_all_screens(&mut self) {
        let Some(noir) = black_image_path() else {
            return;
        };
        let n = self.monitor_count as usize;
        if self.current_batch.len() < n {
            self.current_batch.resize(n, PathBuf::new());
        }
        if self.previous_batch.len() < n {
            self.previous_batch.resize(n, PathBuf::new());
        }
        for ecran in 0..n {
            if wallpaper::set_wallpaper(&self.dw, ecran as u32, &noir).is_ok() {
                let old = std::mem::replace(&mut self.current_batch[ecran], PathBuf::new());
                self.previous_batch[ecran] = old;
            }
        }
    }

    /// Applique un media (image ou video) sur l'ecran `ecran`.
    ///
    /// Gere les deux branches (video via mpv+WorkerW, image via IDesktopWallpaper)
    /// avec la meme tenue de seen/current_batch/previous_batch/unreadable
    /// qu'avant l'extraction. Renvoie Some(message) en cas d'echec, None si succes.
    fn apply_media_on(&mut self, ecran: usize, chemin: &std::path::Path) -> Option<String> {
        if scanner::is_video(chemin) {
            // Poser le noir comme fond STATIQUE de l'ecran avant de creer
            // l'hote : explorer recree le WorkerW du fond de facon
            // asynchrone (chaque set_wallpaper, creation d'hote) et le
            // reinsere au-dessus des hotes ; le hook re-raise en quelques
            // ms mais une ou deux frames passent. Avec un fond statique
            // noir, ces revelations transitoires sont invisibles au lieu
            // de flasher l'ancienne image restee sous la video.
            if let Some(noir) = black_image_path() {
                let _ = wallpaper::set_wallpaper(&self.dw, ecran as u32, &noir);
            }
            // Lancer la video via mpv + WorkerW.
            let mpv = video::mpv_path();
            let rect = wallpaper::monitor_rect(&self.dw, ecran as u32);
            match (mpv, rect) {
                (Some(mpv_exe), Ok(rect)) => match workerw::create_host(rect) {
                    Ok(host) => match video::VideoSession::spawn(&mpv_exe, chemin, host, ecran) {
                        Ok(session) => {
                            self.videos.push(session);
                            self.seen.insert(chemin.to_path_buf());
                            self.folder_infos_dirty = true;
                            if ecran < self.current_batch.len() {
                                let old = std::mem::replace(
                                    &mut self.current_batch[ecran],
                                    chemin.to_path_buf(),
                                );
                                if ecran < self.previous_batch.len() {
                                    self.previous_batch[ecran] = old;
                                }
                            }
                            None
                        }
                        Err(e) => {
                            workerw::destroy_host(host);
                            Some(format!("Lancement mpv echoue : {e}"))
                        }
                    },
                    Err(e) => Some(format!("WorkerW create_host echoue : {e}")),
                },
                (None, _) => {
                    self.unreadable.insert(chemin.to_path_buf());
                    Some("mpv.exe introuvable a cote de l'executable".into())
                }
                (_, Err(e)) => Some(format!("monitor_rect echoue : {e}")),
            }
        } else {
            // Appliquer une image via IDesktopWallpaper (comportement existant inchange).
            match wallpaper::set_wallpaper(&self.dw, ecran as u32, chemin) {
                Ok(()) => {
                    self.seen.insert(chemin.to_path_buf());
                    self.folder_infos_dirty = true;
                    if ecran < self.current_batch.len() {
                        let old =
                            std::mem::replace(&mut self.current_batch[ecran], chemin.to_path_buf());
                        if ecran < self.previous_batch.len() {
                            self.previous_batch[ecran] = old;
                        }
                    }
                    None
                }
                Err(wallpaper::SetError::Image(e)) => {
                    self.unreadable.insert(chemin.to_path_buf());
                    Some(e.to_string())
                }
                Err(wallpaper::SetError::Monitor(e)) => Some(e.to_string()),
            }
        }
    }

    /// Applique un batch de media (images et videos) immediatement, sur tous
    /// les ecrans libres.
    fn apply_next(&mut self) {
        self.apply_batch_on(None);
    }

    /// Redonne une duree pleine au timer de rotation (nouveau media = nouvel
    /// intervalle complet, y compris apres un "Fond suivant" manuel).
    fn rearm_timer(&mut self) {
        self.next_tick = Instant::now() + Duration::from_secs(self.config.interval_secs);
    }

    /// Applique un batch de media sur les ecrans libres, eventuellement
    /// restreints a `restrict` (remplacement immediat en fin de video).
    ///
    /// P4 partiel : l'ecran portant une video encore active est exclu du lot.
    /// A la fin de la video (finished_success), l'ecran repasse a un media ;
    /// une sortie de mpv en erreur rapide marque la video unreadable.
    fn apply_batch_on(&mut self, restrict: Option<&[usize]>) {
        // La topologie d'affichage a pu changer depuis le lancement (ecran
        // rallume/rebranche) : on relit le nombre de moniteurs a chaque rotation
        // plutot que de se fier au compte fige au demarrage.
        if let Ok(n) = wallpaper::monitor_count(&self.dw) {
            self.monitor_count = n;
        }

        // Redimensionner current_batch et previous_batch si monitor_count a change.
        let n = self.monitor_count as usize;
        if self.current_batch.len() != n {
            self.current_batch.resize(n, PathBuf::new());
        }
        if self.previous_batch.len() != n {
            self.previous_batch.resize(n, PathBuf::new());
        }

        // Extraire les sessions terminees SANS les detruire : leur fenetre
        // hote doit rester visible jusqu'a ce que le nouveau fond soit pose
        // derriere elle, sinon l'ancienne image de l'ecran serait revelee
        // (avec le fondu Windows) le temps du remplacement. Les hotes sont
        // detruits par le drop de `terminees` en sortie de fonction, une
        // fois le lot applique.
        let mut terminees: Vec<video::VideoSession> = Vec::new();
        let mut i = 0;
        while i < self.videos.len() {
            if self.videos[i].finished_success().is_some() {
                terminees.push(self.videos.swap_remove(i));
            } else {
                i += 1;
            }
        }
        for v in &mut terminees {
            // try_wait met le statut en cache : ce second appel est fiable.
            let succes = v.finished_success().unwrap_or(false);
            if video::failed_fast(succes, v.elapsed()) {
                self.unreadable.insert(v.path.clone());
                self.persist_state();
            }
        }

        // Les ecrans portant une video encore active sont exclus du lot de ce tick.
        let ecrans_video: std::collections::HashSet<usize> =
            self.videos.iter().map(|v| v.screen).collect();
        let screens = ecrans_du_lot(n, &ecrans_video, restrict);

        if self.playlist.is_none() {
            return;
        }

        // Les videos differees sont remises en fin de playlist via push_back APRES
        // l'appel a plan_batch : elles ne peuvent donc pas etre retirees dans le
        // meme tick.
        let mut differes: Vec<PathBuf> = Vec::new();
        let slots_video = if self.config.multi_videos {
            screens.len()
        } else if self.videos.is_empty() {
            1
        } else {
            0
        };

        let lot = {
            // Emprunt mutable de la playlist limite a ce bloc.
            let playlist_ref = self.playlist.as_mut().unwrap();
            let mut draw =
                || -> Option<PathBuf> { playlist_ref.next_batch(1).map(|mut b| b.remove(0)) };
            let mut defer = |p: PathBuf| differes.push(p);
            plan_batch(
                &mut draw,
                &mut defer,
                &scanner::is_video,
                &screens,
                slots_video,
            )
        };

        // Remettre les videos differees en fin de playlist.
        let playlist_ref = self.playlist.as_mut().unwrap();
        for p in differes {
            playlist_ref.push_back(p);
        }

        // Lot vide :
        // - playlist epuisee et aucune video en cours -> ecran noir global + arret.
        // - video active -> les ecrans sans media passent au noir (pas de gel
        //   sur la derniere image) et la rotation continue d'attendre la fin
        //   de la video.
        if lot.is_empty() {
            let epuisee = self
                .playlist
                .as_ref()
                .map(|p| p.is_exhausted())
                .unwrap_or(true);
            if epuisee && self.videos.is_empty() {
                self.blacken_all_screens();
                self.running = false;
                self.status = "Stock épuisé : écran noir. Recharger ou recommencer.".into();
            } else if !self.videos.is_empty() {
                self.blacken_screens(&screens);
                self.status = "Stock d'images épuisé : écran(s) au noir pendant la vidéo.".into();
            }
            return;
        }

        // Appliquer le lot : images via IDesktopWallpaper, video via mpv+WorkerW.
        let mut last_err: Option<String> = None;
        let seen_before = self.seen.len();
        let unreadable_before = self.unreadable.len();

        for (ecran, chemin) in &lot {
            if let Some(err) = self.apply_media_on(*ecran, chemin) {
                last_err = Some(err);
            }
        }

        // Ecrans demandes mais sans media ce tick (lot partiel a l'epuisement) :
        // ils passent au noir plutot que de rester figes sur leur image.
        let sans_media: Vec<usize> = screens
            .iter()
            .copied()
            .filter(|e| !lot.iter().any(|(ecran, _)| ecran == e))
            .collect();
        self.blacken_screens(&sans_media);

        // Ceinture de securite APRES avoir pose le lot : si le bureau a ete
        // laisse desactive (Enable(false) d'une ancienne version ou crash),
        // le reactiver revele directement les nouvelles images. Idempotent,
        // et jamais atteint par un simple Rafraichir (qui n'applique rien).
        let _ = wallpaper::restore_wallpaper(&self.dw);

        // Re-affirmer immediatement le z-order des fenetres video : chaque
        // set_wallpaper ci-dessus peut faire recreer le WorkerW du fond
        // au-dessus d'elles (le reveil a 250 ms de update couvre le reste).
        for v in &self.videos {
            v.raise();
        }

        if self.seen.len() != seen_before || self.unreadable.len() != unreadable_before {
            self.persist_state();
        }

        self.status = if let Some(e) = last_err {
            format!("Erreur sur un ecran (autres appliques): {e}")
        } else if self
            .playlist
            .as_ref()
            .map(|p| p.is_exhausted())
            .unwrap_or(true)
            && self.videos.is_empty()
        {
            "Dernières images affichées.".into()
        } else {
            "Fond(s) appliqué(s)".into()
        };
    }

    /// Tire une nouvelle image (pas une video) pour l'ecran `i` et l'applique.
    /// Les videos tirees sont differees via push_back (borne : au plus MAX_TENTATIVES_TIRAGE
    /// tentatives). Marque l'image vue et persiste l'historique. Sans image disponible,
    /// ne fait rien.
    fn replace_on_screen(&mut self, i: usize) {
        let Some(pl) = self.playlist.as_mut() else {
            return;
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut chemin_retenu: Option<PathBuf> = None;

        // Boucle bornee : si on tombe sur des videos, on les differe et on continue.
        for _ in 0..MAX_TENTATIVES_TIRAGE {
            let Some(mut batch) = pl.next_batch(1) else {
                break;
            };
            let p = batch.remove(0);
            if scanner::is_video(&p) {
                differes.push(p);
                continue;
            }
            chemin_retenu = Some(p);
            break;
        }

        // Remettre les videos differees en fin de playlist.
        for p in differes {
            pl.push_back(p);
        }

        let Some(path) = chemin_retenu else {
            return;
        };

        match wallpaper::set_wallpaper(&self.dw, i as u32, &path) {
            Ok(()) => {
                // Basculer l'ancienne valeur dans previous_batch avant d'ecrire la nouvelle,
                // comme le font apply_media_on et blacken_screens.
                if i < self.current_batch.len() {
                    let old = std::mem::replace(&mut self.current_batch[i], path.clone());
                    if i < self.previous_batch.len() {
                        self.previous_batch[i] = old;
                    }
                }
                self.seen.insert(path);
                self.folder_infos_dirty = true;
            }
            Err(wallpaper::SetError::Image(_)) => {
                self.unreadable.insert(path);
            }
            Err(wallpaper::SetError::Monitor(_)) => {
                // Topologie transitoire : l'image n'est ni vue ni exclue.
            }
        }
        self.persist_state();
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

    /// Bannit `path` (exclu durablement, fichier intact).
    fn ban(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
        // Si la video en cours de lecture est celle qu'on bannit, la tuer d'abord.
        if let Some(pos) = self.videos.iter().position(|v| v.path == path) {
            let ecran = self.videos[pos].screen;
            self.kill_video_on_screen(ecran);
        }
        if !self.config.banned.contains(&path) {
            self.config.banned.push(path.clone());
            self.persist();
        }
        self.seen.remove(&path);
        self.folder_infos_dirty = true;
        if let Some(pl) = self.playlist.as_mut() {
            pl.remove(&path);
        }
        if kind == ReviewKind::Current {
            self.replace_on_screen(screen);
        } else {
            self.persist_state();
        }
        self.status = "Image bannie".into();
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
                // Fond suivant zappe aussi la video en cours : tuer mpv rend
                // l'ecran video disponible pour le lot qui suit.
                self.kill_all_videos();
                self.apply_next();
                self.rearm_timer();
            }
            Pause => {
                self.running = !self.running;
                if !self.running {
                    self.kill_all_videos();
                }
            }
        }
    }

    /// Re-applique le lot precedent (images et videos) sur les ecrans.
    ///
    /// La tenue current/previous par ecran dans apply_media_on rend l'action
    /// reversible : un second appui a "Fond precedent" re-applique ce qui etait
    /// affiche avant le premier appui, revenant ainsi au lot d'origine.
    fn apply_previous(&mut self) {
        let lot = lot_precedent(&self.previous_batch);
        if lot.is_empty() {
            self.status = "Aucun fond précédent.".into();
            return;
        }
        self.kill_all_videos();
        let seen_before = self.seen.len();
        let unreadable_before = self.unreadable.len();
        let mut last_err: Option<String> = None;
        for (ecran, chemin) in lot {
            if let Some(err) = self.apply_media_on(ecran, &chemin) {
                last_err = Some(err);
            }
        }
        // Re-affirmer le z-order des fenetres video.
        for v in &self.videos {
            v.raise();
        }
        if self.seen.len() != seen_before || self.unreadable.len() != unreadable_before {
            self.persist_state();
        }
        self.status = if let Some(e) = last_err {
            format!("Erreur sur un ecran (autres appliques): {e}")
        } else {
            "Fond(s) précédent(s) réappliqué(s)".into()
        };
    }

    /// Envoie `path` a la Corbeille et retire l'image de la rotation.
    fn recycle(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
        // Si la video en cours de lecture est celle qu'on envoie a la Corbeille, la tuer.
        if let Some(pos) = self.videos.iter().position(|v| v.path == path) {
            let ecran = self.videos[pos].screen;
            self.kill_video_on_screen(ecran);
        }
        match shellops::recycle(&path) {
            Ok(()) => {
                self.seen.remove(&path);
                self.folder_infos_dirty = true;
                if let Some(pl) = self.playlist.as_mut() {
                    pl.remove(&path);
                }
                if kind == ReviewKind::Current {
                    self.replace_on_screen(screen);
                } else {
                    self.persist_state();
                }
                self.status = "Image envoyée à la Corbeille".into();
            }
            Err(e) => self.status = format!("Erreur Corbeille: {e}"),
        }
    }
}

/// Renvoie les paires (index_ecran, chemin) des entrees NON vides de `previous`.
///
/// Convention : un chemin vide (as_os_str().is_empty()) marque un ecran au noir ;
/// ces ecrans sont exclus du lot renvoye car il n'y a rien a re-appliquer.
fn lot_precedent(previous: &[std::path::PathBuf]) -> Vec<(usize, std::path::PathBuf)> {
    previous
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.as_os_str().is_empty())
        .map(|(i, p)| (i, p.clone()))
        .collect()
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Applique la préférence de thème (clair / sombre / suivi système).
        ctx.set_theme(egui::ThemePreference::from(self.config.theme));

        // Installe les handlers une seule fois (OnceCell interne).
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
                    // Fond suivant zappe aussi la video en cours.
                    self.kill_all_videos();
                    self.apply_next();
                    self.rearm_timer();
                }
                tray::TrayAction::Previous => {
                    // Fond precedent re-applique le lot precedent (images et videos).
                    self.apply_previous();
                    self.rearm_timer();
                }
                tray::TrayAction::StartStop => {
                    self.running = !self.running;
                    if self.running {
                        if self.playlist.is_none() {
                            self.refresh();
                        }
                        self.apply_next();
                        self.rearm_timer();
                    } else {
                        // On passe a l'arret : tuer la video active.
                        self.kill_all_videos();
                    }
                }
                tray::TrayAction::Pause => {
                    self.running = !self.running;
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
                    self.running = false;
                    self.kill_all_videos();
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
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
                        hotkeys::HotkeyAction::Pause => {
                            self.config.hotkeys.pause = combo;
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
            for v in self.videos.iter_mut() {
                if v.finished_success().is_some() {
                    liberes.push(v.screen);
                }
            }
            if !liberes.is_empty() {
                self.apply_batch_on(Some(&liberes));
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

        // REGLE EGUI : TopBottomPanel doit etre declare AVANT le CentralPanel.
        egui::TopBottomPanel::bottom("panneau_bas").show(ctx, |ui| {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Intervalle (s) :");
                let resp = ui.text_edit_singleline(&mut self.interval_input);
                if resp.lost_focus() {
                    if let Ok(v) = self.interval_input.parse::<u64>() {
                        self.config.interval_secs = v.max(MIN_INTERVAL_SECS);
                    }
                    // On resynchronise toujours le champ sur la valeur réelle.
                    self.interval_input = self.config.interval_secs.to_string();
                    self.persist();
                }
            });

            ui.add_space(SPACING_SM);
            if toggle_button(ui, self.running, "Arrêter", "Démarrer") {
                self.running = !self.running;
                if self.running {
                    if self.playlist.is_none() {
                        self.refresh();
                    }
                    self.apply_next();
                    self.rearm_timer();
                } else {
                    self.kill_all_videos();
                }
            }

            ui.add_space(SPACING_XS);
            ui.horizontal(|ui| {
                if ui.button("Revoir en cours").clicked() {
                    self.review_dims = self.compute_review_dims(self.current_batch.len());
                    self.review = Some(ReviewKind::Current);
                }
                if ui.button("Revoir précédentes").clicked() {
                    self.review_dims = self.compute_review_dims(self.previous_batch.len());
                    self.review = Some(ReviewKind::Previous);
                }
            });

            if let Some(kind) = self.review {
                let batch = match kind {
                    ReviewKind::Current => self.current_batch.clone(),
                    ReviewKind::Previous => self.previous_batch.clone(),
                };
                ui.separator();
                ui.label(match kind {
                    ReviewKind::Current => "Images en cours :",
                    ReviewKind::Previous => "Images précédentes :",
                });
                bounded_scroll(ui, "revue_scroll", SCROLL_REVIEW_H, |ui| {
                    for (i, path) in batch.iter().enumerate() {
                        // Dimensions calculees une seule fois a l'ouverture (review_dims) :
                        // pas d'appel COM a chaque frame.
                        let dims = self.review_dims.get(i).cloned().unwrap_or_default();
                        ui.horizontal(|ui| {
                            let line = review_label(i, &dims, path);
                            ui.label(elide_start(&line, ELIDE_REVIEW))
                                .on_hover_text(path.display().to_string());
                            if ui.small_button("Ouvrir").clicked() {
                                shellops::open_in_viewer(path);
                            }
                            if ui.small_button("Bannir").clicked() {
                                self.ban(path.clone(), i, kind);
                            }
                            if ui.small_button("Corbeille").clicked() {
                                self.recycle(path.clone(), i, kind);
                            }
                        });
                    }
                });
                if ui.button("Fermer la revue").clicked() {
                    self.review = None;
                    self.review_dims.clear();
                }
            }

            // Section repliable de personnalisation des raccourcis.
            ui.separator();
            collapsing_section(ui, "Raccourcis", None, |ui| {
                // Modificateurs communs aux cases de la capture.
                ui.horizontal(|ui| {
                    ui.label("Modificateurs :");
                    ui.checkbox(&mut self.capture_ctrl, "Ctrl");
                    ui.checkbox(&mut self.capture_alt, "Alt");
                    ui.checkbox(&mut self.capture_shift, "Maj");
                    ui.checkbox(&mut self.capture_win, "Win");
                });
                ui.add_space(SPACING_XS);

                let action_defs: [(hotkeys::HotkeyAction, &str); 4] = [
                    (hotkeys::HotkeyAction::ReviewCurrent, "Revoir en cours"),
                    (hotkeys::HotkeyAction::ReviewPrevious, "Revoir precedentes"),
                    (hotkeys::HotkeyAction::Next, "Fond suivant"),
                    (hotkeys::HotkeyAction::Pause, "Pause / Reprise"),
                ];
                let combos = [
                    self.config.hotkeys.review_current.clone(),
                    self.config.hotkeys.review_previous.clone(),
                    self.config.hotkeys.next.clone(),
                    self.config.hotkeys.pause.clone(),
                ];

                let mut reset = false;
                let mut set_action: Option<hotkeys::HotkeyAction> = None;

                for ((action, label), combo) in action_defs.iter().zip(combos.iter()) {
                    let is_conflict = self.hotkey_conflicts.contains(action);
                    ui.horizontal(|ui| {
                        ui.label(*label);
                        if is_conflict {
                            status_label(
                                ui,
                                &format!("{} (deja utilise)", hotkeys::display_combo(combo)),
                                StatusKind::Error,
                            );
                        } else {
                            ui.label(hotkeys::display_combo(combo));
                        }
                        if self.capturing == Some(*action) {
                            ui.label("Appuie sur une touche...");
                        } else if ui.small_button("Definir la touche").clicked() {
                            set_action = Some(*action);
                        }
                    });
                }

                ui.add_space(SPACING_XS);
                if ui.button("Reinitialiser les raccourcis").clicked() {
                    reset = true;
                }

                if let Some(action) = set_action {
                    self.capturing = Some(action);
                }
                if reset {
                    self.config.hotkeys = Hotkeys::default();
                    self.reapply_hotkeys();
                }
            });

            // Section repliable des bannissements.
            ui.separator();
            let n_ban = self.config.banned.len();
            let ban_header = if n_ban == 0 {
                "Bannissements".to_string()
            } else {
                format!("Bannissements ({n_ban})")
            };
            let mut to_unban: Option<usize> = None;
            let mut to_recycle: Option<usize> = None;
            collapsing_section(ui, &ban_header, Some("bannissements"), |ui| {
                if self.config.banned.is_empty() {
                    ui.label("Aucune image bannie.");
                } else {
                    let ordre = ordre_bans(&self.config.banned);
                    bounded_scroll(ui, "ban_scroll", SCROLL_BAN_H, |ui| {
                        for &idx_reel in &ordre {
                            let path = &self.config.banned[idx_reel];
                            ui.horizontal(|ui| {
                                path_label(ui, &path.display().to_string(), ELIDE_BAN);
                                if ui.small_button("Ouvrir").clicked() {
                                    shellops::open_in_viewer(path);
                                }
                                if ui.small_button("Debannir").clicked() {
                                    to_unban = Some(idx_reel);
                                }
                                if ui.small_button("Supprimer").clicked() {
                                    to_recycle = Some(idx_reel);
                                }
                            });
                        }
                    });
                }
            });
            if let Some(i) = to_unban {
                self.config.banned.remove(i);
                self.persist();
                self.refresh();
            }
            if let Some(i) = to_recycle {
                let path = self.config.banned[i].clone();
                match shellops::recycle(&path) {
                    Ok(()) => {
                        self.config.banned.remove(i);
                        self.persist();
                        self.refresh();
                    }
                    Err(e) => self.status = format!("Erreur Corbeille: {e}"),
                }
            }

            ui.separator();
            if setting_checkbox(
                ui,
                &mut self.launch_at_startup,
                "Lancer au démarrage de Windows",
            ) {
                match startup::set_enabled(self.launch_at_startup) {
                    Ok(()) => {
                        self.status = if self.launch_at_startup {
                            "Lancement au démarrage activé".into()
                        } else {
                            "Lancement au démarrage désactivé".into()
                        };
                    }
                    Err(e) => {
                        self.status = format!("Erreur démarrage auto: {e}");
                        // Resynchronise la case sur l'état réel du registre.
                        self.launch_at_startup = startup::is_enabled();
                    }
                }
            }

            ui.horizontal(|ui| {
                ui.label("Thème :");
                let mut changed = false;
                changed |= ui
                    .selectable_value(&mut self.config.theme, ThemeMode::Light, "Clair")
                    .clicked();
                changed |= ui
                    .selectable_value(&mut self.config.theme, ThemeMode::Dark, "Sombre")
                    .clicked();
                changed |= ui
                    .selectable_value(&mut self.config.theme, ThemeMode::Auto, "Auto")
                    .clicked();
                if changed {
                    self.persist();
                }
            });

            ui.separator();
            ui.label(&self.status);
            // Capture apres le dernier widget : min_rect.height() = hauteur du
            // contenu du panneau, independante de la taille de la fenetre.
            self.bottom_used_h = ui.min_rect().height();
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Wallpaper Rotator");
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("Ajouter un dossier").clicked() {
                    self.pick_folders();
                }
                if ui.button("Rafraîchir les dossiers").clicked() {
                    self.refresh();
                }
                // Retirer tous les dossiers d'un coup, avec confirmation en
                // deux clics (le retrait unitaire reste le petit bouton ✕).
                if self.confirm_remove_all {
                    if ui
                        .button(
                            egui::RichText::new("Confirmer le retrait de tout")
                                .color(egui::Color32::LIGHT_RED),
                        )
                        .clicked()
                    {
                        let n = self.config.folders.len();
                        self.config.folders.clear();
                        self.folder_images.clear();
                        self.persist();
                        self.refresh();
                        self.status = format!("{n} dossier(s) retire(s).");
                        self.confirm_remove_all = false;
                    }
                    if ui.button("Annuler").clicked() {
                        self.confirm_remove_all = false;
                    }
                } else if ui
                    .add_enabled(
                        !self.config.folders.is_empty(),
                        egui::Button::new("Tout retirer"),
                    )
                    .clicked()
                {
                    self.confirm_remove_all = true;
                }
            });

            if ui.button("Tout réinitialiser le cycle").clicked() {
                self.seen.clear();
                self.folder_infos_dirty = true;
                // On retente aussi les fichiers marques illisibles : la
                // reinitialisation complete repart d'une ardoise vierge.
                self.unreadable.clear();
                self.persist_state();
                self.refresh();
                self.status = "Cycle réinitialisé.".into();
            }

            ui.add_space(SPACING_XS);
            let mut recursive = self.config.recursive;
            if setting_checkbox(ui, &mut recursive, "Inclure les sous-dossiers") {
                self.config.recursive = recursive;
                self.persist();
                self.refresh();
            }

            let mut multi_videos = self.config.multi_videos;
            if setting_checkbox(
                ui,
                &mut multi_videos,
                "Plusieurs videos simultanees (au plus une par ecran)",
            ) {
                // Pas de refresh : le quota s'applique au prochain apply_next ;
                // les videos deja en cours finissent normalement.
                self.config.multi_videos = multi_videos;
                self.persist();
            }

            // Synthese et tri : on utilise le cache folder_infos (recalcule si
            // necessaire en debut de frame, avant les panneaux). On extrait les
            // compteurs dans un Vec<(vues, total)> pour eviter un emprunt immutable
            // prolonge de self pendant les closures UI qui peuvent emprunter self
            // mutuellement.
            let compteurs: Vec<(usize, usize)> = self
                .folder_infos
                .iter()
                .map(|fi| (fi.vues, fi.total))
                .collect();
            let ordre = ordre_dossiers(
                &self.folder_infos,
                self.config.folder_sort,
                &self.filter_input,
            );

            let n_dossiers = compteurs.len();
            let n_epuises = compteurs
                .iter()
                .filter(|(vues, total)| *total > 0 && vues >= total)
                .count();
            let total_vues: usize = compteurs.iter().map(|(vues, _)| vues).sum();
            let total_images: usize = compteurs.iter().map(|(_, total)| total).sum();
            let n_affiches = ordre.len();

            // Ligne de synthese.
            ui.horizontal(|ui| {
                ui.label(format!("{n_dossiers} dossiers"));
                ui.label("—");
                if n_epuises > 0 {
                    status_label(ui, &format!("{n_epuises} epuises"), StatusKind::Warning);
                } else {
                    ui.label(format!("{n_epuises} epuises"));
                }
                ui.label(format!("— {total_vues}/{total_images} vues"));
                if !self.filter_input.is_empty() {
                    ui.label(format!("— affiches : {n_affiches}/{n_dossiers}"));
                }
            });

            // Controles tri + filtre.
            ui.horizontal(|ui| {
                let mut sort_changed = false;
                egui::ComboBox::from_label("Tri")
                    .selected_text(match self.config.folder_sort {
                        FolderSort::Ajout => "Ordre d'ajout",
                        FolderSort::Nom => "Nom",
                        FolderSort::Avancement => "Avancement",
                    })
                    .show_ui(ui, |ui| {
                        sort_changed |= ui
                            .selectable_value(
                                &mut self.config.folder_sort,
                                FolderSort::Ajout,
                                "Ordre d'ajout",
                            )
                            .clicked();
                        sort_changed |= ui
                            .selectable_value(&mut self.config.folder_sort, FolderSort::Nom, "Nom")
                            .clicked();
                        sort_changed |= ui
                            .selectable_value(
                                &mut self.config.folder_sort,
                                FolderSort::Avancement,
                                "Avancement",
                            )
                            .clicked();
                    });
                if sort_changed {
                    self.persist();
                }
                ui.label("Filtrer :");
                ui.add(
                    egui::TextEdit::singleline(&mut self.filter_input)
                        .desired_width(FILTER_INPUT_W),
                );
                if ui.button("Effacer").clicked() {
                    self.filter_input.clear();
                }
            });

            // Liste des dossiers : occupe tout l'espace disponible jusqu'au
            // bord de la zone de travail, puis scrolle.
            // above_list_h = hauteur de tout le contenu place avant la liste.
            let above_list_h = ui.cursor().top() - ui.min_rect().min.y;
            let list_max_h = {
                let w = work_area;
                let ppp = ctx.pixels_per_point();
                let work_h = (w.bottom - w.top) as f32 / ppp;
                // Soustrait barre de titre + panneau bas + contenu au-dessus + marges.
                (work_h - title_bar_h - self.bottom_used_h - above_list_h - TRAY_MARGIN * 2.0)
                    .max(100.0)
            };
            let mut to_remove = None;
            let mut reset_folder = None;
            egui::ScrollArea::vertical()
                .auto_shrink([false, true])
                .max_height(list_max_h)
                .show(ui, |ui| {
                    for &idx in &ordre {
                        let f = &self.config.folders[idx];
                        // Compteur vues/total : reutilise le cache (compteurs extrait
                        // en debut de frame, jamais de recompte par image ici).
                        // scanned : vrai si folder_images contient une entree pour
                        // ce dossier (cache rempli apres le 1er refresh).
                        let scanned = self.folder_images.get(idx).is_some();
                        let (seen, total) = compteurs.get(idx).copied().unwrap_or((0, 0));
                        ui.horizontal(|ui| {
                            if ui.small_button("✕").clicked() {
                                to_remove = Some(idx);
                            }
                            let full = f.display().to_string();
                            // Troncature manuelle (debut elide) : `Label::truncate()`
                            // provoque une boucle de repaint permanente. Chemin
                            // complet au survol.
                            path_label(ui, &full, ELIDE_FOLDER);
                            // Compteur vues/total ; orange si epuise, rouge si vide.
                            if scanned && total == 0 {
                                status_label(ui, "aucune image", StatusKind::Empty);
                            } else if total > 0 && seen >= total {
                                status_label(
                                    ui,
                                    &format!("epuise {seen}/{total}"),
                                    StatusKind::Warning,
                                );
                            } else {
                                ui.label(format!("{seen}/{total}"));
                            }
                            // Recommencer ce dossier : toujours visible, inactif
                            // tant qu'aucune image de ce dossier n'est vue.
                            if ui
                                .add_enabled(seen > 0, egui::Button::new("Recommencer").small())
                                .clicked()
                            {
                                reset_folder = Some(idx);
                            }
                        });
                    }
                });
            if let Some(i) = to_remove {
                self.config.folders.remove(i);
                // Garder le cache aligne sur la liste des dossiers.
                if i < self.folder_images.len() {
                    self.folder_images.remove(i);
                }
                self.persist();
                self.refresh();
            }
            if let Some(i) = reset_folder {
                if let Some(images) = self.folder_images.get(i) {
                    for p in images.clone() {
                        self.seen.remove(&p);
                    }
                    self.folder_infos_dirty = true;
                }
                self.persist_state();
                self.refresh();
            }
        });

        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if !self.hidden && !is_maximized {
            let work = work_area;
            let ppp = ctx.pixels_per_point();
            let work_h = (work.bottom - work.top) as f32 / ppp;
            // max_h = zone de travail - barre de titre - marges : garantit que la
            // fenetre (inner + title_bar) tient dans la zone et que l'ancrage tray
            // ne produit pas de position negative.
            let max_h = (work_h - title_bar_h - TRAY_MARGIN * 2.0).max(WINDOW_MIN_H);
            // Fenetre TOUJOURS a pleine hauteur de la zone de travail (choix
            // utilisateur 2026-07-10), quel que soit le nombre de dossiers ;
            // `desired` etant constant d'une frame a l'autre, un
            // redimensionnement manuel n'est pas combattu.
            let desired = egui::vec2(WINDOW_MIN_W, max_h);
            let size_stable = Some(desired) == self.last_auto_size;
            if !size_stable {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(desired));
                self.last_auto_size = Some(desired);
            } else if self.wants_tray_anchor {
                // Taille stabilisee : outer_rect reflete la vraie hauteur finale.
                // On peut maintenant placer la fenetre avec precision.
                let pos = tray_anchor_pos(ctx);
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                self.wants_tray_anchor = false;
            }
        }
    }
}

/// Dossier de donnees utilisateur : %APPDATA%\WallpaperRotator\.
/// Cree le dossier s'il n'existe pas encore. Fallback sur le dossier courant
/// si APPDATA est absent (environnement tres degrade).
fn appdata_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("WallpaperRotator");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Chemin canonique dans %APPDATA%, avec migration transparente depuis
/// l'ancien emplacement (a cote de l'exe). La copie est non-destructive :
/// l'ancien fichier est conserve pour ne pas casser les installations existantes.
fn appdata_path(filename: &str) -> PathBuf {
    let new = appdata_dir().join(filename);
    if !new.exists() {
        if let Some(old) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join(filename)))
        {
            if old.exists() {
                let _ = std::fs::copy(&old, &new);
            }
        }
    }
    new
}

/// Chemin du fichier de config (%APPDATA%\WallpaperRotator\config.json).
fn config_path() -> PathBuf {
    appdata_path("config.json")
}

/// Chemin du fichier d'etat (%APPDATA%\WallpaperRotator\state.json).
fn state_path() -> PathBuf {
    appdata_path("state.json")
}

/// PNG noir 1x1 embarque, utilise pour noircir UN ecran via set_wallpaper.
/// IDesktopWallpaper n'offre pas de noir par ecran (Enable(false) est global) ;
/// on pose donc une image noire minimale sur l'ecran concerne.
const BLACK_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x01, 0x73, 0x52, 0x47, 0x42, 0x00, 0xAE, 0xCE, 0x1C, 0xE9, 0x00, 0x00,
    0x00, 0x04, 0x67, 0x41, 0x4D, 0x41, 0x00, 0x00, 0xB1, 0x8F, 0x0B, 0xFC, 0x61, 0x05, 0x00, 0x00,
    0x00, 0x09, 0x70, 0x48, 0x59, 0x73, 0x00, 0x00, 0x0E, 0xC3, 0x00, 0x00, 0x0E, 0xC3, 0x01, 0xC7,
    0x6F, 0xA8, 0x64, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x18, 0x57, 0x63, 0x60, 0x60,
    0x60, 0xF8, 0x0F, 0x00, 0x01, 0x04, 0x01, 0x00, 0x70, 0x20, 0x65, 0x0B, 0x00, 0x00, 0x00, 0x00,
    0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

/// Chemin de l'image noire, ecrite a la demande dans le dossier d'etat.
/// Renvoie None si l'ecriture echoue (l'ecran garde alors son image).
fn black_image_path() -> Option<PathBuf> {
    let path = appdata_path("noir.png");
    if !path.exists() {
        std::fs::write(&path, BLACK_PNG).ok()?;
    }
    Some(path)
}

fn main() -> eframe::Result<()> {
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
        Box::new(move |_cc| Ok(Box::new(App::new(start_hidden, primary)))),
    );

    unsafe {
        CoUninitialize();
    }
    result
}

#[cfg(test)]
mod ecrans_du_lot_tests {
    use super::ecrans_du_lot;
    use std::collections::HashSet;

    #[test]
    fn sans_restriction_exclut_seulement_les_ecrans_video() {
        let ecrans_video: HashSet<usize> = [1].into_iter().collect();
        assert_eq!(ecrans_du_lot(3, &ecrans_video, None), vec![0, 2]);
    }

    #[test]
    fn restriction_limite_aux_ecrans_demandes() {
        // Remplacement immediat en fin de video : seul l'ecran libere (2) est
        // servi, les autres ecrans libres attendent leur tick.
        let ecrans_video: HashSet<usize> = HashSet::new();
        assert_eq!(ecrans_du_lot(3, &ecrans_video, Some(&[2])), vec![2]);
    }

    #[test]
    fn restriction_et_ecrans_video_se_combinent() {
        // Un ecran demande mais encore occupe par une video n'est pas servi.
        let ecrans_video: HashSet<usize> = [1].into_iter().collect();
        assert_eq!(ecrans_du_lot(3, &ecrans_video, Some(&[1, 2])), vec![2]);
    }

    #[test]
    fn restriction_hors_bornes_est_ignoree() {
        let ecrans_video: HashSet<usize> = HashSet::new();
        assert_eq!(
            ecrans_du_lot(2, &ecrans_video, Some(&[5])),
            Vec::<usize>::new()
        );
    }
}

#[cfg(test)]
mod plan_batch_tests {
    use super::plan_batch;
    use std::path::{Path, PathBuf};

    fn img(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.jpg"))
    }
    fn vid(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.mp4"))
    }

    #[test]
    fn lot_d_images_pures_passe_normalement() {
        let chemins = vec![img("a"), img("b"), img("c")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], 1);
        assert_eq!(lot.len(), 3);
        assert!(differes.is_empty());
    }

    #[test]
    fn une_seule_video_acceptee_par_lot() {
        // slots_video=1, [video, image, video] -> seule la premiere video est acceptee, la seconde est differee.
        let chemins = vec![vid("v1"), img("a"), vid("v2")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], 1);
        // v1 sur ecran 0, a sur ecran 1, v2 differee -> tirage suivant sur ecran 2 = None
        assert_eq!(lot.len(), 2); // lot partiel : ecran 2 sans image disponible
        assert_eq!(lot[0].1, vid("v1"));
        assert_eq!(lot[1].1, img("a"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v2"));
    }

    #[test]
    fn video_differee_si_slots_a_zero() {
        // slots_video=0 : toutes les videos sont differees, images passent.
        let chemins = vec![vid("v1"), img("a")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1], 0);
        // v1 differee, a acceptee pour l'ecran 0 ; le tirage pour l'ecran 1
        // renvoie None -> lot partiel de taille 1.
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].0, 0);
        assert_eq!(lot[0].1, img("a"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v1"));
    }

    #[test]
    fn pas_de_boucle_infinie_si_que_des_videos_et_slots_a_zero() {
        // Si tous les chemins restants sont des videos et slots_video=0,
        // plan_batch doit renvoyer un lot vide sans boucler indefiniment.
        let chemins = vec![vid("v1"), vid("v2"), vid("v3")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0], 0);
        assert!(lot.is_empty());
        // Les trois videos ont ete tirees puis differees (push_back sera appele
        // par l'appelant APRES plan_batch, donc elles ne sont pas retirables dans
        // ce meme appel) ; la boucle s'arrete proprement sur draw() -> None.
        assert_eq!(differes.len(), 3);
    }

    #[test]
    fn plan_batch_slots_0_differe_les_videos() {
        // slots_video=0 : toute video est differee, les images passent.
        let chemins = vec![vid("v1"), img("a")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 0);
        // v1 differee, a acceptee sur ecran 0, ecran 1 sans media -> lot partiel
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].1, img("a"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v1"));
    }

    #[test]
    fn plan_batch_slots_1_accepte_une_video() {
        // slots_video=1, source=[video, image], 2 ecrans.
        let chemins = vec![vid("v1"), img("a")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
        assert_eq!(lot.len(), 2);
        assert_eq!(lot[0].1, vid("v1"));
        assert_eq!(lot[1].1, img("a"));
        assert!(differes.is_empty());
    }

    #[test]
    fn plan_batch_slots_n_accepte_n_videos() {
        // slots_video=3, source=[v, v, v, img], 3 ecrans -> 3 videos acceptees.
        let chemins = vec![vid("v1"), vid("v2"), vid("v3"), img("a")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1, 2], 3);
        assert_eq!(lot.len(), 3);
        assert!(lot
            .iter()
            .all(|(_, p)| p.extension().and_then(|e| e.to_str()) == Some("mp4")));
        assert!(differes.is_empty());
    }

    #[test]
    fn plan_batch_slots_epuises_differe_surplus() {
        // slots_video=1, source=[v, v], 2 ecrans -> premiere video acceptee,
        // deuxieme differee, lot partiel de taille 1.
        let chemins = vec![vid("v1"), vid("v2")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].1, vid("v1"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v2"));
    }

    #[test]
    fn plan_batch_lot_partiel_a_l_epuisement() {
        // 1 seul chemin, 2 ecrans -> lot de taille 1 (epuisement de draw).
        let chemins = vec![img("a")];
        let mut idx = 0usize;
        let c = chemins.clone();
        let mut draw = || {
            if idx < c.len() {
                let p = c[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
        assert_eq!(lot.len(), 1);
    }

    #[test]
    fn plan_batch_draw_vide_renvoie_lot_vide() {
        let mut draw = || None::<PathBuf>;
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
        assert!(lot.is_empty());
        assert!(differes.is_empty());
    }

    #[test]
    fn lot_partiel_a_l_epuisement() {
        // 1 seul chemin disponible, 3 ecrans demandes -> lot de taille 1.
        let chemins = vec![img("a")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], 1);
        assert_eq!(lot.len(), 1);
    }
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

    #[test]
    fn elide_court_inchange() {
        assert_eq!(super::elide_start("abc", 10), "abc");
    }

    #[test]
    fn elide_long_garde_la_fin() {
        assert_eq!(
            super::elide_start("0123456789ABCDEF", 10),
            "\u{2026}789ABCDEF"
        );
    }
}

#[cfg(test)]
mod tray_tests {
    use super::tray_anchor_pos_from_rect;

    #[test]
    fn tray_anchor_pos_coin_bas_droit() {
        // Zone de travail 1920 x 1040 (barre des taches 40px en bas)
        // Fenetre 520 x 300
        // x attendu = 1920 - 520 - 8 = 1392
        // y attendu = 1040 - 300 - 8 = 732
        let pos = tray_anchor_pos_from_rect(1920, 1040, egui::vec2(520.0, 300.0));
        assert_eq!(pos, egui::pos2(1392.0, 732.0));
    }

    #[test]
    fn tray_anchor_pos_barre_gauche() {
        // right = 1920, bottom = 1080
        // Fenetre 520 x 300
        // x = 1920 - 520 - 8 = 1392
        // y = 1080 - 300 - 8 = 772
        let pos = tray_anchor_pos_from_rect(1920, 1080, egui::vec2(520.0, 300.0));
        assert_eq!(pos, egui::pos2(1392.0, 772.0));
    }
}

#[cfg(test)]
mod review_label_tests {
    use super::review_label;
    use std::path::Path;

    #[test]
    fn label_image_sans_prefixe() {
        let label = review_label(0, "1920x1080", Path::new("fond.jpg"));
        assert_eq!(label, "Ecran 1 (1920x1080) -- fond.jpg");
    }

    #[test]
    fn label_video_avec_prefixe() {
        let label = review_label(1, "2560x1440", Path::new("clip.mp4"));
        assert_eq!(label, "Ecran 2 (2560x1440) -- [video] clip.mp4");
    }

    #[test]
    fn label_dims_vides() {
        let label = review_label(0, "", Path::new("fond.png"));
        assert_eq!(label, "Ecran 1 -- fond.png");
    }
}

#[cfg(test)]
mod lot_precedent_tests {
    use super::lot_precedent;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn entrees_vides_filtrees() {
        // [vide, "a.jpg", vide, "b.mp4"] -> [(1, a.jpg), (3, b.mp4)]
        let previous = vec![PathBuf::new(), p("a.jpg"), PathBuf::new(), p("b.mp4")];
        let lot = lot_precedent(&previous);
        assert_eq!(lot.len(), 2);
        assert_eq!(lot[0], (1, p("a.jpg")));
        assert_eq!(lot[1], (3, p("b.mp4")));
    }

    #[test]
    fn tout_vide_renvoie_vec_vide() {
        let previous = vec![PathBuf::new(), PathBuf::new(), PathBuf::new()];
        let lot = lot_precedent(&previous);
        assert!(lot.is_empty());
    }

    #[test]
    fn slice_vide_renvoie_vec_vide() {
        let lot = lot_precedent(&[]);
        assert!(lot.is_empty());
    }
}
