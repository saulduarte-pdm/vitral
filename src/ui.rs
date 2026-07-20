use crate::config::MIN_INTERVAL_SECS;
use crate::ds::*;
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
    pub(crate) fn action_tout_retirer(&mut self) {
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
    pub(crate) fn action_reset_cycle(&mut self) {
        self.seen.clear();
        self.folder_infos_dirty = true;
        self.unreadable.clear();
        self.persist_state();
        self.refresh();
        self.status = tr(self.lang, TrKey::StatutCycleReinitialise).into();
    }

    /// Applique l'etat courant de `launch_at_startup` au registre Windows et met a
    /// jour le statut ; resynchronise le drapeau sur le registre en cas d'erreur.
    pub(crate) fn apply_startup_setting(&mut self) {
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
    pub(crate) fn ensure_stitch_textures(&mut self, ctx: &egui::Context) {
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
    pub(crate) fn ui_selecteur_langue(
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
}
