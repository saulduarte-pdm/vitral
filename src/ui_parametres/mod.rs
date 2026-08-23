//! Page Parametres de l'interface (`App::ui_page_parametres`).
//!
//! Remplace les panneaux habituels (panneau du bas + panneau central) quand
//! `self.interface.show_settings` est vrai : bouton Retour, carte Theme, cases a
//! cocher, ecrans, raccourcis clavier, bannissements. Extrait de ui.rs sans
//! changement de comportement.
//!
//! Les deux cartes les plus volumineuses vivent dans des sous-modules dedies
//! (meme motif que `src/app_update/`) : la carte Profils (`profils`) et la
//! carte Raccourcis (`raccourcis`). Le parent garde l'ossature de la page --
//! CentralPanel, ScrollArea, bouton Retour -- et les separateurs de section,
//! pour que l'ordre des cartes reste lisible ici.

mod favoris;
mod profils;
mod raccourcis;

use crate::config::{SombreVariante, ThemeMode};
use crate::ds::*;
use crate::folders::ordre_bans;
use crate::i18n::{tr, TrKey};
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
                            label_slot(
                                ui,
                                tr(self.interface.lang, TrKey::LabelTheme),
                                FONT_TITLE,
                                row_h,
                                0.55,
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
                        let sombre_visible = matches!(self.config.theme, ThemeMode::Dark)
                            || (self.config.theme == ThemeMode::Auto && ui.visuals().dark_mode);
                        if sombre_visible {
                            ui.add_space(SPACING_XS);
                            let mut variante_changed = false;
                            let cur_var = self.config.sombre_variante;
                            ui.horizontal(|ui| {
                                segmented_track(ui, |ui| {
                                    if pill_selected(
                                        ui,
                                        cur_var == SombreVariante::Graphite,
                                        tr(self.interface.lang, TrKey::HabillageGraphite),
                                    )
                                    .clicked()
                                    {
                                        self.config.sombre_variante = SombreVariante::Graphite;
                                        variante_changed = true;
                                    }
                                    if pill_selected(
                                        ui,
                                        cur_var == SombreVariante::Ardoise,
                                        tr(self.interface.lang, TrKey::HabillageArdoise),
                                    )
                                    .clicked()
                                    {
                                        self.config.sombre_variante = SombreVariante::Ardoise;
                                        variante_changed = true;
                                    }
                                });
                            });
                            if variante_changed {
                                self.persist();
                            }
                        }
                    });

                    // Carte Profils : ComboBox du profil actif + gestion
                    // (Nouveau / Renommer / Supprimer). config.folders reste
                    // la source de verite lue par le pipeline ; changer de
                    // profil recopie ses dossiers dedans (profil::basculer),
                    // editer les dossiers recopie vers le profil actif
                    // (profil::synchroniser_actif, deja cable aux trois
                    // points d'ecriture de config.folders).
                    section_separator(ui);
                    profils::poser(self, ui);

                    section_separator(ui);
                    favoris::poser(self, ui);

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
                    raccourcis::poser(self, ui);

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
