//! Wallpaper Rotator — rotation discrète de fonds d'écran multiécran.
//!
//! Conçu pour une machine de MAO : aucune boucle CPU active pendant l'attente
//! (egui dort via `request_repaint_after`), aucune activité disque entre deux
//! ticks, aucune image chargée en RAM (décodage délégué au shell Windows).

#![windows_subsystem = "windows"] // pas de console au lancement

mod config;
mod scanner;
mod shellops;
mod startup;
mod wallpaper;

use config::{Config, MIN_INTERVAL_SECS};
use scanner::{scan_folders, Playlist};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::IDesktopWallpaper;

/// État de l'application maintenu par egui entre les frames.
struct App {
    config: Config,
    config_path: PathBuf,
    dw: IDesktopWallpaper,
    monitor_count: u32,
    playlist: Option<Playlist>,
    running: bool,
    next_tick: Instant,
    status: String,
    interval_input: String,
    launch_at_startup: bool,
}

impl App {
    /// Initialise l'app : instance wallpaper (COM déjà init), config chargée.
    fn new() -> Self {
        let config_path = config_path();
        let config = Config::load(&config_path);
        let (dw, monitor_count) =
            wallpaper::create_desktop_wallpaper().expect("Échec init IDesktopWallpaper");
        let interval_input = config.interval_secs.to_string();
        let launch_at_startup = startup::is_enabled();
        Self {
            config,
            config_path,
            dw,
            monitor_count,
            playlist: None,
            running: false,
            next_tick: Instant::now(),
            status: format!("{monitor_count} écran(s) détecté(s)"),
            interval_input,
            launch_at_startup,
        }
    }

    /// Ouvre le dialogue natif de sélection de dossier et ajoute le résultat.
    fn pick_folder(&mut self) {
        if let Some(folder) = pick_folder_dialog() {
            if !self.config.folders.contains(&folder) {
                self.config.folders.push(folder);
                let _ = self.config.save(&self.config_path);
            }
        }
    }

    /// (Re)scanne les dossiers et reconstruit la playlist.
    fn refresh(&mut self) {
        let paths = scan_folders(&self.config.folders);
        let count = paths.len();
        self.playlist = Some(Playlist::new(paths));
        self.status = format!("{count} image(s) trouvée(s)");
    }

    /// Applique un batch d'images (une par moniteur) immédiatement.
    fn apply_next(&mut self) {
        let Some(pl) = self.playlist.as_mut() else {
            return;
        };
        if pl.is_empty() {
            self.status = "Aucune image. Clique sur Rafraîchir.".into();
            self.running = false;
            return;
        }
        if let Some(batch) = pl.next_batch(self.monitor_count as usize) {
            for (i, path) in batch.iter().enumerate() {
                if let Err(e) = wallpaper::set_wallpaper(&self.dw, i as u32, path) {
                    self.status = format!("Erreur: {e}");
                    return;
                }
            }
            self.status = "Fond(s) appliqué(s)".into();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Timer : on n'agit que si l'instant prévu est dépassé.
        if self.running && Instant::now() >= self.next_tick {
            self.apply_next();
            self.next_tick = Instant::now() + Duration::from_secs(self.config.interval_secs);
        }

        // Sommeil réel : egui est event-driven. On ne programme un réveil que
        // si on tourne. Sans interaction ni tick, aucune frame n'est rendue.
        if self.running {
            let remaining = self.next_tick.saturating_duration_since(Instant::now());
            ctx.request_repaint_after(remaining.min(Duration::from_secs(1)));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Wallpaper Rotator");
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("Ajouter un dossier").clicked() {
                    self.pick_folder();
                }
                if ui.button("Rafraîchir les dossiers").clicked() {
                    self.refresh();
                }
            });

            ui.add_space(4.0);
            ui.label("Dossiers :");
            let mut to_remove = None;
            egui::ScrollArea::vertical()
                .max_height(140.0)
                .show(ui, |ui| {
                    for (i, f) in self.config.folders.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.small_button("✕").clicked() {
                                to_remove = Some(i);
                            }
                            ui.label(f.display().to_string());
                        });
                    }
                });
            if let Some(i) = to_remove {
                self.config.folders.remove(i);
                let _ = self.config.save(&self.config_path);
            }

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
                    let _ = self.config.save(&self.config_path);
                }
            });

            ui.add_space(6.0);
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

            ui.separator();
            ui.label(&self.status);
        });
    }
}

/// Chemin du fichier de config (à côté de l'exécutable).
fn config_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("config.json")))
        .unwrap_or_else(|| PathBuf::from("config.json"))
}

/// Dialogue natif Windows de sélection de dossier (rfd, backend Win32).
fn pick_folder_dialog() -> Option<PathBuf> {
    rfd::FileDialog::new().pick_folder()
}

fn main() -> eframe::Result<()> {
    // COM en STA pour IDesktopWallpaper (compatible avec l'init STA de rfd).
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 480.0])
            .with_resizable(true),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Wallpaper Rotator",
        options,
        Box::new(|_cc| Ok(Box::new(App::new()))),
    );

    unsafe {
        CoUninitialize();
    }
    result
}
