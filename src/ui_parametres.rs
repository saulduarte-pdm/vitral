//! Page Parametres de l'interface (`App::ui_page_parametres`).
//!
//! Remplace les panneaux habituels (panneau du bas + panneau central) quand
//! `self.interface.show_settings` est vrai : bouton Retour, carte Theme, cases a
//! cocher, ecrans, raccourcis clavier, bannissements. Extrait de ui.rs sans
//! changement de comportement.

use crate::app_media;
use crate::config::{Hotkeys, ThemeMode};
use crate::ds::*;
use crate::folders::ordre_bans;
use crate::historique;
use crate::hotkeys;
use crate::i18n::{tr, TrKey};
use crate::profil;
use crate::{shellops, App};

impl App {
    /// Affiche la page Parametres, en remplacement des panneaux habituels
    /// (panneau du bas + panneau central) quand `self.interface.show_settings` est vrai.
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
                                    tr(self.interface.lang, TrKey::BtnRetour),
                                ))
                                .size(FONT_BUTTON),
                                w,
                                BTN_H_MD,
                            )
                            .clicked()
                            {
                                self.interface.show_settings = false;
                            }
                            // Reste sur la page Parametres (retour utilisateur) :
                            // seule la fenetre bascule en gabarit etendu, Retour
                            // ramenera ensuite a la vue etendue.
                            if button_neutral_sized(
                                ui,
                                egui::RichText::new(tr(self.interface.lang, TrKey::BtnVueEtendue))
                                    .size(FONT_BUTTON),
                                w,
                                BTN_H_MD,
                            )
                            .clicked()
                            {
                                self.config.compact = false;
                                self.persist();
                                self.interface.last_auto_size = None;
                                self.interface.wants_tray_anchor = true;
                            }
                        });
                    } else if button_neutral_sized(
                        ui,
                        egui::RichText::new(icon_label(
                            Icon::ArrowLeft,
                            tr(self.interface.lang, TrKey::BtnRetour),
                        ))
                        .size(FONT_BUTTON),
                        ui.available_width(),
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.interface.show_settings = false;
                    }

                    // Carte theme : "Theme :" + selecteur segmente Clair/Sombre/Auto,
                    // au rayon unique RADIUS (docs/DESIGN.md, zone Ossature).
                    section_separator(ui);
                    card(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut changed = false;
                            let cur = self.config.theme;
                            // Libelle dans la meme colonne fixe que les lignes "Ecran N"
                            // (meme bord gauche, demande utilisateur), piste segmentee a droite.
                            // Hauteur REELLE de la piste segmentee : option (texte Button +
                            // padding) plus la marge interne de la piste (4 px x 2), pour
                            // centrer le libelle sur les options.
                            let row_h = ui.text_style_height(&egui::TextStyle::Button)
                                + 2.0 * ui.spacing().button_padding.y
                                + 8.0;
                            // Indente le libelle pour l'aligner sur le bord gauche de la
                            // case d'intervalle de la carte de statut (demande utilisateur).
                            ui.add_space(18.0);
                            label_slot_accent(
                                ui,
                                tr(self.interface.lang, TrKey::LabelTheme),
                                FONT_TITLE,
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
                                            tr(self.interface.lang, TrKey::PilleClair),
                                        )
                                        .clicked()
                                        {
                                            self.config.theme = ThemeMode::Light;
                                            changed = true;
                                        }
                                        if pill_selected(
                                            ui,
                                            cur == ThemeMode::Dark,
                                            tr(self.interface.lang, TrKey::PilleSombre),
                                        )
                                        .clicked()
                                        {
                                            self.config.theme = ThemeMode::Dark;
                                            changed = true;
                                        }
                                        if pill_selected(
                                            ui,
                                            cur == ThemeMode::Auto,
                                            tr(self.interface.lang, TrKey::PilleAuto),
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

                    // Carte Profils : ComboBox du profil actif + gestion
                    // (Nouveau / Renommer / Supprimer). config.folders reste
                    // la source de verite lue par le pipeline ; changer de
                    // profil recopie ses dossiers dedans (profil::basculer),
                    // editer les dossiers recopie vers le profil actif
                    // (profil::synchroniser_actif, deja cable aux trois
                    // points d'ecriture de config.folders).
                    section_separator(ui);
                    card(ui, |ui| {
                        let profil_actif_nom = self.config.profil_actif.clone();
                        let profil_actif_libelle = self
                            .config
                            .profils
                            .iter()
                            .find(|p| p.nom == profil_actif_nom)
                            .map(|p| profil::libelle(p, self.interface.lang))
                            .unwrap_or_default();
                        // Contrainte d'emprunt egui : impossible d'iterer
                        // &self.config.profils et d'appeler &mut self dans la
                        // meme closure (meme motif que la ComboBox de tri,
                        // ui_central.rs) : on collecte d'abord les donnees
                        // (nom brut, libelle), on note l'action voulue dans
                        // une variable locale, on l'execute APRES la closure.
                        let profils_choix: Vec<(String, String)> = self
                            .config
                            .profils
                            .iter()
                            .map(|p| (p.nom.clone(), profil::libelle(p, self.interface.lang)))
                            .collect();
                        let mut bascule_vers: Option<String> = None;
                        ui.horizontal(|ui| {
                            ui.label(tr(self.interface.lang, TrKey::LabelProfil));
                            egui::ComboBox::from_id_salt("profil_actif_combo")
                                .selected_text(profil_actif_libelle)
                                .show_ui(ui, |ui| {
                                    for (nom, libelle) in &profils_choix {
                                        let selectionne = *nom == profil_actif_nom;
                                        if ui
                                            .selectable_label(selectionne, libelle.as_str())
                                            .clicked()
                                            && !selectionne
                                        {
                                            bascule_vers = Some(nom.clone());
                                        }
                                    }
                                });
                        });

                        // Case a cocher du profil virtuel "Favoris" (lot 4c-c
                        // chantier profils) : superpose au profil reel sans
                        // le remplacer dans l'interface (App::basculer_favoris
                        // ne touche ni config.folders ni profil_nom_input).
                        // Meme motif d'emprunt que le reste de la carte :
                        // action notee en locale, executee apres la closure.
                        let mut action_favoris: Option<bool> = None;
                        {
                            let mut favoris_actif = self.config.favoris_actif;
                            if setting_checkbox(
                                ui,
                                &mut favoris_actif,
                                tr(self.interface.lang, TrKey::ProfilFavoris),
                            ) {
                                action_favoris = Some(favoris_actif);
                            }
                        }

                        let mut action_nouveau = false;
                        let mut action_renommer = false;
                        let mut action_supprimer = false;
                        // Deux lignes plutot qu'une (Phase 9, audit de largeur
                        // du 2026-08-17) : label + champ mesures a 618 px de
                        // large au pire cas (francais), superieur a toute
                        // largeur de fenetre envisagee (400/520/560) -- le
                        // repli sur deux lignes est donc inconditionnel, pas
                        // une adaptation dynamique a la largeur disponible.
                        ui.horizontal(|ui| {
                            ui.label(tr(self.interface.lang, TrKey::LabelNomProfil));
                            ui.add(
                                egui::TextEdit::singleline(
                                    &mut self.profils_state.profil_nom_input,
                                )
                                .desired_width(ui.available_width()),
                            );
                        });
                        ui.horizontal(|ui| {
                            if button_utility(ui, tr(self.interface.lang, TrKey::BtnProfilNouveau))
                                .clicked()
                            {
                                action_nouveau = true;
                            }
                            if button_utility(ui, tr(self.interface.lang, TrKey::BtnProfilRenommer))
                                .clicked()
                            {
                                action_renommer = true;
                            }
                            if button_danger(ui, tr(self.interface.lang, TrKey::BtnProfilSupprimer))
                                .clicked()
                            {
                                action_supprimer = true;
                            }
                        });

                        if let Some(nom) = bascule_vers {
                            self.basculer_profil(&nom);
                        }
                        if let Some(actif) = action_favoris {
                            self.basculer_favoris(actif);
                        }
                        if action_nouveau {
                            let trimme = self.profils_state.profil_nom_input.trim().to_string();
                            let defaut = tr(self.interface.lang, TrKey::ProfilNouveauNomParDefaut)
                                .to_string();
                            let nom_souhaite = if trimme.is_empty() { &defaut } else { &trimme };
                            // Un profil cree HERITE des dossiers courants. Le
                            // partir vide faisait basculer sur une playlist vide
                            // sans rien dire a l'utilisateur : le bouton Demarrer
                            // paraissait mort (diagnostic du 2026-08-16).
                            let herites = self.config.folders.clone();
                            let nom_retenu = profil::creer(&mut self.config, nom_souhaite, herites);
                            // La creation bascule aussitot sur le nouveau profil :
                            // meme post-traitement que toute autre bascule, donc
                            // meme point d'entree.
                            self.basculer_profil(&nom_retenu);
                        }
                        if action_renommer {
                            let actif = self.config.profil_actif.clone();
                            if let Ok(nom_retenu) = profil::renommer(
                                &mut self.config,
                                &actif,
                                &self.profils_state.profil_nom_input,
                            ) {
                                // Fait suivre l'historique du profil renomme
                                // sous son nouveau nom (identification par
                                // nom, voir src/historique.rs). `nom_retenu`
                                // est le nom REELLEMENT retenu par
                                // `profil::renommer` (peut differer du nom
                                // demande, voir `profil::nom_unique`) : c'est
                                // celui-la, pas `self.profils_state.profil_nom_input`, qui
                                // doit servir de nouvelle cle.
                                historique::renommer(
                                    &mut self.state.historiques,
                                    &actif,
                                    &nom_retenu,
                                );
                                self.profils_state.profil_nom_input = nom_retenu;
                                self.persist();
                                self.persist_state();
                            }
                        }
                        if action_supprimer {
                            let actif = self.config.profil_actif.clone();
                            match profil::supprimer(&mut self.config, &actif) {
                                Err(profil::ErreurProfil::DernierProfil) => {
                                    self.interface.status =
                                        tr(self.interface.lang, TrKey::StatutProfilDernier)
                                            .to_string();
                                }
                                Ok(()) => {
                                    // `profil::supprimer` a deja bascule
                                    // `config.profil_actif` sur le profil de
                                    // repli (et recopie ses dossiers) : pas de
                                    // second appel a `basculer_profil` ici
                                    // (double bascule), seulement le meme
                                    // ajustement d'historique que
                                    // `App::changer_source_historique` --
                                    // retirer l'entree du profil supprime
                                    // (relevee AVANT l'appel a
                                    // `profil::supprimer`, via `actif`) puis
                                    // charger celui du profil de repli, deja
                                    // actif dans `self.config`.
                                    historique::supprimer(&mut self.state.historiques, &actif);
                                    self.historique_state.historique = historique::lire(
                                        &self.state.historiques,
                                        &historique::cle_courante(
                                            &self.config.profil_actif,
                                            self.config.favoris_actif,
                                        ),
                                        self.media.monitor_count as usize,
                                        app_media::HISTORIQUE_MAX,
                                    );
                                    self.media.folder_images.clear();
                                    self.profils_state.profil_nom_input =
                                        self.config.profil_actif.clone();
                                    self.persist();
                                    self.persist_state();
                                    self.media.folder_infos_dirty = true;
                                    self.refresh();
                                }
                                Err(profil::ErreurProfil::Inconnu) => {}
                            }
                        }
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
                                tr(self.interface.lang, TrKey::ChkInclureSousDossiers),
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
                                tr(self.interface.lang, TrKey::ChkPlusieursVideos),
                            ) {
                                // Pas de refresh : le quota s'applique au prochain apply_next ;
                                // les videos deja en cours finissent normalement.
                                self.config.multi_videos = multi_videos;
                                self.persist();
                            }
                        }
                        if setting_checkbox(
                            ui,
                            &mut self.interface.launch_at_startup,
                            tr(self.interface.lang, TrKey::TooltipLancerDemarrage),
                        ) {
                            self.apply_startup_setting();
                        }
                        {
                            let mut autoplay = self.config.autoplay;
                            if setting_checkbox(
                                ui,
                                &mut autoplay,
                                tr(self.interface.lang, TrKey::ChkLancerRotationDemarrage),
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
                                tr(self.interface.lang, TrKey::ChkDemarrerVueEtendue),
                            ) {
                                self.config.start_expanded = start_expanded;
                                self.persist();
                            }
                        }
                        {
                            let mut pause_plein_ecran = self.config.pause_plein_ecran;
                            if setting_checkbox(
                                ui,
                                &mut pause_plein_ecran,
                                tr(self.interface.lang, TrKey::LabelPausePleinEcran),
                            ) {
                                self.config.pause_plein_ecran = pause_plein_ecran;
                                self.persist();
                            }
                        }
                        {
                            let mut fermer_avec_windows = self.config.fermer_avec_windows;
                            if setting_checkbox(
                                ui,
                                &mut fermer_avec_windows,
                                tr(self.interface.lang, TrKey::LabelFermerAvecWindows),
                            ) {
                                self.config.fermer_avec_windows = fermer_avec_windows;
                                self.rotation.extinction.definir_option(fermer_avec_windows);
                                self.persist();
                            }
                        }
                    });

                    // Ecrans : une case a cocher par ecran compte par le shell,
                    // pour exclure manuellement un ecran allume mais eteint
                    // physiquement (non detectable par les API Windows).
                    section_separator(ui);
                    card(ui, |ui| {
                        ui.label(
                            egui::RichText::new(tr(self.interface.lang, TrKey::TitreEcrans))
                                .size(FONT_TITLE)
                                .strong(),
                        );
                        ui.add_space(SPACING_XS);
                        let n = self.media.monitor_count as usize;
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
                                        tr(self.interface.lang, TrKey::ChkUtiliserEcranPrefixe),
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
                            egui::RichText::new(tr(self.interface.lang, TrKey::TitreRaccourcis))
                                .size(FONT_TITLE)
                                .strong(),
                        );
                        ui.add_space(SPACING_XS);
                        // Modificateurs communs aux cases de la capture.
                        ui.horizontal(|ui| {
                            ui.label(tr(self.interface.lang, TrKey::LabelModificateurs));
                            ui.checkbox(
                                &mut self.interface.capture_ctrl,
                                tr(self.interface.lang, TrKey::ModCtrl),
                            );
                            ui.checkbox(
                                &mut self.interface.capture_alt,
                                tr(self.interface.lang, TrKey::ModAlt),
                            );
                            ui.checkbox(
                                &mut self.interface.capture_shift,
                                tr(self.interface.lang, TrKey::ModMaj),
                            );
                            ui.checkbox(
                                &mut self.interface.capture_win,
                                tr(self.interface.lang, TrKey::ModWin),
                            );
                        });
                        ui.add_space(SPACING_XS);

                        let action_defs: [(hotkeys::HotkeyAction, &str); 6] = [
                            (
                                hotkeys::HotkeyAction::ReviewCurrent,
                                tr(self.interface.lang, TrKey::BtnRevoirEnCours),
                            ),
                            (
                                hotkeys::HotkeyAction::ReviewPrevious,
                                tr(self.interface.lang, TrKey::ActionRevoirPrecedentes),
                            ),
                            (
                                hotkeys::HotkeyAction::Next,
                                tr(self.interface.lang, TrKey::BtnFondSuivant),
                            ),
                            (
                                hotkeys::HotkeyAction::Previous,
                                tr(self.interface.lang, TrKey::BtnFondPrecedent),
                            ),
                            (
                                hotkeys::HotkeyAction::Pause,
                                tr(self.interface.lang, TrKey::ActionPauseReprise),
                            ),
                            (
                                hotkeys::HotkeyAction::ToggleWindow,
                                tr(self.interface.lang, TrKey::ActionAfficherMasquerFenetre),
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
                            let is_conflict = self.interface.hotkey_conflicts.contains(action);
                            ui.horizontal(|ui| {
                                ui.label(*label);
                                if is_conflict {
                                    status_label(
                                        ui,
                                        &format!(
                                            "{}{}",
                                            hotkeys::display_combo(combo),
                                            tr(self.interface.lang, TrKey::SuffixeDejaUtilise)
                                        ),
                                        StatusKind::Error,
                                    );
                                } else {
                                    ui.label(hotkeys::display_combo(combo));
                                }
                                if self.interface.capturing == Some(*action) {
                                    ui.label(tr(self.interface.lang, TrKey::StatutAppuieTouche));
                                } else if ui
                                    .small_button(icon_label(
                                        Icon::Keyboard,
                                        tr(self.interface.lang, TrKey::BtnDefinirTouche),
                                    ))
                                    .clicked()
                                {
                                    set_action = Some(*action);
                                }
                            });
                        }

                        ui.add_space(SPACING_XS);
                        if ui
                            .button(tr(self.interface.lang, TrKey::BtnReinitialiserRaccourcis))
                            .clicked()
                        {
                            reset = true;
                        }

                        if let Some(action) = set_action {
                            self.interface.capturing = Some(action);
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
                    let titre_ban = tr(self.interface.lang, TrKey::TitreBannissements);
                    let ban_header = if n_ban == 0 {
                        titre_ban.to_string()
                    } else {
                        format!("{titre_ban} ({n_ban})")
                    };
                    let mut to_unban: Option<usize> = None;
                    let mut to_recycle: Option<usize> = None;
                    card(ui, |ui| {
                        ui.label(egui::RichText::new(ban_header).size(FONT_TITLE).strong());
                        ui.add_space(SPACING_XS);
                        if self.config.banned.is_empty() {
                            ui.label(tr(self.interface.lang, TrKey::LabelAucuneImageBannie));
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
                                                        tr(
                                                            self.interface.lang,
                                                            TrKey::BtnSupprimer,
                                                        ),
                                                    ),
                                                )
                                                .clicked()
                                                {
                                                    to_recycle = Some(idx_reel);
                                                }
                                                if ui
                                                    .small_button(tr(
                                                        self.interface.lang,
                                                        TrKey::BtnDebannir,
                                                    ))
                                                    .clicked()
                                                {
                                                    to_unban = Some(idx_reel);
                                                }
                                                if ui
                                                    .small_button(tr(
                                                        self.interface.lang,
                                                        TrKey::BtnOuvrir,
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
                                self.interface.status = format!(
                                    "{}{e}",
                                    tr(self.interface.lang, TrKey::PrefixeErreurCorbeille)
                                )
                            }
                        }
                    }

                    // Integrite de mpv.exe : lecture seule, le calcul est fait
                    // en tache de fond au premier lancement video
                    // (app_media::apply_media_on). Verrou court : on copie le
                    // resultat puis on relache immediatement le mutex.
                    section_separator(ui);
                    let resultat = self
                        .media
                        .integrite_mpv
                        .try_lock()
                        .ok()
                        .and_then(|guard| guard.clone());
                    card(ui, |ui| {
                        ui.label(
                            egui::RichText::new(tr(self.interface.lang, TrKey::TitreIntegriteMpv))
                                .size(FONT_TITLE)
                                .strong(),
                        );
                        ui.add_space(SPACING_XS);
                        match resultat {
                            None => {
                                ui.label(tr(
                                    self.interface.lang,
                                    TrKey::StatutIntegritePasEncoreVerifiee,
                                ));
                            }
                            Some((etat, calcule)) => {
                                let (libelle_etat, key) = match etat {
                                    crate::mpv_integrite::EtatIntegriteMpv::Conforme => (
                                        tr(self.interface.lang, TrKey::StatutIntegriteConforme),
                                        None,
                                    ),
                                    crate::mpv_integrite::EtatIntegriteMpv::NonConforme => (
                                        tr(self.interface.lang, TrKey::StatutIntegriteNonConforme),
                                        Some(TrKey::AlerteIntegriteNonConforme),
                                    ),
                                    crate::mpv_integrite::EtatIntegriteMpv::Inconnu => (
                                        tr(self.interface.lang, TrKey::StatutIntegriteInconnu),
                                        None,
                                    ),
                                    crate::mpv_integrite::EtatIntegriteMpv::Indisponible => (
                                        tr(self.interface.lang, TrKey::StatutIntegriteIndisponible),
                                        None,
                                    ),
                                };
                                ui.label(libelle_etat);
                                if let Some(empreinte) = &calcule {
                                    ui.label(format!(
                                        "{}{empreinte}",
                                        tr(self.interface.lang, TrKey::LabelEmpreinteCalculee)
                                    ));
                                }
                                if let Some(attendue) = crate::mpv_integrite::empreinte_attendue() {
                                    ui.label(format!(
                                        "{}{attendue}",
                                        tr(self.interface.lang, TrKey::LabelEmpreinteAttendue)
                                    ));
                                }
                                if let Some(alerte_key) = key {
                                    ui.add_space(SPACING_XS);
                                    ui.label(
                                        egui::RichText::new(tr(self.interface.lang, alerte_key))
                                            .color(COLOR_ERROR)
                                            .strong(),
                                    );
                                }
                            }
                        }
                    });
                });
        });
    }
}
