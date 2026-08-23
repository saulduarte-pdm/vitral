//! Panneau du bas de l'interface (`App::ui_panneau_bas`).
//!
//! Commandes, revue, prolonger, statut, raccourcis, bannissements, options,
//! theme. Extrait de ui.rs sans changement de comportement.
//!
//! Les deux sections les plus volumineuses vivent dans des sous-modules dedies
//! (meme motif que `src/app_update/`) : la section Revue (`revue`) et la carte
//! Prolonger (`prolonger`). Toutes deux consomment `ecrans_actifs`, calcule
//! UNE SEULE fois par frame ici et passe par reference : elles ne doivent
//! jamais le recalculer.

mod prolonger;
mod revue;

use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::profil;
use crate::rotation::indices_ecrans_actifs;
use crate::{App, ReviewKind};

impl App {
    /// Affiche le panneau du bas (commandes, revue, prolonger, statut, raccourcis,
    /// bannissements, options, theme). Capture la hauteur dans `self.interface.bottom_used_h`.
    pub(crate) fn ui_panneau_bas(&mut self, ctx: &egui::Context) {
        self.ensure_stitch_textures(ctx);
        // Ecrans reellement actifs (connectes) parmi les monitor_count comptes
        // par le shell : calcule UNE FOIS par frame, avant les sections qui en
        // dependent (revue, carte Prolonger, carte de statut), pour eviter un
        // appel COM par ligne et par frame.
        let ecrans_actifs: Vec<usize> =
            indices_ecrans_actifs(self.media.monitor_count as usize, |i| {
                self.ecran_utilisable(i)
            });
        // REGLE EGUI : TopBottomPanel doit etre declare AVANT le CentralPanel.
        egui::TopBottomPanel::bottom("panneau_bas").show(ctx, |ui| {
            section_separator(ui);

            // Compact : témoin profil (lecture seule) + écran noir latched.
            if self.config.compact {
                let profil_libelle = self
                    .config
                    .profils
                    .iter()
                    .find(|p| p.nom == self.config.profil_actif)
                    .map(|p| profil::libelle(p, self.interface.lang))
                    .unwrap_or_else(|| self.config.profil_actif.clone());
                bande(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let ctx_bo = ui.ctx().clone();
                            let bouton_noir = egui::Button::new(
                                egui::RichText::new(tr(
                                    self.interface.lang,
                                    TrKey::TrayEcranNoirQuitter,
                                ))
                                .size(FONT_BUTTON)
                                .color(egui::Color32::WHITE),
                            )
                            .small()
                            .selected(true)
                            .fill(PRIMARY);
                            if ui.add(bouton_noir).clicked() {
                                self.action_blackout(&ctx_bo);
                            }
                            label_elide_px(ui, &profil_libelle, &profil_libelle);
                        });
                    });
                });
                ui.add_space(SPACING_XS);
            }

            // Transport : Démarrer/Arrêter + précédent / suivant, une bande.
            bande(ui, |ui| {
                let (glyphe_toggle, texte_toggle) = if self.rotation.running {
                    (Icon::Square, tr(self.interface.lang, TrKey::BtnArreter))
                } else {
                    (Icon::Play, tr(self.interface.lang, TrKey::BtnDemarrer))
                };
                let bascule_active = self.bascule_disponible();
                if button_primary_full(ui, char::from(glyphe_toggle), texte_toggle, bascule_active)
                    .clicked()
                {
                    // L'etat bascule tout de suite : la frame suivante peint deja
                    // le nouveau libelle. Le travail lourd (pose des fonds, mpv),
                    // qui gele l'interface environ deux secondes, est seulement
                    // ARME ici et s'executera une fois cette frame presentee --
                    // sans quoi le clic ne produit aucun signal visible et parait
                    // perdu (voir App::pending_bascule).
                    self.rotation.running = !self.rotation.running;
                    crate::diag::log(&format!(
                        "running={} cause=bouton demarrer/arreter",
                        self.rotation.running
                    ));
                    self.rotation.pending_bascule = Some(self.rotation.running);
                    self.rotation.pending_frames = 0;
                    ctx.request_repaint();
                }

                ui.add_space(SPACING_XS);
                {
                    let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                    ui.horizontal(|ui| {
                        if button_neutral_sized(
                            ui,
                            egui::RichText::new(tr(self.interface.lang, TrKey::BtnFondPrecedent)),
                            w,
                            BTN_H_MD,
                        )
                        .clicked()
                        {
                            self.action_previous();
                        }
                        if button_neutral_sized(
                            ui,
                            egui::RichText::new(tr(self.interface.lang, TrKey::BtnFondSuivant)),
                            w,
                            BTN_H_MD,
                        )
                        .clicked()
                        {
                            self.action_next();
                        }
                    });
                }
            });

            // Historique / Revoir en cours : deux boutons neutres demi-largeur.
            ui.add_space(SPACING_XS);
            bande(ui, |ui| {
                let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                ui.horizontal(|ui| {
                    if button_neutral_sized(
                        ui,
                        egui::RichText::new(tr(self.interface.lang, TrKey::BtnHistorique)),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.review_state.review_dims =
                            self.compute_review_dims(self.media.previous_batch.len());
                        self.review_state.review = Some(ReviewKind::Previous);
                    }
                    if button_neutral_sized(
                        ui,
                        egui::RichText::new(tr(self.interface.lang, TrKey::BtnRevoirEnCours)),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.review_state.review_dims =
                            self.compute_review_dims(self.media.current_batch.len());
                        self.review_state.review = Some(ReviewKind::Current);
                    }
                });
            });

            // Section de revue detaillee : inchangee.
            revue::poser(self, ui, &ecrans_actifs);

            // 6. Carte "Prolonger" : une ligne par ecran ACTIF avec boutons violets
            // +1/+10 min. Un ecran debranche/eteint n'a plus de ligne (indices
            // filtres via ecrans_actifs, calcule en tete de fonction).
            prolonger::poser(self, ui, &ecrans_actifs);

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
                // Intervalle : chaque titre vit dans SON badge gris au rayon
                // unique RADIUS (docs/DESIGN.md, zone Bas de fenetre : plus de
                // forme pilule), meme fond que les boutons neutres. L'oeil ne
                // compare plus deux mots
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
                let lbl_secondes = tr(self.interface.lang, TrKey::LabelSecondes);
                let lbl_demarrage = tr(self.interface.lang, TrKey::TitreDemarrage);
                let lbl_intervalle = tr(self.interface.lang, TrKey::TitreIntervalle);
                let s_w = mesure(ui, lbl_secondes, FONT_BODY);
                // Largeur du plus large des deux textes d'etat du badge
                // Demarrage (Phase 8 : bouton texte, plus de glyphe Power) :
                // le badge ne doit pas changer de largeur au clic ni tronquer
                // le texte en hindi/chinois.
                let lbl_demarrage_actif = tr(self.interface.lang, TrKey::LabelDemarrageActif);
                let lbl_demarrage_desactive =
                    tr(self.interface.lang, TrKey::LabelDemarrageDesactive);
                let w_etat_demarrage = mesure(ui, lbl_demarrage_actif, FONT_BUTTON).max(mesure(
                    ui,
                    lbl_demarrage_desactive,
                    FONT_BUTTON,
                ));
                // Largeur de chaque colonne = max(titre, controle), plus une
                // marge de securite (l'arrondi de peinture des glyphes peut
                // depasser la mesure galley d'un pixel et tronquer le titre).
                let w_demarrage = mesure(ui, lbl_demarrage, FONT_BODY).max(w_etat_demarrage) + 6.0;
                let w_intervalle = mesure(ui, lbl_intervalle, FONT_BODY)
                    .max(field_w + ui.spacing().item_spacing.x + s_w)
                    + 6.0;
                // Marge horizontale interne des badges (largeur totale d'un
                // badge = colonne + 2 * marge).
                let marge_badge = 8.0;
                // Hauteur de la rangee de titre ; le controle occupe le reste
                // de BTN_H_MD pour que les badges s'alignent sur Parametres.
                let titre_h = FONT_BODY + 5.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), BTN_H_MD),
                    egui::Layout::right_to_left(egui::Align::Min),
                    |ui| {
                        // Titres a l'intensite des libelles de boutons (couleur
                        // de texte normale), taille reduite.
                        let titre = |t: &str| egui::RichText::new(t).size(FONT_BODY);
                        // Rangee de titre de hauteur FIXE (meme principe que la
                        // carte de statut) : titres alignes entre badges.
                        let zone_titre = |ui: &mut egui::Ui, w: f32, t: egui::RichText| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(w, titre_h),
                                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                                |ui| {
                                    ui.add(egui::Label::new(t).extend());
                                },
                            );
                        };
                        // Badge sobre au rayon unique RADIUS (docs/DESIGN.md,
                        // zone Bas de fenetre) : plus de forme pilule, qui
                        // reposait sur l'ancien rayon elargi a 12.
                        let badge = |ui: &mut egui::Ui, contenu: &mut dyn FnMut(&mut egui::Ui)| {
                            egui::Frame::none()
                                .fill(ui.visuals().widgets.inactive.weak_bg_fill)
                                .rounding(egui::Rounding::same(RADIUS))
                                .inner_margin(egui::Margin::symmetric(marge_badge, 0.0))
                                .show(ui, contenu);
                        };
                        // Badge intervalle (bord droit) : titre + champ + "s".
                        badge(ui, &mut |ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(w_intervalle, BTN_H_MD),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    pastille_intervalle(
                                        ui,
                                        lbl_intervalle,
                                        self.config.interval_secs,
                                    );
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(w_intervalle, BTN_H_MD - titre_h),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.style_mut().wrap_mode =
                                                Some(egui::TextWrapMode::Extend);
                                            let contenu_w =
                                                field_w + ui.spacing().item_spacing.x + s_w;
                                            ui.add_space(
                                                ((w_intervalle - contenu_w) / 2.0).max(0.0),
                                            );
                                            self.ui_champ_intervalle(ui, field_w);
                                            ui.label(
                                                egui::RichText::new(lbl_secondes).size(FONT_BODY),
                                            );
                                        },
                                    );
                                },
                            );
                        });
                        // Parametres au centre : largeur restante moins le
                        // badge demarrage encore a poser a sa gauche.
                        let w_params = (ui.available_width()
                            - (w_demarrage + 2.0 * marge_badge)
                            - ui.spacing().item_spacing.x)
                            .max(0.0);
                        if button_neutral_sized(
                            ui,
                            egui::RichText::new(icon_label(
                                Icon::Settings,
                                tr(self.interface.lang, TrKey::BtnParametres),
                            ))
                            .size(FONT_BUTTON),
                            w_params,
                            BTN_H_MD,
                        )
                        .clicked()
                        {
                            self.interface.show_settings = true;
                        }
                        // Badge demarrage (bord gauche) : titre + glyphe Power
                        // cliquable (bouton transparent, comme dans la carte de
                        // statut).
                        badge(ui, &mut |ui| {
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
                                            let couleur = if self.interface.launch_at_startup {
                                                ACCENT
                                            } else {
                                                ui.visuals().weak_text_color()
                                            };
                                            ui.spacing_mut().button_padding = egui::vec2(0.0, 0.0);
                                            let libelle_etat = if self.interface.launch_at_startup {
                                                tr(self.interface.lang, TrKey::LabelDemarrageActif)
                                            } else {
                                                tr(
                                                    self.interface.lang,
                                                    TrKey::LabelDemarrageDesactive,
                                                )
                                            };
                                            let bouton_power = egui::Button::new(
                                                egui::RichText::new(libelle_etat)
                                                    .size(FONT_BUTTON)
                                                    .color(couleur),
                                            )
                                            .fill(egui::Color32::TRANSPARENT)
                                            .stroke(egui::Stroke::NONE);
                                            if ui
                                                .add(bouton_power)
                                                .on_hover_text(tr(
                                                    self.interface.lang,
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
                self.interface.launch_at_startup = !self.interface.launch_at_startup;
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
                    tr(self.interface.lang, TrKey::BtnQuitter),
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

            // Plus de bandeau de statut en vue etendue : « Fond appliqué »
            // / « Erreur : écran 1 … » restent dans diagnostic.log.
            // Capture apres le dernier widget : min_rect.height() = hauteur du
            // contenu du panneau, independante de la taille de la fenetre.
            self.interface.bottom_used_h = ui.min_rect().height();
        });
    }
}
