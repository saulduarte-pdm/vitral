//! Wallpaper Rotator — rotation discrète de fonds d'écran multiécran.
//!
//! Conçu pour une machine de MAO : aucune boucle CPU active pendant l'attente
//! (egui dort via `request_repaint_after`), aucune activité disque entre deux
//! ticks, aucune image chargée en RAM (décodage délégué au shell Windows).

#![windows_subsystem = "windows"] // pas de console au lancement

mod config;
mod ds;
mod hotkeys;
mod instance;
mod scanner;
mod shellops;
mod startup;
mod state;
mod tray;
mod wallpaper;

use config::{Config, FolderSort, Hotkeys, ThemeMode, MIN_INTERVAL_SECS};
use scanner::{scan_folders, Playlist};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::IDesktopWallpaper;

use crate::ds::tokens::*;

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
    central_used_h: f32,
    bottom_used_h: f32,
    /// Garde mono-instance : conserve les handles vivants et reveille la fenetre
    /// quand une seconde instance est lancee.
    instance: instance::Primary,
}

/// Position hors ecran (valeur utilisee par Windows pour les fenetres masquees).
const OFFSCREEN_POS: egui::Pos2 = egui::pos2(-32000.0, -32000.0);

fn tray_anchor_pos_from_rect(work_right: i32, work_bottom: i32, win_size: egui::Vec2) -> egui::Pos2 {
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
            running: false,
            next_tick: Instant::now(),
            status: format!("{monitor_count} écran(s) détecté(s)"),
            interval_input,
            launch_at_startup,
            current_batch: Vec::new(),
            previous_batch: Vec::new(),
            review: None,
            hotkeys: hk,
            hotkey_conflicts,
            hotkey_handler_set: false,
            capturing: None,
            capture_ctrl: false,
            capture_alt: false,
            capture_shift: true,
            capture_win: true,
            filter_input: String::new(),
            tray: tray::Tray::new(),
            quitting: false,
            hidden: start_hidden,
            wants_tray_anchor: false,
            last_auto_size: None,
            central_used_h: 0.0,
            bottom_used_h: 0.0,
            instance,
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

    /// Ouvre le dialogue natif de sélection de dossiers (multi) et ajoute les résultats.
    fn pick_folders(&mut self) {
        if let Some(folders) = rfd::FileDialog::new().pick_folders() {
            let mut changed = false;
            for folder in folders {
                let lower = folder.to_string_lossy().to_lowercase();
                if !self.config.folders.iter().any(|f| f.to_string_lossy().to_lowercase() == lower) {
                    self.config.folders.push(folder);
                    changed = true;
                }
            }
            if changed {
                self.persist();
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

        // Reactive toujours l'affichage des fonds : si l'app a crashe apres un
        // ecran noir d'epuisement, le prochain lancement restaure le bureau sans
        // intervention manuelle. Enable(true) est idempotent quand le fond est
        // deja actif.
        let _ = wallpaper::restore_wallpaper(&self.dw);

        self.status = match rotation_status(total, remaining) {
            RotationStatus::NoImages => "Aucune image. Clique sur Rafraîchir.".into(),
            RotationStatus::AllSeen => "Toutes les images ont été vues. Recommencer ?".into(),
            RotationStatus::Remaining(n) => format!("{n} image(s) à voir"),
        };
    }

    /// Applique un batch d'images (une par moniteur) immédiatement, marque les
    /// images affichées comme vues et persiste l'historique. À l'épuisement,
    /// arrête la rotation et l'indique.
    fn apply_next(&mut self) {
        // La topologie d'affichage a pu changer depuis le lancement (ecran
        // rallume/rebranche) : on relit le nombre de moniteurs a chaque rotation
        // plutot que de se fier au compte fige au demarrage, qui laisserait sinon
        // des ecrans apparus apres coup hors rotation.
        if let Ok(n) = wallpaper::monitor_count(&self.dw) {
            self.monitor_count = n;
        }
        let Some(pl) = self.playlist.as_mut() else {
            return;
        };
        let Some(batch) = pl.next_batch(self.monitor_count as usize) else {
            // Plus aucune image non vue : on bascule tout le bureau en noir uni
            // comme signal "stock épuisé, recharger" et on arrête la rotation.
            // Les dernières images ont déjà eu leur tour à l'écran au tick
            // précédent ; c'est ce tick-ci, qui ne trouve plus rien, qui noircit.
            let _ = wallpaper::show_solid_black(&self.dw);
            self.running = false;
            self.status = "Stock épuisé : écran noir. Recharger ou recommencer.".into();
            return;
        };
        self.previous_batch = std::mem::take(&mut self.current_batch);
        // Un ecran qui echoue (ex: index transitoirement invalide apres un
        // changement de topologie) ne doit pas figer les autres : on note la
        // derniere erreur et on continue. Seules les images reellement appliquees
        // sont marquees vues, pour qu'une image non affichee puisse repasser.
        let mut last_err = None;
        let seen_before = self.seen.len();
        let unreadable_before = self.unreadable.len();
        for (i, path) in batch.iter().enumerate() {
            match wallpaper::set_wallpaper(&self.dw, i as u32, path) {
                Ok(()) => {
                    self.seen.insert(path.clone());
                }
                // Le shell refuse le fichier (format illisible, corrompu, video
                // renommee) : on l'exclut durablement du cycle et du compteur
                // (retente seulement sur "Tout reinitialiser le cycle"), au lieu
                // de le laisser consomme-mais-non-vu, ce qui bloquait le dossier
                // sous son total sans jamais l'epuiser.
                Err(wallpaper::SetError::Image(e)) => {
                    self.unreadable.insert(path.clone());
                    last_err = Some(e.to_string());
                }
                // Echec transitoire (index ecran momentanement invalide) : on ne
                // bannit pas l'image, elle pourra repasser a un prochain cycle.
                Err(wallpaper::SetError::Monitor(e)) => last_err = Some(e.to_string()),
            }
        }
        if self.seen.len() != seen_before || self.unreadable.len() != unreadable_before {
            self.persist_state();
        }
        self.current_batch = batch;
        // On garde la rotation active même sur le dernier lot : chaque image,
        // y compris la dernière, reste affichée son intervalle. C'est le tick
        // suivant (plus aucune image) qui passera l'écran en noir.
        self.status = if let Some(e) = last_err {
            format!("Erreur sur un ecran (autres appliques): {e}")
        } else if self
            .playlist
            .as_ref()
            .map(|p| p.is_exhausted())
            .unwrap_or(true)
        {
            "Dernières images affichées.".into()
        } else {
            "Fond(s) appliqué(s)".into()
        };
    }

    /// Tire une nouvelle image non vue pour l'écran `i` et l'applique. Marque
    /// l'image vue et persiste l'historique. Sans image disponible, ne fait rien.
    fn replace_on_screen(&mut self, i: usize) {
        let Some(pl) = self.playlist.as_mut() else {
            return;
        };
        let Some(mut batch) = pl.next_batch(1) else {
            return;
        };
        let path = batch.remove(0);
        match wallpaper::set_wallpaper(&self.dw, i as u32, &path) {
            Ok(()) => {
                if i < self.current_batch.len() {
                    self.current_batch[i] = path.clone();
                }
                self.seen.insert(path);
            }
            Err(wallpaper::SetError::Image(_)) => {
                // Le shell refuse le fichier : on l'exclut comme dans apply_next.
                self.unreadable.insert(path);
            }
            Err(wallpaper::SetError::Monitor(_)) => {
                // Topologie transitoire : l'image n'est ni vue ni exclue,
                // elle repassera au prochain cycle.
            }
        }
        self.persist_state();
    }

    /// Bannit `path` (exclu durablement, fichier intact).
    fn ban(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
        if !self.config.banned.contains(&path) {
            self.config.banned.push(path.clone());
            self.persist();
        }
        self.seen.remove(&path);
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
                self.review = Some(ReviewKind::Current);
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            ReviewPrevious => {
                self.review = Some(ReviewKind::Previous);
            }
            Next => self.apply_next(),
            Pause => self.running = !self.running,
        }
    }

    /// Envoie `path` à la Corbeille et retire l'image de la rotation.
    fn recycle(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
        match shellops::recycle(&path) {
            Ok(()) => {
                if let Some(pl) = self.playlist.as_mut() {
                    pl.remove(&path);
                }
                if kind == ReviewKind::Current {
                    self.replace_on_screen(screen);
                }
                self.status = "Image envoyée à la Corbeille".into();
            }
            Err(e) => self.status = format!("Erreur Corbeille: {e}"),
        }
    }
}

/// Convertit la préférence de thème persistée en préférence egui.
fn theme_preference(mode: ThemeMode) -> egui::ThemePreference {
    match mode {
        ThemeMode::Light => egui::ThemePreference::Light,
        ThemeMode::Dark => egui::ThemePreference::Dark,
        ThemeMode::Auto => egui::ThemePreference::System,
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Applique la préférence de thème (clair / sombre / suivi système).
        ctx.set_theme(theme_preference(self.config.theme));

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
                tray::TrayAction::Next => self.apply_next(),
                tray::TrayAction::StartStop => {
                    self.running = !self.running;
                    if self.running {
                        if self.playlist.is_none() {
                            self.refresh();
                        }
                        self.apply_next();
                        self.next_tick =
                            Instant::now() + Duration::from_secs(self.config.interval_secs);
                    }
                }
                tray::TrayAction::Pause => self.running = !self.running,
                tray::TrayAction::ReviewCurrent => {
                    self.review = Some(ReviewKind::Current);
                    self.show_from_tray(ctx);
                }
                tray::TrayAction::Show => {
                    self.show_from_tray(ctx);
                }
                tray::TrayAction::Quit => {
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
                    } => egui_key_to_code(*key),
                    _ => None,
                })
            });
            if let Some(code) = pressed_code {
                let combo = build_combo_str(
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

        // Timer : on n'agit que si l'instant prévu est dépassé.
        if self.running && Instant::now() >= self.next_tick {
            self.apply_next();
            self.next_tick = Instant::now() + Duration::from_secs(self.config.interval_secs);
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

        // Barre de titre : outer - inner. Fallback 32 px si viewports pas encore remplis.
        let title_bar_h = ctx.input(|i| {
            i.viewport()
                .outer_rect
                .zip(i.viewport().inner_rect)
                .map(|(o, r)| (o.height() - r.height()).max(0.0))
                .unwrap_or(32.0)
        });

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
            let label = if self.running {
                "Arrêter"
            } else {
                "Démarrer"
            };
            if ui.button(label).clicked() {
                self.running = !self.running;
                if self.running {
                    if self.playlist.is_none() {
                        self.refresh();
                    }
                    self.apply_next();
                    self.next_tick =
                        Instant::now() + Duration::from_secs(self.config.interval_secs);
                }
            }

            ui.add_space(SPACING_XS);
            ui.horizontal(|ui| {
                if ui.button("Revoir en cours").clicked() {
                    self.review = Some(ReviewKind::Current);
                }
                if ui.button("Revoir précédentes").clicked() {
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
                egui::ScrollArea::vertical()
                    .id_salt("revue_scroll")
                    .max_height(SCROLL_REVIEW_H)
                    .show(ui, |ui| {
                        for (i, path) in batch.iter().enumerate() {
                            let dims = wallpaper::monitor_rect(&self.dw, i as u32)
                                .map(|r| format!("{}x{}", r.right - r.left, r.bottom - r.top))
                                .unwrap_or_default();
                            let name = path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            ui.horizontal(|ui| {
                                let line = format!("Ecran {} ({dims}) — {name}", i + 1);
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
                }
            }

            // Section repliable de personnalisation des raccourcis.
            ui.separator();
            egui::CollapsingHeader::new("Raccourcis").show(ui, |ui| {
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
                    (hotkeys::HotkeyAction::Next, "Image suivante"),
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
                            ui.colored_label(
                                egui::Color32::RED,
                                format!("{} (deja utilise)", display_combo(combo)),
                            );
                        } else {
                            ui.label(display_combo(combo));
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
            egui::CollapsingHeader::new(ban_header)
                .id_salt("bannissements")
                .show(ui, |ui| {
                    if self.config.banned.is_empty() {
                        ui.label("Aucune image bannie.");
                    } else {
                        egui::ScrollArea::vertical()
                            .id_salt("ban_scroll")
                            .max_height(SCROLL_BAN_H)
                            .show(ui, |ui| {
                                for (i, path) in self.config.banned.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(elide_start(&path.display().to_string(), ELIDE_BAN))
                                            .on_hover_text(path.display().to_string());
                                        if ui.small_button("Debannir").clicked() {
                                            to_unban = Some(i);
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

            ui.separator();
            if ui
                .checkbox(
                    &mut self.launch_at_startup,
                    "Lancer au démarrage de Windows",
                )
                .changed()
            {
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
            });

            if ui.button("Tout réinitialiser le cycle").clicked() {
                self.seen.clear();
                // On retente aussi les fichiers marques illisibles : la
                // reinitialisation complete repart d'une ardoise vierge.
                self.unreadable.clear();
                self.persist_state();
                self.refresh();
                self.status = "Cycle réinitialisé.".into();
            }

            ui.add_space(SPACING_XS);
            let mut recursive = self.config.recursive;
            if ui
                .checkbox(&mut recursive, "Inclure les sous-dossiers")
                .changed()
            {
                self.config.recursive = recursive;
                self.persist();
                self.refresh();
            }

            // Calcul des infos par dossier pour la synthese et le tri.
            let infos: Vec<FolderInfo> = self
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

            let n_dossiers = infos.len();
            let n_epuises = infos
                .iter()
                .filter(|info| info.total > 0 && info.vues >= info.total)
                .count();
            let total_vues: usize = infos.iter().map(|info| info.vues).sum();
            let total_images: usize = infos.iter().map(|info| info.total).sum();
            let ordre = ordre_dossiers(&infos, self.config.folder_sort, &self.filter_input);
            let n_affiches = ordre.len();

            // Ligne de synthese.
            ui.horizontal(|ui| {
                ui.label(format!("{n_dossiers} dossiers"));
                ui.label("—");
                if n_epuises > 0 {
                    ui.colored_label(
                        egui::Color32::from_rgb(180, 140, 0),
                        format!("{n_epuises} epuises"),
                    );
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
                ui.add(egui::TextEdit::singleline(&mut self.filter_input).desired_width(FILTER_INPUT_W));
                if ui.button("Effacer").clicked() {
                    self.filter_input.clear();
                }
            });

            // Liste des dossiers : occupe tout l'espace disponible jusqu'au
            // bord de la zone de travail, puis scrolle.
            // above_list_h = hauteur de tout le contenu place avant la liste.
            let above_list_h = ui.cursor().top() - ui.min_rect().min.y;
            let list_max_h = {
                let w = work_area_rect();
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
                        // Compteur vues/total derive du cache et de l'ensemble seen
                        // (aucune relecture disque). Cache vide avant le 1er refresh.
                        let images = self.folder_images.get(idx);
                        let scanned = images.is_some();
                        let total = images.map(|v| v.len()).unwrap_or(0);
                        let seen = images
                            .map(|v| v.iter().filter(|p| self.seen.contains(*p)).count())
                            .unwrap_or(0);
                        ui.horizontal(|ui| {
                            if ui.small_button("✕").clicked() {
                                to_remove = Some(idx);
                            }
                            let full = f.display().to_string();
                            // Troncature manuelle (debut elide) : `Label::truncate()`
                            // provoque une boucle de repaint permanente. Chemin
                            // complet au survol.
                            ui.label(elide_start(&full, ELIDE_FOLDER)).on_hover_text(&full);
                            // Compteur vues/total ; orange si epuise, rouge si vide.
                            if scanned && total == 0 {
                                ui.colored_label(
                                    egui::Color32::from_rgb(200, 80, 0),
                                    "aucune image",
                                );
                            } else if total > 0 && seen >= total {
                                ui.colored_label(
                                    egui::Color32::from_rgb(180, 140, 0),
                                    format!("epuise {seen}/{total}"),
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
            // Auto-sizing base sur le nombre TOTAL de dossiers (pas la liste filtree)
            // pour eviter qu'un InnerSize soit envoye a chaque frappe dans le filtre
            // (ce qui ferait perdre le focus au champ de saisie).
            let row_h = ctx.style().spacing.interact_size.y
                + ctx.style().spacing.item_spacing.y;
            let full_list_h = (self.config.folders.len() as f32 * row_h).min(list_max_h);
            self.central_used_h = above_list_h + full_list_h;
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
                }
                self.persist_state();
                self.refresh();
            }
        });

        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if !self.hidden && !is_maximized {
            let work = work_area_rect();
            let ppp = ctx.pixels_per_point();
            let work_h = (work.bottom - work.top) as f32 / ppp;
            // max_h = zone de travail - barre de titre - marges : garantit que la
            // fenetre (inner + title_bar) tient dans la zone et que l'ancrage tray
            // ne produit pas de position negative.
            let max_h = (work_h - title_bar_h - TRAY_MARGIN * 2.0).max(WINDOW_MIN_H);
            let desired = egui::vec2(
                WINDOW_MIN_W,
                (self.central_used_h + self.bottom_used_h).clamp(WINDOW_MIN_H, max_h),
            );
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

/// Convertit une touche egui en code physique global-hotkey (`"KeyV"`, `"Space"`, etc.).
///
/// Renvoie `None` pour les touches non prises en charge (modificateurs, touches
/// système, etc.). Fonction pure pour faciliter les tests unitaires.
fn egui_key_to_code(key: egui::Key) -> Option<&'static str> {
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

/// Tronque `s` par le debut (en preservant la fin, plus parlante pour un chemin)
/// a au plus `max` caracteres, prefixe d'une ellipse si raccourci.
fn elide_start(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        return s.to_string();
    }
    let keep = max.saturating_sub(1);
    let tail: String = chars[chars.len() - keep..].iter().collect();
    format!("…{tail}")
}

/// Formate un combo de raccourci pour l'affichage (notation technique -> lisible).
/// "super+shift+KeyV" -> "Win+Maj+V", "super+shift+Space" -> "Win+Maj+Espace".
fn display_combo(combo: &str) -> String {
    combo
        .split('+')
        .map(|p| match p {
            "super" => "Win".to_string(),
            "shift" => "Maj".to_string(),
            "ctrl" => "Ctrl".to_string(),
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

/// Informations resumees sur un dossier pour le tri et la synthese de la liste.
pub struct FolderInfo {
    pub chemin: String,
    pub vues: usize,
    pub total: usize,
}

/// Renvoie les indices originaux de `infos` selon le tri et le filtre.
/// Le filtre est une sous-chaine insensible a la casse sur le chemin complet.
/// Un filtre vide laisse passer tous les dossiers.
/// La fonction ne modifie jamais l'ordre de config.folders ni de folder_images.
pub fn ordre_dossiers(infos: &[FolderInfo], tri: FolderSort, filtre: &str) -> Vec<usize> {
    let filtre_lower = filtre.to_lowercase();
    let mut indices: Vec<usize> = (0..infos.len())
        .filter(|&i| {
            filtre_lower.is_empty() || infos[i].chemin.to_lowercase().contains(&filtre_lower)
        })
        .collect();
    match tri {
        FolderSort::Ajout => {}
        FolderSort::Nom => {
            let mut keyed: Vec<(usize, String)> = indices
                .iter()
                .map(|&i| (i, infos[i].chemin.to_lowercase()))
                .collect();
            keyed.sort_by(|(_, a), (_, b)| a.cmp(b));
            indices = keyed.into_iter().map(|(i, _)| i).collect();
        }
        FolderSort::Avancement => {
            indices.sort_by(|&a, &b| {
                let ratio = |info: &FolderInfo| -> (bool, std::cmp::Reverse<u64>) {
                    if info.total == 0 {
                        // total nul : place en dernier
                        return (true, std::cmp::Reverse(0));
                    }
                    // Ratio en millionieme pour eviter la division flottante
                    let r = info.vues as u64 * 1_000_000 / info.total as u64;
                    (false, std::cmp::Reverse(r))
                };
                ratio(&infos[a]).cmp(&ratio(&infos[b]))
            });
        }
    }
    indices
}

/// Construit la chaîne combo global-hotkey à partir des modificateurs et du code.
///
/// Ordre des modificateurs : super (Win), shift, control, alt — conformément
/// à la convention de `HotKey::into_string` de la crate.
fn build_combo_str(ctrl: bool, alt: bool, shift: bool, win: bool, code: &str) -> String {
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
mod ordre_dossiers_tests {
    use super::{ordre_dossiers, FolderInfo, FolderSort};

    fn fi(chemin: &str, vues: usize, total: usize) -> FolderInfo {
        FolderInfo {
            chemin: chemin.into(),
            vues,
            total,
        }
    }

    #[test]
    fn ordre_dossiers_ajout_preserve_ordre() {
        let infos = vec![fi("alpha", 0, 1), fi("beta", 0, 1), fi("gamma", 0, 1)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "");
        assert_eq!(res, vec![0, 1, 2]);
    }

    #[test]
    fn ordre_dossiers_nom_tri_insensible() {
        let infos = vec![fi("Zebra", 0, 0), fi("apple", 0, 0), fi("Mango", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Nom, "");
        // insensible a la casse : apple(1), mango(2), zebra(0)
        assert_eq!(res, vec![1, 2, 0]);
    }

    #[test]
    fn ordre_dossiers_avancement_decroissant() {
        // index 0: 2/4 ratio=500_000
        // index 1: 3/3 ratio=1_000_000
        // index 2: 0/5 ratio=0
        // index 3: total==0 -> place en dernier
        let infos = vec![fi("a", 2, 4), fi("b", 3, 3), fi("c", 0, 5), fi("d", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Avancement, "");
        assert_eq!(res, vec![1, 0, 2, 3]);
    }

    #[test]
    fn ordre_dossiers_filtre_sous_chaine() {
        // "Artist" -> "artist" contient "art" (debut)
        // "zebra"  -> "zebra" ne contient pas "art"
        // "Martial" -> "martial" contient "art" (m-a-r-t...)
        let infos = vec![fi("Artist", 0, 0), fi("zebra", 0, 0), fi("Martial", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "art");
        assert_eq!(res, vec![0, 2]);
    }

    #[test]
    fn ordre_dossiers_filtre_vide_tout_passe() {
        let infos = vec![fi("a", 0, 0), fi("b", 0, 0), fi("c", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "");
        assert_eq!(res.len(), 3);
    }

    #[test]
    fn ordre_dossiers_indices_originaux_preservation() {
        let infos = vec![fi("Zebra", 0, 0), fi("Apple", 0, 0), fi("Mango", 0, 0)];
        let reference = ["Zebra", "Apple", "Mango"];
        let ordre = ordre_dossiers(&infos, FolderSort::Nom, "");
        // Premier indice renvoye = Apple (alphabetiquement premier)
        let premier_idx = ordre[0];
        assert_eq!(reference[premier_idx], "Apple");
    }
}

#[cfg(test)]
mod hotkey_ui_tests {
    use super::{build_combo_str, egui_key_to_code, rotation_status, RotationStatus};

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
        // 10 caracteres max -> ellipse + 9 derniers.
        assert_eq!(super::elide_start("0123456789ABCDEF", 10), "…789ABCDEF");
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
