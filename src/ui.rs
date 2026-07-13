use crate::config::{FolderSort, Hotkeys, ThemeMode, MIN_INTERVAL_SECS};
use crate::ds::*;
use crate::folders::{ordre_bans, ordre_dossiers};
use crate::hotkeys;
use crate::rotation::review_label;
use crate::{shellops, startup, App, ReviewKind};

impl App {
    /// Affiche le panneau du bas (intervalle, commandes, revue, raccourcis,
    /// bannissements, demarrage, theme, statut). Capture la hauteur du contenu
    /// dans `self.bottom_used_h` pour le calcul de hauteur du panneau central.
    pub(crate) fn ui_panneau_bas(&mut self, ctx: &egui::Context) {
        // REGLE EGUI : TopBottomPanel doit etre declare AVANT le CentralPanel.
        egui::TopBottomPanel::bottom("panneau_bas").show(ctx, |ui| {
            section_separator(ui);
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
            if toggle_button(
                ui,
                self.running,
                &icon_label(Icon::Square, "Arrêter"),
                &icon_label(Icon::Play, "Démarrer"),
            ) {
                self.running = !self.running;
                crate::diag::log(&format!(
                    "running={} cause=bouton demarrer/arreter",
                    self.running
                ));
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
                if ui
                    .button(icon_label(Icon::SkipForward, "Fond suivant"))
                    .clicked()
                {
                    self.action_next();
                }
                if ui
                    .button(icon_label(Icon::SkipBack, "Fond précédent"))
                    .clicked()
                {
                    self.action_previous();
                }
            });

            ui.add_space(SPACING_XS);
            ui.horizontal(|ui| {
                if ui
                    .button(icon_label(Icon::Eye, "Revoir en cours"))
                    .clicked()
                {
                    self.review_dims = self.compute_review_dims(self.current_batch.len());
                    self.review = Some(ReviewKind::Current);
                }
                if ui
                    .button(icon_label(Icon::History, "Revoir précédentes"))
                    .clicked()
                {
                    self.review_dims = self.compute_review_dims(self.previous_batch.len());
                    self.review = Some(ReviewKind::Previous);
                }
            });

            if let Some(kind) = self.review {
                let batch = match kind {
                    ReviewKind::Current => self.current_batch.clone(),
                    ReviewKind::Previous => self.previous_batch.clone(),
                };
                // Ensemble des chemins video en cours de lecture, collecte avant
                // la boucle pour eviter un conflit d'emprunt avec &mut self dans
                // le closure egui. Le seek est applique apres la boucle.
                let video_paths: Vec<std::path::PathBuf> =
                    self.videos.iter().map(|v| v.path.clone()).collect();
                section_separator(ui);
                ui.label(match kind {
                    ReviewKind::Current => "Images en cours :",
                    ReviewKind::Previous => "Images précédentes :",
                });
                // Seek demande pendant la boucle : (chemin, secondes).
                let mut seek_pending: Option<(std::path::PathBuf, i64)> = None;
                bounded_scroll(ui, "revue_scroll", SCROLL_REVIEW_H, |ui| {
                    for (i, path) in batch.iter().enumerate() {
                        // Dimensions calculees une seule fois a l'ouverture (review_dims) :
                        // pas d'appel COM a chaque frame.
                        let dims = self.review_dims.get(i).cloned().unwrap_or_default();
                        // Duree du media, servie par le cache par chemin (le lot
                        // peut changer pendant que la revue est ouverte).
                        let dur = self.review_duration(path);
                        // Ligne video en lecture : deux boutons de seek en plus.
                        let seekable = kind == ReviewKind::Current && video_paths.contains(path);
                        ui.horizontal(|ui| {
                            let line = review_label(i, &dims, path);
                            // Layout droite-a-gauche : les boutons sont ajoutes en
                            // premier (de droite vers la gauche), le libelle prend
                            // la largeur restante et s'elide en pixels.
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // Boutons de seek relatif : uniquement pour les
                                    // videos du lot en cours effectivement en lecture.
                                    // Ordre RTL inverse l'ordre visuel voulu.
                                    if seekable {
                                        if ui.small_button("+10 min").clicked() {
                                            seek_pending = Some((path.clone(), 600));
                                        }
                                        if ui.small_button("+1 min").clicked() {
                                            seek_pending = Some((path.clone(), 60));
                                        }
                                    }
                                    if small_button_danger(
                                        ui,
                                        &icon_label(Icon::Trash2, "Corbeille"),
                                    )
                                    .clicked()
                                    {
                                        self.recycle(path.clone(), i, kind);
                                    }
                                    if small_button_danger(ui, &icon_label(Icon::Ban, "Bannir"))
                                        .clicked()
                                    {
                                        self.ban(path.clone(), i, kind);
                                    }
                                    if ui
                                        .small_button(icon_label(Icon::FolderOpen, "Ouvrir"))
                                        .clicked()
                                    {
                                        shellops::open_in_viewer(path);
                                    }
                                    // Duree du media (videos uniquement, chaine vide
                                    // sinon), en couleur d'accent du theme pour la
                                    // lisibilite.
                                    if !dur.is_empty() {
                                        ui.colored_label(ui.visuals().hyperlink_color, &dur);
                                    }
                                    // Libelle elide en pixels, chemin complet au survol.
                                    label_elide_px(ui, &line, &path.display().to_string());
                                },
                            );
                        });
                    }
                });
                // Appliquer le seek en dehors de la boucle et du closure egui.
                if let Some((seek_path, secs)) = seek_pending {
                    if let Some(session) = self.videos.iter().find(|v| v.path == seek_path) {
                        session.seek_relative(secs);
                    }
                }
                if ui.button(icon_label(Icon::X, "Fermer la revue")).clicked() {
                    self.review = None;
                    self.review_dims.clear();
                    self.review_durations.clear();
                }
            }

            // Section repliable de personnalisation des raccourcis.
            section_separator(ui);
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
                        } else if ui
                            .small_button(icon_label(Icon::Keyboard, "Definir la touche"))
                            .clicked()
                        {
                            set_action = Some(*action);
                        }
                    });
                }

                ui.add_space(SPACING_XS);
                if ui
                    .button(icon_label(Icon::RotateCcw, "Reinitialiser les raccourcis"))
                    .clicked()
                {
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
            section_separator(ui);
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
                            let full = path.display().to_string();
                            ui.horizontal(|ui| {
                                // Layout droite-a-gauche : boutons ancres a droite,
                                // libelle prend la largeur restante.
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if small_button_danger(
                                            ui,
                                            &icon_label(Icon::Trash2, "Supprimer"),
                                        )
                                        .clicked()
                                        {
                                            to_recycle = Some(idx_reel);
                                        }
                                        if ui
                                            .small_button(icon_label(Icon::Undo2, "Debannir"))
                                            .clicked()
                                        {
                                            to_unban = Some(idx_reel);
                                        }
                                        if ui
                                            .small_button(icon_label(Icon::FolderOpen, "Ouvrir"))
                                            .clicked()
                                        {
                                            shellops::open_in_viewer(path);
                                        }
                                        label_elide_px(ui, &full, &full);
                                    },
                                );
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

            section_separator(ui);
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

            section_separator(ui);
            ui.label(&self.status);
            // Capture apres le dernier widget : min_rect.height() = hauteur du
            // contenu du panneau, independante de la taille de la fenetre.
            self.bottom_used_h = ui.min_rect().height();
        });
    }

    /// Affiche le panneau central (titre, dossiers, liste scrollable).
    ///
    /// Parametres supplementaires issus de update() :
    /// - `work_area` : RECT de la zone de travail Windows, calcule une seule fois
    ///   par frame dans update() via `work_area_rect()` et reutilise ici pour le
    ///   calcul de `list_max_h`. Evite un second appel systeme par frame.
    /// - `title_bar_h` : hauteur de la barre de titre en pixels logiques, calculee
    ///   une seule fois dans update() et necessaire au meme calcul de `list_max_h`.
    pub(crate) fn ui_panneau_central(
        &mut self,
        ctx: &egui::Context,
        work_area: windows::Win32::Foundation::RECT,
        title_bar_h: f32,
    ) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // Titre : heading a gauche, bouton compact a droite (layout RTL).
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let libelle = if self.config.compact {
                        "Afficher la liste"
                    } else {
                        "Masquer la liste"
                    };
                    if ui.small_button(libelle).clicked() {
                        self.config.compact = !self.config.compact;
                        self.persist();
                        self.last_auto_size = None;
                        self.wants_tray_anchor = true;
                    }
                    // heading dans un sous-layout LTR pour qu'il prenne la largeur restante.
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.heading("Wallpaper Rotator");
                    });
                });
            });
            section_separator(ui);

            ui.horizontal(|ui| {
                if ui
                    .button(icon_label(Icon::FolderPlus, "Ajouter un dossier"))
                    .clicked()
                {
                    self.pick_folders();
                }
                if ui
                    .button(icon_label(Icon::RefreshCw, "Rafraîchir les dossiers"))
                    .clicked()
                {
                    self.refresh();
                }
                // Retirer tous les dossiers d'un coup, avec confirmation en
                // deux clics (le retrait unitaire reste le petit bouton croix).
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
                    if ui.button(icon_label(Icon::X, "Annuler")).clicked() {
                        self.confirm_remove_all = false;
                    }
                } else if ui
                    .add_enabled(
                        !self.config.folders.is_empty(),
                        egui::Button::new(icon_label(Icon::Trash2, "Tout retirer")),
                    )
                    .clicked()
                {
                    self.confirm_remove_all = true;
                }
            });

            if button_danger(
                ui,
                &icon_label(Icon::RotateCcw, "Tout réinitialiser le cycle"),
            )
            .clicked()
            {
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

            if !self.config.compact {
                // Controles tri + filtre (masques en mode compact).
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
                                .selectable_value(
                                    &mut self.config.folder_sort,
                                    FolderSort::Nom,
                                    "Nom",
                                )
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
                    if ui.button(icon_label(Icon::X, "Effacer")).clicked() {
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
                                // Le bouton X reste ancre a gauche, hors du sous-layout RTL.
                                if ui.small_button(char::from(Icon::X).to_string()).clicked() {
                                    to_remove = Some(idx);
                                }
                                let full = f.display().to_string();
                                // Layout droite-a-gauche : Recommencer, compteur,
                                // puis libelle elide en pixels (prend la largeur restante).
                                // Troncature manuelle : `Label::truncate()` provoque une
                                // boucle de repaint permanente (piege documente).
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        // Recommencer ce dossier : toujours visible, inactif
                                        // tant qu'aucune image de ce dossier n'est vue.
                                        if ui
                                            .add_enabled(
                                                seen > 0,
                                                egui::Button::new(icon_label(
                                                    Icon::RotateCcw,
                                                    "Recommencer",
                                                ))
                                                .small(),
                                            )
                                            .clicked()
                                        {
                                            reset_folder = Some(idx);
                                        }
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
                                        // Libelle elide en pixels, prend la largeur restante.
                                        label_elide_px(ui, &full, &full);
                                    },
                                );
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
            }

            // Capture apres le dernier widget : hauteur du contenu reellement
            // place, mesuree par l'avancee du curseur. PIEGE : min_rect().height()
            // ne convient pas ici car CentralPanel fait expand_to_include_rect
            // (max_rect) et son min_rect couvre donc toujours le panneau entier.
            self.central_used_h = ui.cursor().top() - ui.min_rect().min.y;
        });
    }
}
