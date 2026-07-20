use crate::config::{FolderSort, Hotkeys, ThemeMode, MIN_INTERVAL_SECS};
use crate::ds::*;
use crate::folders::{ordre_bans, ordre_dossiers};
use crate::hotkeys;
use crate::i18n::{tr, TrKey};
use crate::rotation::{indices_ecrans_actifs, review_label};
use crate::{shellops, startup, App, ReviewKind};

/// Textures bitmap stitch chargees une seule fois au premier rendu.
pub(crate) struct StitchTextures {
    /// Icone applicative 64x64 (vignette mode compact).
    pub app_icon: egui::TextureHandle,
    /// Icone "+1 min" 48x48 (bouton seek).
    pub plus1: egui::TextureHandle,
    /// Icone "+10 min" 48x48 (bouton seek).
    pub plus10: egui::TextureHandle,
    /// Icone fleches circulaires 32x32 (bouton Reinitialiser le cycle, maquette).
    pub reset: egui::TextureHandle,
    /// Drapeau France 24x16 (selecteur de langue).
    pub flag_fr: egui::TextureHandle,
    /// Drapeau Royaume-Uni 24x16 (selecteur de langue).
    pub flag_en: egui::TextureHandle,
}

impl App {
    // --- Actions metier extraites (une seule copie de chaque logique) ---

    /// Logique metier "Tout retirer" : efface dossiers + cache, persiste, rafraichit.
    /// Appelant responsable de gerer confirm_remove_all avant/apres.
    fn action_tout_retirer(&mut self) {
        let n = self.config.folders.len();
        self.config.folders.clear();
        self.folder_images.clear();
        self.persist();
        self.refresh();
        self.status = format!("{n}{}", tr(self.lang, TrKey::StatutDossiersRetiresSuffixe));
        self.confirm_remove_all = false;
    }

    /// Logique metier "Reinitialiser le cycle" : vide seen/unreadable, persiste,
    /// rafraichit.
    fn action_reset_cycle(&mut self) {
        self.seen.clear();
        self.folder_infos_dirty = true;
        self.unreadable.clear();
        self.persist_state();
        self.refresh();
        self.status = tr(self.lang, TrKey::StatutCycleReinitialise).into();
    }

    /// Applique l'etat courant de `launch_at_startup` au registre Windows et met a
    /// jour le statut ; resynchronise le drapeau sur le registre en cas d'erreur.
    fn apply_startup_setting(&mut self) {
        match startup::set_enabled(self.launch_at_startup) {
            Ok(()) => {
                self.status = if self.launch_at_startup {
                    tr(self.lang, TrKey::StatutDemarrageActive).into()
                } else {
                    tr(self.lang, TrKey::StatutDemarrageDesactive).into()
                };
            }
            Err(e) => {
                self.status = format!("{}{e}", tr(self.lang, TrKey::PrefixeErreurDemarrageAuto));
                // Resynchronise sur l'etat reel du registre.
                self.launch_at_startup = startup::is_enabled();
            }
        }
    }

    /// Cree les trois textures bitmap stitch UNE SEULE FOIS (a la premiere frame).
    /// Sans effet apres la premiere initialisation.
    fn ensure_stitch_textures(&mut self, ctx: &egui::Context) {
        if self.stitch_tex.is_some() {
            return;
        }
        let app_icon = ctx.load_texture(
            "stitch-app",
            egui::ColorImage::from_rgba_unmultiplied(
                [64, 64],
                include_bytes!("../assets/stitch/app-64.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let plus1 = ctx.load_texture(
            "stitch-plus1",
            egui::ColorImage::from_rgba_unmultiplied(
                [48, 48],
                include_bytes!("../assets/stitch/plus1-48.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let plus10 = ctx.load_texture(
            "stitch-plus10",
            egui::ColorImage::from_rgba_unmultiplied(
                [48, 48],
                include_bytes!("../assets/stitch/plus10-48.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let reset = ctx.load_texture(
            "stitch-reset",
            egui::ColorImage::from_rgba_unmultiplied(
                [32, 32],
                include_bytes!("../assets/stitch/reset-32.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let flag_fr = ctx.load_texture(
            "stitch-flag-fr",
            egui::ColorImage::from_rgba_unmultiplied(
                [24, 16],
                include_bytes!("../assets/stitch/flag-fr-24.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let flag_en = ctx.load_texture(
            "stitch-flag-en",
            egui::ColorImage::from_rgba_unmultiplied(
                [24, 16],
                include_bytes!("../assets/stitch/flag-en-24.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        self.stitch_tex = Some(StitchTextures {
            app_icon,
            plus1,
            plus10,
            reset,
            flag_fr,
            flag_en,
        });
    }

    /// Selecteur de langue : bouton montrant UNIQUEMENT le drapeau de la langue
    /// courante (pas de code replie). Geometrie imposee par l'appelant (largeur,
    /// hauteur, taille du drapeau) pour s'aligner sur la rangee qui le contient :
    /// 40 x h_btn / drapeau 24x16 en compact, 48x48 / drapeau 36x24 en etendu
    /// (meme encombrement visuel que l'icone applicative). Au clic, ouvre un
    /// popup listant les drapeaux seuls (sans code) pour les deux langues.
    /// Repli texte "FR"/"EN" (meme geometrie) si les textures stitch ne sont pas
    /// encore chargees. Au changement : langue effective mise a jour,
    /// config.language = Some(..), sauvegarde immediate ; egui se redessine a la
    /// frame suivante et le tray est resynchronise par update() (lot 5).
    fn ui_selecteur_langue(
        &mut self,
        ui: &mut egui::Ui,
        largeur: f32,
        hauteur: f32,
        drapeau: egui::Vec2,
    ) {
        let icon_courant = self
            .stitch_tex
            .as_ref()
            .map(|t| match self.lang {
                crate::i18n::Lang::Fr => t.flag_fr.id(),
                crate::i18n::Lang::En => t.flag_en.id(),
            })
            .map(|id| egui::load::SizedTexture::new(id, drapeau));
        let code_courant = match self.lang {
            crate::i18n::Lang::Fr => "FR",
            crate::i18n::Lang::En => "EN",
        };
        // Repli texte si pas de drapeau charge : sinon le bouton serait vide.
        let texte_bouton = if icon_courant.is_some() {
            ""
        } else {
            code_courant
        };
        let bouton =
            button_icon_text_centered(ui, largeur, hauteur, icon_courant, None, texte_bouton, true);
        let popup_id = ui.make_persistent_id("selecteur-langue-popup");
        if bouton.clicked() {
            ui.memory_mut(|mem| mem.toggle_popup(popup_id));
        }
        let avant = self.lang;
        egui::popup::popup_below_widget(
            ui,
            popup_id,
            &bouton,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_min_width(largeur);
                for (lang, code, tex) in [
                    (
                        crate::i18n::Lang::Fr,
                        "FR",
                        self.stitch_tex.as_ref().map(|t| t.flag_fr.id()),
                    ),
                    (
                        crate::i18n::Lang::En,
                        "EN",
                        self.stitch_tex.as_ref().map(|t| t.flag_en.id()),
                    ),
                ] {
                    // Entree drapeau seul, cliquable ; repli texte (code) si la
                    // texture n'est pas chargee.
                    let clic = match tex {
                        Some(id) => {
                            let img = egui::load::SizedTexture::new(id, egui::vec2(24.0, 16.0));
                            ui.add(egui::ImageButton::new(img)).clicked()
                        }
                        None => ui.selectable_value(&mut self.lang, lang, code).clicked(),
                    };
                    if clic {
                        self.lang = lang;
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                }
            },
        );
        if self.lang != avant {
            self.config.language = Some(self.lang);
            self.persist();
        }
    }

    /// Actions mode compact : deux boutons neutres sombres cote a cote pleine
    /// largeur (Quitter / Reinitialiser le cycle). Le bouton Quitter remplace
    /// l'ancien "Tout retirer" (demande utilisateur) : action immediate, sans
    /// confirmation, meme logique que le menu tray (App::action_quitter).
    fn ui_actions_destructives_compact(&mut self, ui: &mut egui::Ui) {
        let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        // Icone bitmap de la maquette (fleches circulaires), avec repli sur le
        // glyphe Lucide si la texture n'est pas chargee.
        let tex_reset = self
            .stitch_tex
            .as_ref()
            .map(|t| egui::load::SizedTexture::new(t.reset.id(), egui::vec2(18.0, 18.0)));
        ui.horizontal(|ui| {
            // Bouton a contenu centre peint a la main (image_and_text d'egui
            // peint toujours a gauche, cf. button_icon_text_centered).
            let ctx = ui.ctx().clone();
            // Glyphe LogOut en rouge (COLOR_ERROR), texte dans la couleur du
            // theme : signale l'action de sortie sans en faire un bouton danger.
            if button_icon_text_centered(
                ui,
                w,
                BTN_H_MD,
                None,
                Some((char::from(Icon::LogOut), COLOR_ERROR)),
                tr(self.lang, TrKey::BtnQuitter),
                true,
            )
            .clicked()
            {
                self.action_quitter(&ctx, "quit-bouton");
            }
            if button_icon_text_centered(
                ui,
                w,
                BTN_H_MD,
                tex_reset,
                None,
                tr(self.lang, TrKey::BtnReinitialiserCycle),
                true,
            )
            .clicked()
            {
                self.action_reset_cycle();
            }
        });
    }

    /// Largeur du champ d'edition de l'intervalle, ajustee au nombre de
    /// chiffres saisis (mesure galley), avec un minimum pour rester cliquable
    /// a 1-2 chiffres. Partagee entre la carte de statut (vue etendue) et la
    /// ligne compacte Parametres / intervalle / demarrage.
    fn largeur_champ_intervalle(&self, ui: &egui::Ui) -> f32 {
        let g = ui.fonts(|f| {
            f.layout_no_wrap(
                self.interval_input.clone(),
                egui::FontId::proportional(STAT_TEXT_SIZE),
                egui::Color32::WHITE,
            )
        });
        (g.size().x + 10.0).max(28.0)
    }

    /// Champ d'edition de l'intervalle (largeur `field_w`), valide et persiste
    /// a la perte de focus. Marge verticale nulle : la boite colle au texte,
    /// donc le bas de l'ecriture s'aligne sur les textes voisins.
    fn ui_champ_intervalle(&mut self, ui: &mut egui::Ui, field_w: f32) {
        let resp = ui.add(
            egui::TextEdit::singleline(&mut self.interval_input)
                .desired_width(field_w)
                .font(egui::FontId::proportional(STAT_TEXT_SIZE))
                .margin(egui::Margin::symmetric(5.0, 0.0))
                .horizontal_align(egui::Align::Center),
        );
        if resp.lost_focus() {
            if let Ok(v) = self.interval_input.parse::<u64>() {
                self.config.interval_secs = v.max(MIN_INTERVAL_SECS);
            }
            // Resynchronise toujours le champ sur la valeur reelle.
            self.interval_input = self.config.interval_secs.to_string();
            self.persist();
        }
    }

    /// Affiche le panneau du bas (commandes, revue, prolonger, statut, raccourcis,
    /// bannissements, options, theme). Capture la hauteur dans `self.bottom_used_h`.
    pub(crate) fn ui_panneau_bas(&mut self, ctx: &egui::Context) {
        self.ensure_stitch_textures(ctx);
        // Ecrans reellement actifs (connectes) parmi les monitor_count comptes
        // par le shell : calcule UNE FOIS par frame, avant les sections qui en
        // dependent (revue, carte Prolonger, carte de statut), pour eviter un
        // appel COM par ligne et par frame.
        let ecrans_actifs: Vec<usize> =
            indices_ecrans_actifs(self.monitor_count as usize, |i| self.ecran_utilisable(i));
        // REGLE EGUI : TopBottomPanel doit etre declare AVANT le CentralPanel.
        egui::TopBottomPanel::bottom("panneau_bas").show(ctx, |ui| {
            section_separator(ui);

            // 3. Bouton Demarrer/Arreter : pleine largeur, orange, texte blanc centre.
            let (glyphe_toggle, texte_toggle) = if self.running {
                (Icon::Square, tr(self.lang, TrKey::BtnArreter))
            } else {
                (Icon::Play, tr(self.lang, TrKey::BtnDemarrer))
            };
            if button_primary_full(ui, char::from(glyphe_toggle), texte_toggle).clicked() {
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
                    // Arreter = ecrans au noir, images statiques comprises ;
                    // noircir AVANT de tuer les videos (meme ordre que Blackout).
                    self.blacken_all_screens();
                    self.kill_all_videos();
                }
            }

            // 4. Ligne Fond precedent / Fond suivant : deux boutons neutres demi-largeur.
            // Ordre humain : le precedent a gauche, le suivant a droite.
            ui.add_space(SPACING_XS);
            {
                let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                ui.horizontal(|ui| {
                    if button_neutral_sized(
                        ui,
                        egui::RichText::new(icon_label(
                            Icon::SkipBack,
                            tr(self.lang, TrKey::BtnFondPrecedent),
                        )),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.action_previous();
                    }
                    if button_neutral_sized(
                        ui,
                        egui::RichText::new(icon_label(
                            Icon::SkipForward,
                            tr(self.lang, TrKey::BtnFondSuivant),
                        )),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.action_next();
                    }
                });
            }

            // 5. Ligne Historique / Revoir en cours : deux boutons neutres
            // demi-largeur, meme ordre humain (passe a gauche, present a droite).
            // "Historique" plutot que "Revoir précédentes" : le libelle long
            // debordait de la demi-largeur et desalignait les 4 boutons.
            ui.add_space(SPACING_XS);
            {
                let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                ui.horizontal(|ui| {
                    if button_neutral_sized(
                        ui,
                        egui::RichText::new(icon_label(
                            Icon::History,
                            tr(self.lang, TrKey::BtnHistorique),
                        )),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.review_dims = self.compute_review_dims(self.previous_batch.len());
                        self.review = Some(ReviewKind::Previous);
                    }
                    if button_neutral_sized(
                        ui,
                        egui::RichText::new(icon_label(
                            Icon::Eye,
                            tr(self.lang, TrKey::BtnRevoirEnCours),
                        )),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.review_dims = self.compute_review_dims(self.current_batch.len());
                        self.review = Some(ReviewKind::Current);
                    }
                });
            }

            // Section de revue detaillee : inchangee.
            if let Some(kind) = self.review {
                let batch = match kind {
                    ReviewKind::Current => self.current_batch.clone(),
                    ReviewKind::Previous => self.previous_batch.clone(),
                };
                // Largeur necessaire recalculee a chaque frame (le lot peut
                // changer revue ouverte) : max-accumulee ligne par ligne
                // ci-dessous, lue par le dimensionnement dans App::update.
                self.review_needed_w = None;
                // Chemins video en cours de lecture -> (recul -1 m permis,
                // saut +1 min permis, saut +10 min permis), collecte avant la
                // boucle pour eviter un conflit d'emprunt avec &mut self dans
                // le closure egui. Le seek est applique apres la boucle. Un
                // saut qui depasserait la borne de fin (seek_target) grise le
                // bouton correspondant ; le recul se grise en debut de lecture
                // (recul_possible).
                let video_seek_ok: std::collections::HashMap<
                    std::path::PathBuf,
                    (bool, bool, bool),
                > = self
                    .videos
                    .iter()
                    .map(|v| {
                        let pos = v.position_secs();
                        let duree = v.duration_secs();
                        (
                            v.path.clone(),
                            (
                                crate::video::recul_possible(pos),
                                crate::video::seek_possible(pos, 60, duree),
                                crate::video::seek_possible(pos, 600, duree),
                            ),
                        )
                    })
                    .collect();
                section_separator(ui);
                ui.label(match kind {
                    ReviewKind::Current => tr(self.lang, TrKey::TitreImagesEnCours),
                    ReviewKind::Previous => tr(self.lang, TrKey::TitreImagesPrecedentes),
                });
                // Seek demande pendant la boucle : (chemin, secondes).
                let mut seek_pending: Option<(std::path::PathBuf, i64)> = None;
                bounded_scroll(ui, "revue_scroll", SCROLL_REVIEW_H, |ui| {
                    for (i, path) in batch.iter().enumerate() {
                        // Ecran debranche/eteint depuis l'ouverture de la revue :
                        // plus de ligne a afficher (le shell le compte encore mais
                        // n'a plus de rectangle valide).
                        if !ecrans_actifs.contains(&i) {
                            continue;
                        }
                        // Convention : un chemin vide marque un ecran au noir. Pas
                        // de media reel derriere -> aucune action ne fait sens
                        // (Ouvrir/Bannir/Corbeille sur un chemin vide serait un bug).
                        let is_black = path.as_os_str().is_empty();
                        // Dimensions calculees une seule fois a l'ouverture (review_dims) :
                        // pas d'appel COM a chaque frame.
                        let dims = self.review_dims.get(i).cloned().unwrap_or_default();
                        // Duree du media, servie par le cache par chemin.
                        let dur = self.review_duration(path);
                        // Ligne video en lecture : deux boutons de seek en plus.
                        let seek_ok = if kind == ReviewKind::Current && !is_black {
                            video_seek_ok.get(path).copied()
                        } else {
                            None
                        };
                        ui.horizontal(|ui| {
                            let line = review_label(i, path, &self.config.folders, self.lang);
                            // Layout droite-a-gauche : les boutons sont ajoutes en
                            // premier (de droite vers la gauche), le libelle prend
                            // la largeur restante et s'elide en pixels.
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if !is_black {
                                        // Boutons de seek relatif : uniquement pour les
                                        // videos du lot en cours effectivement en lecture,
                                        // grises si le saut depasserait la fin du fichier
                                        // (ou si le recul est au debut de la video).
                                        // Ordre RTL inverse l'ordre visuel voulu : les
                                        // boutons sont ajoutes dans l'ordre +10 m, +1 m,
                                        // -1 m pour obtenir visuellement -1 m, +1 m, +10 m.
                                        if let Some((okrecul, ok1, ok10)) = seek_ok {
                                            if ui
                                                .add_enabled(
                                                    ok10,
                                                    egui::Button::new(tr(
                                                        self.lang,
                                                        TrKey::LabelPlus10m,
                                                    ))
                                                    .small(),
                                                )
                                                .clicked()
                                            {
                                                seek_pending = Some((path.clone(), 600));
                                            }
                                            if ui
                                                .add_enabled(
                                                    ok1,
                                                    egui::Button::new(tr(
                                                        self.lang,
                                                        TrKey::LabelPlus1m,
                                                    ))
                                                    .small(),
                                                )
                                                .clicked()
                                            {
                                                seek_pending = Some((path.clone(), 60));
                                            }
                                            if ui
                                                .add_enabled(
                                                    okrecul,
                                                    egui::Button::new(tr(
                                                        self.lang,
                                                        TrKey::LabelMoins1m,
                                                    ))
                                                    .small(),
                                                )
                                                .clicked()
                                            {
                                                seek_pending = Some((path.clone(), -60));
                                            }
                                        }
                                        if small_button_danger(
                                            ui,
                                            &icon_label(
                                                Icon::Trash2,
                                                tr(self.lang, TrKey::BtnCorbeille),
                                            ),
                                        )
                                        .clicked()
                                        {
                                            self.recycle(path.clone(), i, kind);
                                        }
                                        if small_button_danger(
                                            ui,
                                            &icon_label(Icon::Ban, tr(self.lang, TrKey::BtnBannir)),
                                        )
                                        .clicked()
                                        {
                                            self.ban(path.clone(), i, kind);
                                        }
                                        if ui
                                            .small_button(icon_label(
                                                Icon::FolderOpen,
                                                tr(self.lang, TrKey::BtnOuvrir),
                                            ))
                                            .clicked()
                                        {
                                            shellops::open_in_viewer(path);
                                        }
                                        // Duree du media (videos uniquement, chaine vide
                                        // sinon), en couleur d'accent du theme pour la lisibilite.
                                        if !dur.is_empty() {
                                            ui.colored_label(ui.visuals().hyperlink_color, &dur);
                                        }
                                    }
                                    // Largeur interieure necessaire pour cette
                                    // ligne sans elision : la partie deja
                                    // consommee (inner - available : boutons,
                                    // duree, marges) ne depend PAS de la largeur
                                    // de la fenetre, la valeur est donc stable
                                    // d'une frame a l'autre (pas d'oscillation
                                    // d'autosize). Max-accumulee sur les lignes,
                                    // y compris les lignes d'ecran noir (sans boutons).
                                    let full_w = ui.fonts(|f| {
                                        f.layout_no_wrap(
                                            line.clone(),
                                            egui::TextStyle::Body.resolve(ui.style()),
                                            egui::Color32::PLACEHOLDER,
                                        )
                                        .size()
                                        .x
                                    });
                                    if let Some(inner) = ui.ctx().input(|i| i.viewport().inner_rect)
                                    {
                                        let needed = (inner.width() - ui.available_width()
                                            + full_w
                                            + REVIEW_SLACK_W)
                                            .ceil();
                                        self.review_needed_w =
                                            Some(self.review_needed_w.unwrap_or(0.0).max(needed));
                                    }
                                    if is_black {
                                        // Pas de chemin reel : libelle seul, pas de survol.
                                        ui.label(&line);
                                    } else {
                                        // Libelle elide en pixels, chemin complet et dims au survol.
                                        let hover = if dims.is_empty() {
                                            path.display().to_string()
                                        } else {
                                            format!("{}\n{}", path.display(), dims)
                                        };
                                        label_elide_px(ui, &line, &hover);
                                    }
                                },
                            );
                        });
                    }
                });
                // Appliquer le seek en dehors de la boucle et du closure egui.
                if let Some((seek_path, secs)) = seek_pending {
                    if let Some(session) = self.videos.iter().find(|v| v.path == seek_path) {
                        session.seek(secs);
                    }
                }
                if ui
                    .button(icon_label(Icon::X, tr(self.lang, TrKey::BtnFermerRevue)))
                    .clicked()
                {
                    self.review = None;
                    self.review_dims.clear();
                    self.review_durations.clear();
                }
            }

            // 6. Carte "Prolonger" : une ligne par ecran ACTIF avec boutons violets
            // +1/+10 min. Un ecran debranche/eteint n'a plus de ligne (indices
            // filtres via ecrans_actifs, calcule en tete de fonction).
            if !ecrans_actifs.is_empty() {
                section_separator(ui);
                // Duree de la video en cours par ecran (cache review_durations),
                // calculee AVANT le closure card pour eviter un double emprunt de self.
                // Indexe par la MEME liste que ecrans_actifs (j-ieme entree <->
                // ecrans_actifs[j]), pas par l'indice reel de l'ecran.
                let chemins: Vec<Option<std::path::PathBuf>> = ecrans_actifs
                    .iter()
                    .map(|&i| {
                        self.videos
                            .iter()
                            .find(|v| v.screen == i)
                            .map(|v| v.path.clone())
                    })
                    .collect();
                let durees: Vec<String> = chemins
                    .into_iter()
                    .map(|p| p.map(|p| self.review_duration(&p)).unwrap_or_default())
                    .collect();
                // Par ecran actif : (recul -1 m permis, saut +1 min permis, saut
                // +10 min permis). Un saut qui depasserait la borne de fin
                // (seek_target) grise le bouton ; le recul se grise en debut
                // de lecture (recul_possible) ; pas de video sur l'ecran =
                // les trois grises.
                let seek_ok: Vec<(bool, bool, bool)> = ecrans_actifs
                    .iter()
                    .map(|&i| {
                        self.videos
                            .iter()
                            .find(|v| v.screen == i)
                            .map(|v| {
                                let pos = v.position_secs();
                                let duree = v.duration_secs();
                                (
                                    crate::video::recul_possible(pos),
                                    crate::video::seek_possible(pos, 60, duree),
                                    crate::video::seek_possible(pos, 600, duree),
                                )
                            })
                            .unwrap_or((false, false, false))
                    })
                    .collect();
                // Capture les ids de texture avant le borrow mutable du closure card.
                let tex_ids = self.stitch_tex.as_ref().map(|t| {
                    (
                        egui::load::SizedTexture::new(t.plus1.id(), egui::vec2(18.0, 18.0)),
                        egui::load::SizedTexture::new(t.plus10.id(), egui::vec2(18.0, 18.0)),
                    )
                });
                card(ui, |ui| {
                    // Pas de titre : les lignes "Ecran N" se suffisent (choix utilisateur).
                    // i = indice reel de l'ecran (numero affiche = i + 1) ; j = position
                    // dans les vecteurs chemins/durees/seek_ok, alignes sur ecrans_actifs.
                    for (j, &i) in ecrans_actifs.iter().enumerate() {
                        let (okrecul, ok1, ok10) =
                            seek_ok.get(j).copied().unwrap_or((false, false, false));
                        ui.horizontal(|ui| {
                            // Hauteur REELLE des boutons +1/+10 (texte Button +
                            // padding vertical) : les slots libelle et duree se
                            // centrent dessus, sinon ils s'alignent trop haut
                            // (egui ne re-centre pas les items poses avant un
                            // item plus haut).
                            let row_h = ui.text_style_height(&egui::TextStyle::Button)
                                + 2.0 * ui.spacing().button_padding.y;
                            // Libelle dans une colonne de largeur FIXE alignee a
                            // gauche : "Ecran 1", "Ecran 2" et "Theme" partagent le
                            // meme bord gauche (demande utilisateur).
                            // Icone Monitor Lucide + numero au lieu de "Ecran N"
                            // (meme icone que la colonne "N ecrans" de la carte de
                            // statut) : libelle plus court (la duree ne chevauche
                            // plus) et neutre pour la future version anglaise. Le
                            // ":" est inline : a 70 px fixes il flotterait loin du
                            // numero. Tweak 0.15 calibre visuellement avec
                            // l'utilisateur : 0.2 (Bahnschrift sans jambages)
                            // descendait trop le glyphe Lucide, 0.0 et 0.1 le
                            // remontaient trop ; cible = les ":" encadrent le rond
                            // du "d" de "duree".
                            label_slot_accent(
                                ui,
                                &format!("{} {} :", char::from(Icon::Monitor), i + 1),
                                TEXT_LABEL_LG,
                                row_h,
                                0.15,
                                false,
                            );
                            // Duree : placee DANS le layout RTL, apres les boutons
                            // (donc a leur gauche), avec un espace fixe. Impossible
                            // de chevaucher les boutons, et comme les boutons sont
                            // identiques sur toutes les lignes, les durees restent
                            // alignees entre elles. Placeholder "durée" grise sans
                            // video, vraie duree en violet sinon.
                            let dur = durees.get(j).map(String::as_str).unwrap_or("");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // Couleurs ACCENT constantes : un widget
                                    // desactive est estompe par egui vers le fond
                                    // (rendu violet grise, prefere par
                                    // l'utilisateur a un gris explicite).
                                    // Ordre d'ajout +10 m, +1 m, -1 m : le layout
                                    // RTL inverse l'ordre visuel voulu (-1 m, +1 m,
                                    // +10 m de gauche a droite).
                                    if let Some((tex_plus1, tex_plus10)) = tex_ids {
                                        // Boutons image+texte avec icones bitmap.
                                        if ui
                                            .add_enabled(
                                                ok10,
                                                egui::Button::image_and_text(
                                                    tex_plus10,
                                                    egui::RichText::new(tr(
                                                        self.lang,
                                                        TrKey::LabelPlus10m,
                                                    ))
                                                    .color(egui::Color32::WHITE),
                                                )
                                                .fill(ACCENT),
                                            )
                                            .clicked()
                                        {
                                            self.seek_video_on(i, 600);
                                        }
                                        if ui
                                            .add_enabled(
                                                ok1,
                                                egui::Button::image_and_text(
                                                    tex_plus1,
                                                    egui::RichText::new(tr(
                                                        self.lang,
                                                        TrKey::LabelPlus1m,
                                                    ))
                                                    .color(egui::Color32::WHITE),
                                                )
                                                .fill(ACCENT),
                                            )
                                            .clicked()
                                        {
                                            self.seek_video_on(i, 60);
                                        }
                                        // Pas d'icone bitmap dediee au recul : bouton
                                        // texte seul, meme remplissage ACCENT que les
                                        // deux autres pour rester coherent visuellement.
                                        if ui
                                            .add_enabled(
                                                okrecul,
                                                egui::Button::new(
                                                    egui::RichText::new(tr(
                                                        self.lang,
                                                        TrKey::LabelMoins1m,
                                                    ))
                                                    .color(egui::Color32::WHITE),
                                                )
                                                .fill(ACCENT),
                                            )
                                            .clicked()
                                        {
                                            self.seek_video_on(i, -60);
                                        }
                                    } else {
                                        // Repli texte si textures non encore chargees.
                                        ui.add_enabled_ui(ok10, |ui| {
                                            if small_button_utility(
                                                ui,
                                                tr(self.lang, TrKey::LabelPlus10m),
                                            )
                                            .clicked()
                                            {
                                                self.seek_video_on(i, 600);
                                            }
                                        });
                                        ui.add_enabled_ui(ok1, |ui| {
                                            if small_button_utility(
                                                ui,
                                                tr(self.lang, TrKey::LabelPlus1m),
                                            )
                                            .clicked()
                                            {
                                                self.seek_video_on(i, 60);
                                            }
                                        });
                                        ui.add_enabled_ui(okrecul, |ui| {
                                            if small_button_utility(
                                                ui,
                                                tr(self.lang, TrKey::LabelMoins1m),
                                            )
                                            .clicked()
                                            {
                                                self.seek_video_on(i, -60);
                                            }
                                        });
                                    }
                                    // Duree collee aux boutons (seul l'espacement
                                    // standard les separe) : en layout RTL, tout
                                    // espace ajoute ici pousserait la duree vers la
                                    // GAUCHE, contre le ":" du libelle. Espace nul
                                    // = duree decalee au maximum vers la droite,
                                    // ce qui degage le ":" (demande utilisateur,
                                    // le placeholder anglais "duration" etant plus
                                    // long que le francais "duree").
                                    let texte = if dur.is_empty() {
                                        egui::RichText::new(tr(
                                            self.lang,
                                            TrKey::LabelDureePlaceholder,
                                        ))
                                        .size(16.0)
                                        .color(ui.visuals().weak_text_color())
                                    } else {
                                        egui::RichText::new(dur)
                                            .size(16.0)
                                            .color(ui.visuals().hyperlink_color)
                                    };
                                    ui.add(egui::Label::new(texte).extend());
                                },
                            );
                        });
                    }
                });
            }

            // 7. (supprime, point 14b) L'ancienne carte de statut quatre
            // colonnes (intervalle, ecrans, dossiers, demarrage) de la vue
            // etendue est remplacee par la meme ligne Demarrage | Parametres
            // | Intervalle que le mode compact (ci-dessous) : la place
            // liberee revient a la liste des dossiers.
            let mut toggle_startup = false;

            // 8. Ligne Demarrage | Parametres | Intervalle : COMMUNE aux deux
            // modes (point 14b ; nee en compact au point 12). Le bouton
            // Parametres ouvre la page dediee (accordeons Raccourcis/
            // Bannissements, cases a cocher, carte Theme, voir
            // ui_page_parametres).
            section_separator(ui);
            {
                // Trois blocs separes, ordre visuel Demarrage | Parametres |
                // Intervalle : chaque titre vit dans SA pilule grise (meme fond
                // que les boutons neutres), l'oeil ne compare plus deux mots
                // cote a cote (ascendantes/descendantes differentes donnaient
                // une impression de decalage). Construit de DROITE a GAUCHE,
                // ancre au bord HAUT (Align::Min) pour des tops identiques ;
                // Parametres absorbe la largeur restante au centre.
                let field_w = self.largeur_champ_intervalle(ui);
                let mesure = |ui: &egui::Ui, t: &str, taille: f32| {
                    ui.fonts(|f| {
                        f.layout_no_wrap(
                            t.to_owned(),
                            egui::FontId::proportional(taille),
                            egui::Color32::WHITE,
                        )
                        .size()
                        .x
                    })
                };
                let lbl_secondes = tr(self.lang, TrKey::LabelSecondes);
                let lbl_demarrage = tr(self.lang, TrKey::TitreDemarrage);
                let lbl_intervalle = tr(self.lang, TrKey::TitreIntervalle);
                let s_w = mesure(ui, lbl_secondes, STAT_TEXT_SIZE);
                // Largeur de chaque colonne = max(titre, controle), plus une
                // marge de securite (l'arrondi de peinture des glyphes peut
                // depasser la mesure galley d'un pixel et tronquer le titre).
                let w_demarrage =
                    mesure(ui, lbl_demarrage, TEXT_SMALL).max(STAT_POWER_COMPACT_SIZE) + 6.0;
                let w_intervalle = mesure(ui, lbl_intervalle, TEXT_SMALL)
                    .max(field_w + ui.spacing().item_spacing.x + s_w)
                    + 6.0;
                // Marge horizontale interne des pilules (largeur totale d'une
                // pilule = colonne + 2 * marge).
                let marge_pilule = 8.0;
                // Hauteur de la rangee de titre ; le controle occupe le reste
                // de BTN_H_MD pour que les pilules s'alignent sur Parametres.
                let titre_h = TEXT_SMALL + 5.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), BTN_H_MD),
                    egui::Layout::right_to_left(egui::Align::Min),
                    |ui| {
                        // Titres a l'intensite des libelles de boutons (couleur
                        // de texte normale), taille reduite.
                        let titre = |t: &str| egui::RichText::new(t).size(TEXT_SMALL);
                        // Rangee de titre de hauteur FIXE (meme principe que la
                        // carte de statut) : titres alignes entre pilules.
                        let zone_titre = |ui: &mut egui::Ui, w: f32, t: egui::RichText| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(w, titre_h),
                                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                                |ui| {
                                    ui.add(egui::Label::new(t).extend());
                                },
                            );
                        };
                        let pilule = |ui: &mut egui::Ui, contenu: &mut dyn FnMut(&mut egui::Ui)| {
                            egui::Frame::none()
                                .fill(ui.visuals().widgets.inactive.weak_bg_fill)
                                .rounding(egui::Rounding::same(RADIUS_LG))
                                .inner_margin(egui::Margin::symmetric(marge_pilule, 0.0))
                                .show(ui, contenu);
                        };
                        // Pilule intervalle (bord droit) : titre + champ + "s".
                        pilule(ui, &mut |ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(w_intervalle, BTN_H_MD),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    zone_titre(ui, w_intervalle, titre(lbl_intervalle));
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(w_intervalle, BTN_H_MD - titre_h),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            let contenu_w =
                                                field_w + ui.spacing().item_spacing.x + s_w;
                                            ui.add_space(
                                                ((w_intervalle - contenu_w) / 2.0).max(0.0),
                                            );
                                            self.ui_champ_intervalle(ui, field_w);
                                            ui.label(
                                                egui::RichText::new(lbl_secondes)
                                                    .size(STAT_TEXT_SIZE),
                                            );
                                        },
                                    );
                                },
                            );
                        });
                        // Parametres au centre : largeur restante moins la
                        // pilule demarrage encore a poser a sa gauche.
                        let w_params = (ui.available_width()
                            - (w_demarrage + 2.0 * marge_pilule)
                            - ui.spacing().item_spacing.x)
                            .max(0.0);
                        if button_neutral_sized(
                            ui,
                            egui::RichText::new(icon_label(
                                Icon::Settings,
                                tr(self.lang, TrKey::BtnParametres),
                            ))
                            .size(TEXT_BTN_FULL),
                            w_params,
                            BTN_H_MD,
                        )
                        .clicked()
                        {
                            self.show_settings = true;
                        }
                        // Pilule demarrage (bord gauche) : titre + glyphe Power
                        // cliquable (bouton transparent, comme dans la carte de
                        // statut).
                        pilule(ui, &mut |ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(w_demarrage, BTN_H_MD),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    zone_titre(ui, w_demarrage, titre(lbl_demarrage));
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(w_demarrage, BTN_H_MD - titre_h),
                                        egui::Layout::centered_and_justified(
                                            egui::Direction::TopDown,
                                        ),
                                        |ui| {
                                            let couleur = if self.launch_at_startup {
                                                ACCENT
                                            } else {
                                                ui.visuals().weak_text_color()
                                            };
                                            ui.spacing_mut().button_padding = egui::vec2(0.0, 0.0);
                                            let bouton_power = egui::Button::new(
                                                egui::RichText::new(
                                                    char::from(Icon::Power).to_string(),
                                                )
                                                .size(STAT_POWER_COMPACT_SIZE)
                                                .color(couleur),
                                            )
                                            .fill(egui::Color32::TRANSPARENT)
                                            .stroke(egui::Stroke::NONE);
                                            if ui
                                                .add(bouton_power)
                                                .on_hover_text(tr(
                                                    self.lang,
                                                    TrKey::TooltipLancerDemarrage,
                                                ))
                                                .clicked()
                                            {
                                                toggle_startup = true;
                                            }
                                        },
                                    );
                                },
                            );
                        });
                    },
                );
            }
            if toggle_startup {
                self.launch_at_startup = !self.launch_at_startup;
                self.apply_startup_setting();
            }

            // 8bis. Vue etendue uniquement : bouton Quitter pleine largeur rouge
            // sous Parametres (meme gabarit), echo visuel du bouton plein
            // Demarrer/Arreter en couleur d'erreur. Meme logique que le tray
            // (App::action_quitter). Le mode compact garde son propre Quitter
            // (voir ui_actions_destructives_compact).
            if !self.config.compact {
                // Meme respiration qu'entre Demarrer/Arreter et la ligne
                // Fond precedent/suivant (harmonisation demandee).
                ui.add_space(SPACING_XS);
                let ctx_quit = ui.ctx().clone();
                if button_danger_sized(
                    ui,
                    &icon_label(Icon::LogOut, tr(self.lang, TrKey::BtnQuitter)),
                    ui.available_width(),
                )
                .clicked()
                {
                    self.action_quitter(&ctx_quit, "quit-bouton-etendu");
                }
            }

            // 11. Mode compact uniquement : Quitter / Reinitialiser le cycle.
            if self.config.compact {
                section_separator(ui);
                self.ui_actions_destructives_compact(ui);
            }

            // 12. Label de statut : vue etendue uniquement (le mode compact reste
            // sobre, demande utilisateur).
            if !self.config.compact {
                section_separator(ui);
                ui.label(&self.status);
            }
            // Capture apres le dernier widget : min_rect.height() = hauteur du
            // contenu du panneau, independante de la taille de la fenetre.
            self.bottom_used_h = ui.min_rect().height();
        });
    }

    /// Affiche la page Parametres, en remplacement des panneaux habituels
    /// (panneau du bas + panneau central) quand `self.show_settings` est vrai.
    /// Un unique CentralPanel avec ScrollArea verticale, de haut en bas :
    /// bouton Retour, carte Theme, quatre cases a cocher, liste Raccourcis,
    /// liste Bannissements. Logique interne inchangee (deplacee depuis
    /// ui_panneau_bas, pas dupliquee).
    pub(crate) fn ui_page_parametres(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Bouton Retour : meme gabarit que Parametres, texte agrandi
                    // comme les autres boutons pleine largeur. En mode COMPACT il
                    // partage la ligne avec un bouton "Vue étendue" (point 14c) :
                    // raccourci direct vers la vue etendue sans repasser par le
                    // compact (meme bascule que "Afficher les dossiers").
                    if self.config.compact {
                        let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                        ui.horizontal(|ui| {
                            if button_neutral_sized(
                                ui,
                                egui::RichText::new(icon_label(
                                    Icon::ArrowLeft,
                                    tr(self.lang, TrKey::BtnRetour),
                                ))
                                .size(TEXT_BTN_FULL),
                                w,
                                BTN_H_MD,
                            )
                            .clicked()
                            {
                                self.show_settings = false;
                            }
                            // Reste sur la page Parametres (retour utilisateur) :
                            // seule la fenetre bascule en gabarit etendu, Retour
                            // ramenera ensuite a la vue etendue.
                            if button_neutral_sized(
                                ui,
                                egui::RichText::new(icon_label(
                                    Icon::Maximize2,
                                    tr(self.lang, TrKey::BtnVueEtendue),
                                ))
                                .size(TEXT_BTN_FULL),
                                w,
                                BTN_H_MD,
                            )
                            .clicked()
                            {
                                self.config.compact = false;
                                self.persist();
                                self.last_auto_size = None;
                                self.wants_tray_anchor = true;
                            }
                        });
                    } else if button_neutral_sized(
                        ui,
                        egui::RichText::new(icon_label(
                            Icon::ArrowLeft,
                            tr(self.lang, TrKey::BtnRetour),
                        ))
                        .size(TEXT_BTN_FULL),
                        ui.available_width(),
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.show_settings = false;
                    }

                    // Carte theme : "Theme :" + segmente pilule Clair/Sombre/Auto.
                    section_separator(ui);
                    card(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut changed = false;
                            let cur = self.config.theme;
                            // Libelle dans la meme colonne fixe que les lignes "Ecran N"
                            // (meme bord gauche, demande utilisateur), piste segmentee a droite.
                            // Hauteur REELLE de la piste segmentee : pilule (texte Button +
                            // padding) plus la marge interne de la piste (4 px x 2), pour
                            // centrer le libelle sur les pilules.
                            let row_h = ui.text_style_height(&egui::TextStyle::Button)
                                + 2.0 * ui.spacing().button_padding.y
                                + 8.0;
                            // Indente le libelle pour l'aligner sur le bord gauche de la
                            // case d'intervalle de la carte de statut (demande utilisateur).
                            ui.add_space(18.0);
                            label_slot_accent(
                                ui,
                                tr(self.lang, TrKey::LabelTheme),
                                TEXT_LABEL_XL,
                                row_h,
                                0.55,
                                false,
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    segmented_track(ui, |ui| {
                                        if pill_selected(
                                            ui,
                                            cur == ThemeMode::Light,
                                            tr(self.lang, TrKey::PilleClair),
                                        )
                                        .clicked()
                                        {
                                            self.config.theme = ThemeMode::Light;
                                            changed = true;
                                        }
                                        if pill_selected(
                                            ui,
                                            cur == ThemeMode::Dark,
                                            tr(self.lang, TrKey::PilleSombre),
                                        )
                                        .clicked()
                                        {
                                            self.config.theme = ThemeMode::Dark;
                                            changed = true;
                                        }
                                        if pill_selected(
                                            ui,
                                            cur == ThemeMode::Auto,
                                            tr(self.lang, TrKey::PilleAuto),
                                        )
                                        .clicked()
                                        {
                                            self.config.theme = ThemeMode::Auto;
                                            changed = true;
                                        }
                                    });
                                },
                            );
                            if changed {
                                self.persist();
                            }
                        });
                    });

                    // Cinq cases a cocher, en carte pour delimiter la zone
                    // (meme fond SURFACE que les cartes des deux autres vues).
                    section_separator(ui);
                    card(ui, |ui| {
                        {
                            let mut recursive = self.config.recursive;
                            if setting_checkbox(
                                ui,
                                &mut recursive,
                                tr(self.lang, TrKey::ChkInclureSousDossiers),
                            ) {
                                self.config.recursive = recursive;
                                self.persist();
                                self.refresh();
                            }
                        }
                        {
                            let mut multi_videos = self.config.multi_videos;
                            if setting_checkbox(
                                ui,
                                &mut multi_videos,
                                tr(self.lang, TrKey::ChkPlusieursVideos),
                            ) {
                                // Pas de refresh : le quota s'applique au prochain apply_next ;
                                // les videos deja en cours finissent normalement.
                                self.config.multi_videos = multi_videos;
                                self.persist();
                            }
                        }
                        if setting_checkbox(
                            ui,
                            &mut self.launch_at_startup,
                            tr(self.lang, TrKey::TooltipLancerDemarrage),
                        ) {
                            self.apply_startup_setting();
                        }
                        {
                            let mut autoplay = self.config.autoplay;
                            if setting_checkbox(
                                ui,
                                &mut autoplay,
                                tr(self.lang, TrKey::ChkLancerRotationDemarrage),
                            ) {
                                self.config.autoplay = autoplay;
                                self.persist();
                            }
                        }
                        {
                            // N'affecte que le prochain lancement (App::new) :
                            // pas de bascule de vue en cours de session.
                            let mut start_expanded = self.config.start_expanded;
                            if setting_checkbox(
                                ui,
                                &mut start_expanded,
                                tr(self.lang, TrKey::ChkDemarrerVueEtendue),
                            ) {
                                self.config.start_expanded = start_expanded;
                                self.persist();
                            }
                        }
                    });

                    // Ecrans : une case a cocher par ecran compte par le shell,
                    // pour exclure manuellement un ecran allume mais eteint
                    // physiquement (non detectable par les API Windows).
                    section_separator(ui);
                    card(ui, |ui| {
                        ui.label(egui::RichText::new(tr(self.lang, TrKey::TitreEcrans)).strong());
                        ui.add_space(SPACING_XS);
                        let n = self.monitor_count as usize;
                        let mut a_persister = false;
                        let mut ecran_desactive: Option<usize> = None;
                        for i in 0..n {
                            let actuellement_utilise = !self.config.disabled_screens.contains(&i);
                            // Nombre d'ecrans actuellement actifs : recalcule a chaque
                            // ligne (une case peut avoir ete decochee juste avant, dans
                            // la meme frame, si on itere apres un changement).
                            let nb_actifs = (0..n)
                                .filter(|j| !self.config.disabled_screens.contains(j))
                                .count();
                            let derniere_case = actuellement_utilise && nb_actifs <= 1;
                            let mut utilise = actuellement_utilise;
                            ui.add_enabled_ui(!derniere_case, |ui| {
                                if setting_checkbox(
                                    ui,
                                    &mut utilise,
                                    &format!(
                                        "{} {}",
                                        tr(self.lang, TrKey::ChkUtiliserEcranPrefixe),
                                        i + 1
                                    ),
                                ) {
                                    if utilise {
                                        self.config.disabled_screens.retain(|&x| x != i);
                                    } else {
                                        self.config.disabled_screens.push(i);
                                        ecran_desactive = Some(i);
                                    }
                                    a_persister = true;
                                }
                            });
                        }
                        if a_persister {
                            self.persist();
                        }
                        if let Some(i) = ecran_desactive {
                            // Coupe immediatement la video en cours sur l'ecran
                            // exclu, sans attendre le prochain lot de rotation.
                            self.kill_video_on_screen(i);
                        }
                    });

                    // Raccourcis : contenu de l'ancien accordeon, en carte pour
                    // delimiter la zone.
                    section_separator(ui);
                    card(ui, |ui| {
                        ui.label(
                            egui::RichText::new(tr(self.lang, TrKey::TitreRaccourcis)).strong(),
                        );
                        ui.add_space(SPACING_XS);
                        // Modificateurs communs aux cases de la capture.
                        ui.horizontal(|ui| {
                            ui.label(tr(self.lang, TrKey::LabelModificateurs));
                            ui.checkbox(&mut self.capture_ctrl, tr(self.lang, TrKey::ModCtrl));
                            ui.checkbox(&mut self.capture_alt, tr(self.lang, TrKey::ModAlt));
                            ui.checkbox(&mut self.capture_shift, tr(self.lang, TrKey::ModMaj));
                            ui.checkbox(&mut self.capture_win, tr(self.lang, TrKey::ModWin));
                        });
                        ui.add_space(SPACING_XS);

                        let action_defs: [(hotkeys::HotkeyAction, &str); 6] = [
                            (
                                hotkeys::HotkeyAction::ReviewCurrent,
                                tr(self.lang, TrKey::BtnRevoirEnCours),
                            ),
                            (
                                hotkeys::HotkeyAction::ReviewPrevious,
                                tr(self.lang, TrKey::ActionRevoirPrecedentes),
                            ),
                            (
                                hotkeys::HotkeyAction::Next,
                                tr(self.lang, TrKey::BtnFondSuivant),
                            ),
                            (
                                hotkeys::HotkeyAction::Previous,
                                tr(self.lang, TrKey::BtnFondPrecedent),
                            ),
                            (
                                hotkeys::HotkeyAction::Pause,
                                tr(self.lang, TrKey::ActionPauseReprise),
                            ),
                            (
                                hotkeys::HotkeyAction::ToggleWindow,
                                tr(self.lang, TrKey::ActionAfficherMasquerFenetre),
                            ),
                        ];
                        let combos = [
                            self.config.hotkeys.review_current.clone(),
                            self.config.hotkeys.review_previous.clone(),
                            self.config.hotkeys.next.clone(),
                            self.config.hotkeys.previous.clone(),
                            self.config.hotkeys.pause.clone(),
                            self.config.hotkeys.window.clone(),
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
                                        &format!(
                                            "{}{}",
                                            hotkeys::display_combo(combo),
                                            tr(self.lang, TrKey::SuffixeDejaUtilise)
                                        ),
                                        StatusKind::Error,
                                    );
                                } else {
                                    ui.label(hotkeys::display_combo(combo));
                                }
                                if self.capturing == Some(*action) {
                                    ui.label(tr(self.lang, TrKey::StatutAppuieTouche));
                                } else if ui
                                    .small_button(icon_label(
                                        Icon::Keyboard,
                                        tr(self.lang, TrKey::BtnDefinirTouche),
                                    ))
                                    .clicked()
                                {
                                    set_action = Some(*action);
                                }
                            });
                        }

                        ui.add_space(SPACING_XS);
                        if ui
                            .button(icon_label(
                                Icon::RotateCcw,
                                tr(self.lang, TrKey::BtnReinitialiserRaccourcis),
                            ))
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

                    // Bannissements : contenu de l'ancien accordeon, en carte
                    // pour delimiter la zone.
                    section_separator(ui);
                    let n_ban = self.config.banned.len();
                    let titre_ban = tr(self.lang, TrKey::TitreBannissements);
                    let ban_header = if n_ban == 0 {
                        titre_ban.to_string()
                    } else {
                        format!("{titre_ban} ({n_ban})")
                    };
                    let mut to_unban: Option<usize> = None;
                    let mut to_recycle: Option<usize> = None;
                    card(ui, |ui| {
                        ui.label(egui::RichText::new(ban_header).strong());
                        ui.add_space(SPACING_XS);
                        if self.config.banned.is_empty() {
                            ui.label(tr(self.lang, TrKey::LabelAucuneImageBannie));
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
                                                    &icon_label(
                                                        Icon::Trash2,
                                                        tr(self.lang, TrKey::BtnSupprimer),
                                                    ),
                                                )
                                                .clicked()
                                                {
                                                    to_recycle = Some(idx_reel);
                                                }
                                                if ui
                                                    .small_button(icon_label(
                                                        Icon::Undo2,
                                                        tr(self.lang, TrKey::BtnDebannir),
                                                    ))
                                                    .clicked()
                                                {
                                                    to_unban = Some(idx_reel);
                                                }
                                                if ui
                                                    .small_button(icon_label(
                                                        Icon::FolderOpen,
                                                        tr(self.lang, TrKey::BtnOuvrir),
                                                    ))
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
                            Err(e) => {
                                self.status =
                                    format!("{}{e}", tr(self.lang, TrKey::PrefixeErreurCorbeille))
                            }
                        }
                    }
                });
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
        self.ensure_stitch_textures(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.config.compact {
                // Pas de titre en compact : la barre de titre de la fenetre
                // porte deja "Wallpaper Rotator" (seule la vue etendue garde
                // son en-tete decoratif).

                // Vignette icone applicative + bouton "Vue étendue" (ex
                // "Afficher les dossiers (N)", renomme sur retour utilisateur :
                // meme vocabulaire que le bouton de la page Parametres). La
                // vignette (carree violette ~56 px) est placee a gauche ; le
                // bouton violet prend la largeur restante moins la place du
                // selecteur de langues (drapeau seul), qui se pose a sa droite
                // sur toute la hauteur h_btn de la rangee (point 4, i18n).
                let h_btn: f32 = 56.0_f32.max(BTN_H_LG);
                let mut clicked = false;
                ui.horizontal(|ui| {
                    // Vignette : icone applicative nue (sans cadre, choix utilisateur).
                    if let Some(tex) = self.stitch_tex.as_ref() {
                        let icon_tex = egui::load::SizedTexture::new(
                            tex.app_icon.id(),
                            egui::vec2(h_btn, h_btn),
                        );
                        ui.add(egui::Image::new(icon_tex));
                    }
                    // Bouton violet occupant la largeur restante, moins la
                    // place reservee au selecteur de langues (LARGEUR_SELECTEUR,
                    // definie dans ui_selecteur_langue).
                    let w_selecteur = 40.0_f32 + ui.spacing().item_spacing.x;
                    let w = (ui.available_width() - w_selecteur).max(0.0);
                    let libelle_dossiers =
                        icon_label(Icon::Maximize2, tr(self.lang, TrKey::BtnVueEtendue));
                    let bouton = egui::Button::new(
                        egui::RichText::new(&libelle_dossiers)
                            .size(TEXT_BTN_FULL)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(ACCENT)
                    .min_size(egui::vec2(w, h_btn))
                    .rounding(egui::Rounding::same(RADIUS_LG));
                    if add_button_centered(ui, w, h_btn, bouton).clicked() {
                        clicked = true;
                    }
                    // Selecteur de langues : meme hauteur que le bouton "Vue
                    // etendue" (h_btn), drapeau seul, pas de centrage bricole.
                    self.ui_selecteur_langue(ui, 40.0, h_btn, egui::vec2(24.0, 16.0));
                });
                if clicked {
                    self.config.compact = false;
                    self.persist();
                    self.last_auto_size = None;
                    self.wants_tray_anchor = true;
                }
            } else {
                // Mode etendu : en-tete centre, icone applicative en grand devant
                // le titre ("Masquer les dossiers" est descendu dans la toolbar).
                // Centrage manuel : largeur du groupe icone + titre mesuree via la
                // galley du heading, rangee a hauteur FIXE (icone) pour un centrage
                // vertical stable (meme piege que les chips, cf. plus bas).
                {
                    let icon_s = 48.0;
                    // Rangee droite -> gauche : le selecteur de langue (drapeau
                    // seul) est pose EN PREMIER, colle au coin droit, puis le
                    // groupe icone + titre se centre dans la largeur restante.
                    // Mise en page sequentielle : le titre ne peut pas passer
                    // sous le selecteur, quelle que soit la largeur de fenetre.
                    // Bouton carre icon_s x icon_s, drapeau 36x24 : meme
                    // encombrement visuel que l'icone applicative, centre sur la
                    // meme ligne que l'icone et le titre.
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), icon_s),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            self.ui_selecteur_langue(ui, icon_s, icon_s, egui::vec2(36.0, 24.0));
                            let zone_titre = ui.available_width();
                            ui.allocate_ui_with_layout(
                                egui::vec2(zone_titre, icon_s),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    // Titre a la hauteur de l'icone : famille
                                    // "accent" (Bahnschrift, comme les libelles
                                    // Ecran/Theme). Fonte reduite si la place
                                    // manque pour ne jamais tronquer le titre.
                                    let mut title_font = accent_font(44.0);
                                    let mut galley = ui.painter().layout_no_wrap(
                                        "Wallpaper Rotator".to_owned(),
                                        title_font.clone(),
                                        ui.visuals().text_color(),
                                    );
                                    let espace_texte =
                                        (zone_titre - icon_s - ui.spacing().item_spacing.x)
                                            .max(1.0);
                                    if galley.size().x > espace_texte {
                                        let taille =
                                            (44.0 * espace_texte / galley.size().x).max(20.0);
                                        title_font = accent_font(taille);
                                        galley = ui.painter().layout_no_wrap(
                                            "Wallpaper Rotator".to_owned(),
                                            title_font.clone(),
                                            ui.visuals().text_color(),
                                        );
                                    }
                                    let total_w =
                                        icon_s + ui.spacing().item_spacing.x + galley.size().x;
                                    ui.add_space(((zone_titre - total_w) / 2.0).max(0.0));
                                    if let Some(tex) = self.stitch_tex.as_ref() {
                                        let icon_tex = egui::load::SizedTexture::new(
                                            tex.app_icon.id(),
                                            egui::vec2(icon_s, icon_s),
                                        );
                                        ui.add(egui::Image::new(icon_tex));
                                    }
                                    ui.label(
                                        egui::RichText::new("Wallpaper Rotator").font(title_font),
                                    );
                                },
                            );
                        },
                    );
                }

                section_separator(ui);

                // Synthese et tri : utilise le cache folder_infos.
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

                // Chips de synthese : 3 chips (+ 1 si filtre actif) qui se
                // partagent TOUTE la largeur disponible, au prorata de la
                // longueur de leur texte ("vues" peut porter beaucoup de
                // chiffres et recoit donc plus de place). PIEGE : avec
                // Align::Center la hauteur de rangee grandit a chaque Frame et
                // le centrage decale chaque chip suivante vers le bas (effet
                // escalier) ; Align::Min ancre toutes les chips sur le haut.
                {
                    // Epuises en orange si > 0.
                    let epuises_color = if n_epuises > 0 {
                        Some(COLOR_WARNING)
                    } else {
                        None
                    };
                    let mut chips: Vec<(String, &str, Option<egui::Color32>)> = vec![
                        (
                            n_dossiers.to_string(),
                            tr(self.lang, TrKey::ChipDossiers),
                            None,
                        ),
                        (
                            n_epuises.to_string(),
                            tr(self.lang, TrKey::ChipEpuises),
                            epuises_color,
                        ),
                        (
                            format!("{total_vues}/{total_images}"),
                            tr(self.lang, TrKey::ChipVues),
                            None,
                        ),
                    ];
                    if !self.filter_input.is_empty() {
                        chips.push((
                            format!("{n_affiches}/{n_dossiers}"),
                            tr(self.lang, TrKey::ChipAffiches),
                            None,
                        ));
                    }
                    let spacing = ui.spacing().item_spacing.x;
                    let avail = ui.available_width() - spacing * (chips.len() as f32 - 1.0);
                    let poids: Vec<f32> = chips
                        .iter()
                        .map(|(v, l, _)| (v.chars().count() + l.chars().count() + 1) as f32)
                        .collect();
                    let total_poids: f32 = poids.iter().sum();
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                        for ((value, label, color), p) in chips.iter().zip(&poids) {
                            stat_chip(ui, value, label, *color, avail * p / total_poids);
                        }
                    });
                }

                ui.add_space(SPACING_XS);

                // Toolbar 2x2 : Ligne 1 (Ajouter / Rafraichir).
                {
                    let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                    ui.horizontal(|ui| {
                        let label_ajouter = egui::RichText::new(icon_label(
                            Icon::FolderPlus,
                            tr(self.lang, TrKey::BtnAjouterDossier),
                        ))
                        .color(egui::Color32::WHITE);
                        if button_primary_sized(ui, label_ajouter, w).clicked() {
                            self.pick_folders();
                        }
                        if button_neutral_sized(
                            ui,
                            icon_label(Icon::RefreshCw, tr(self.lang, TrKey::BtnRafraichir)),
                            w,
                            BTN_H_MD,
                        )
                        .clicked()
                        {
                            self.refresh();
                        }
                    });
                }

                ui.add_space(SPACING_XS);

                // Toolbar 2x2 : Ligne 2 (Filtrer / Tout supprimer ou confirmation).
                {
                    let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                    ui.horizontal(|ui| {
                        if self.confirm_remove_all {
                            // Mode confirmation : deux boutons (Confirmer / Annuler).
                            if button_neutral_sized(
                                ui,
                                egui::RichText::new(tr(self.lang, TrKey::BtnConfirmerRetraitTout))
                                    .color(egui::Color32::LIGHT_RED),
                                w,
                                BTN_H_MD,
                            )
                            .clicked()
                            {
                                self.action_tout_retirer();
                            }
                            if button_neutral_sized(
                                ui,
                                egui::RichText::new(icon_label(
                                    Icon::X,
                                    tr(self.lang, TrKey::BtnAnnuler),
                                ))
                                .color(COLOR_ERROR),
                                w,
                                BTN_H_MD,
                            )
                            .clicked()
                            {
                                self.confirm_remove_all = false;
                            }
                        } else {
                            // Mode normal : Filtrer + Tout supprimer.
                            let label_filtrer = egui::RichText::new(icon_label(
                                Icon::Filter,
                                tr(self.lang, TrKey::BtnFiltrer),
                            ))
                            .color(egui::Color32::WHITE);
                            if button_utility_sized(ui, label_filtrer, w).clicked() {
                                self.show_filter = !self.show_filter;
                            }
                            ui.add_enabled_ui(!self.config.folders.is_empty(), |ui| {
                                if button_neutral_sized(
                                    ui,
                                    egui::RichText::new(icon_label(
                                        Icon::Trash2,
                                        tr(self.lang, TrKey::BtnToutSupprimer),
                                    ))
                                    .color(COLOR_ERROR),
                                    w,
                                    BTN_H_MD,
                                )
                                .clicked()
                                {
                                    self.confirm_remove_all = true;
                                }
                            });
                        }
                    });
                }

                ui.add_space(SPACING_XS);

                // Toolbar 2x2 : Ligne 3 (Reinitialiser le cycle / Vue compacte).
                {
                    let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                    ui.horizontal(|ui| {
                        if button_neutral_sized(
                            ui,
                            icon_label(
                                Icon::RotateCcw,
                                tr(self.lang, TrKey::BtnReinitialiserCycle),
                            ),
                            w,
                            BTN_H_MD,
                        )
                        .clicked()
                        {
                            self.action_reset_cycle();
                        }
                        // "Vue compacte" (ex "Masquer les dossiers") : dit ou on
                        // va plutot que ce qui disparait (retour utilisateur),
                        // miroir du bouton "Vue étendue" du mode compact.
                        let label_masquer = egui::RichText::new(icon_label(
                            Icon::Minimize2,
                            tr(self.lang, TrKey::BtnVueCompacte),
                        ))
                        .color(egui::Color32::WHITE);
                        if button_utility_sized(ui, label_masquer, w).clicked() {
                            self.config.compact = true;
                            self.persist();
                            self.last_auto_size = None;
                            self.wants_tray_anchor = true;
                        }
                    });
                }

                // Controles tri + filtre : visibles seulement si show_filter est vrai.
                if self.show_filter {
                    ui.horizontal(|ui| {
                        let mut sort_changed = false;
                        let lbl_ordre_ajout = tr(self.lang, TrKey::TriOrdreAjout);
                        let lbl_nom = tr(self.lang, TrKey::TriNom);
                        let lbl_avancement = tr(self.lang, TrKey::TriAvancement);
                        egui::ComboBox::from_label(tr(self.lang, TrKey::TriLabel))
                            .selected_text(match self.config.folder_sort {
                                FolderSort::Ajout => lbl_ordre_ajout,
                                FolderSort::Nom => lbl_nom,
                                FolderSort::Avancement => lbl_avancement,
                            })
                            .show_ui(ui, |ui| {
                                sort_changed |= ui
                                    .selectable_value(
                                        &mut self.config.folder_sort,
                                        FolderSort::Ajout,
                                        lbl_ordre_ajout,
                                    )
                                    .clicked();
                                sort_changed |= ui
                                    .selectable_value(
                                        &mut self.config.folder_sort,
                                        FolderSort::Nom,
                                        lbl_nom,
                                    )
                                    .clicked();
                                sort_changed |= ui
                                    .selectable_value(
                                        &mut self.config.folder_sort,
                                        FolderSort::Avancement,
                                        lbl_avancement,
                                    )
                                    .clicked();
                            });
                        if sort_changed {
                            self.persist();
                        }
                        ui.label(tr(self.lang, TrKey::LabelFiltrerDeuxPoints));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.filter_input)
                                .desired_width(FILTER_INPUT_W),
                        );
                        if ui
                            .button(icon_label(Icon::X, tr(self.lang, TrKey::BtnEffacer)))
                            .clicked()
                        {
                            self.filter_input.clear();
                        }
                    });
                }

                // Liste des dossiers : occupe tout l'espace disponible jusqu'au
                // bord de la zone de travail, puis scrolle.
                // above_list_h = hauteur de tout le contenu place avant la liste.
                let above_list_h = ui.cursor().top() - ui.min_rect().min.y;
                let list_max_h = {
                    let w = work_area;
                    let ppp = ctx.pixels_per_point();
                    let work_h = (w.bottom - w.top) as f32 / ppp;
                    // Miroir de la hauteur etendue de update() (zone - barre de
                    // titre + compensation de bordure, plus de marges TRAY_MARGIN
                    // depuis le passage pleine hauteur) : soustrait panneau bas
                    // et contenu au-dessus de la liste.
                    (work_h - title_bar_h + crate::window::compensation_ancrage(ppp)
                        - self.bottom_used_h
                        - above_list_h)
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
                            let full = f.display().to_string();
                            // Nom du dossier : composant final du chemin, repli sur le chemin complet.
                            let nom = f
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| full.clone());
                            ui.horizontal(|ui| {
                                // Icone dossier coloree (ambre) ancree a gauche.
                                ui.colored_label(
                                    COLOR_WARNING,
                                    char::from(Icon::Folder).to_string(),
                                );
                                // Layout droite-a-gauche : croix (droite), Recommencer, compteur,
                                // puis nom + chemin sur deux lignes (gauche, largeur restante).
                                // Troncature manuelle : `Label::truncate()` provoque une
                                // boucle de repaint permanente (piege documente).
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        // (1) Croix rouge de suppression ancree a droite (RTL : premier).
                                        if small_button_danger(ui, &char::from(Icon::X).to_string())
                                            .clicked()
                                        {
                                            to_remove = Some(idx);
                                        }
                                        // (2) Recommencer ce dossier : toujours visible, inactif
                                        // tant qu'aucune image de ce dossier n'est vue.
                                        if ui
                                            .add_enabled(
                                                seen > 0,
                                                egui::Button::new(icon_label(
                                                    Icon::RotateCcw,
                                                    tr(self.lang, TrKey::BtnRecommencer),
                                                ))
                                                .small(),
                                            )
                                            .clicked()
                                        {
                                            reset_folder = Some(idx);
                                        }
                                        // (3) Compteur vues/total ; orange si epuise, rouge si vide.
                                        if scanned && total == 0 {
                                            status_label(
                                                ui,
                                                tr(self.lang, TrKey::LabelAucuneImage),
                                                StatusKind::Empty,
                                            );
                                        } else if total > 0 && seen >= total {
                                            status_label(
                                                ui,
                                                &format!(
                                                    "{}{seen}/{total}",
                                                    tr(self.lang, TrKey::PrefixeEpuise)
                                                ),
                                                StatusKind::Warning,
                                            );
                                        } else {
                                            ui.label(format!("{seen}/{total}"));
                                        }
                                        // (4) Nom (ligne 1) + chemin elide (ligne 2) dans un
                                        // sous-layout LTR, largeur restante.
                                        ui.with_layout(
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.vertical(|ui| {
                                                    // Espacement reduit entre les deux lignes.
                                                    ui.spacing_mut().item_spacing.y = 2.0;
                                                    ui.label(&nom).on_hover_text(&full);
                                                    label_elide_px_weak(ui, &full, &full);
                                                });
                                            },
                                        );
                                    },
                                );
                            });
                            ui.add_space(SPACING_XS);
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
