//! Panneau du bas de l'interface (`App::ui_panneau_bas`).
//!
//! Commandes, revue, prolonger, statut, raccourcis, bannissements, options,
//! theme. Extrait de ui.rs sans changement de comportement.

use crate::app_media::EffetBan;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::rotation::{indices_ecrans_actifs, review_label};
use crate::{shellops, App, ReviewKind};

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

            // 3. Bouton Demarrer/Arreter : pleine largeur, orange, texte blanc centre.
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

            // 4. Ligne Fond precedent / Fond suivant : deux boutons neutres demi-largeur.
            // Ordre humain : le precedent a gauche, le suivant a droite.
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
            }

            // Section de revue detaillee : inchangee.
            if let Some(kind) = self.review_state.review {
                let batch = match kind {
                    ReviewKind::Current => self.media.current_batch.clone(),
                    ReviewKind::Previous => self.media.previous_batch.clone(),
                };
                // Largeur necessaire recalculee a chaque frame (le lot peut
                // changer revue ouverte) : max-accumulee ligne par ligne
                // ci-dessous, lue par le dimensionnement dans App::update.
                self.review_state.review_needed_w = None;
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
                    .media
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
                    ReviewKind::Current => tr(self.interface.lang, TrKey::TitreImagesEnCours),
                    ReviewKind::Previous => tr(self.interface.lang, TrKey::TitreImagesPrecedentes),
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
                        let dims = self
                            .review_state
                            .review_dims
                            .get(i)
                            .cloned()
                            .unwrap_or_default();
                        // Duree du media, servie par le cache par chemin.
                        let dur = self.review_duration(path);
                        // Ligne video en lecture : deux boutons de seek en plus.
                        let seek_ok = if kind == ReviewKind::Current && !is_black {
                            video_seek_ok.get(path).copied()
                        } else {
                            None
                        };
                        ui.horizontal(|ui| {
                            let line =
                                review_label(i, path, &self.config.folders, self.interface.lang);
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
                                                        self.interface.lang,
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
                                                        self.interface.lang,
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
                                                        self.interface.lang,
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
                                                tr(self.interface.lang, TrKey::BtnCorbeille),
                                            ),
                                        )
                                        .clicked()
                                        {
                                            self.recycle(path.clone(), i, kind);
                                        }
                                        if small_button_danger(
                                            ui,
                                            &icon_label(
                                                Icon::Ban,
                                                tr(self.interface.lang, TrKey::BtnBannir),
                                            ),
                                        )
                                        .clicked()
                                        {
                                            let effet = if kind == ReviewKind::Current {
                                                EffetBan::Remplacer
                                            } else {
                                                EffetBan::Laisser
                                            };
                                            self.ban(path.clone(), i, effet);
                                        }
                                        if ui
                                            .small_button(tr(self.interface.lang, TrKey::BtnOuvrir))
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
                                        self.review_state.review_needed_w = Some(
                                            self.review_state
                                                .review_needed_w
                                                .unwrap_or(0.0)
                                                .max(needed),
                                        );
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
                    if let Some(session) = self.media.videos.iter().find(|v| v.path == seek_path) {
                        session.seek(secs);
                    }
                }
                if ui
                    .button(icon_label(
                        Icon::X,
                        tr(self.interface.lang, TrKey::BtnFermerRevue),
                    ))
                    .clicked()
                {
                    self.review_state.review = None;
                    self.review_state.review_dims.clear();
                    self.review_state.review_durations.clear();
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
                        self.media
                            .videos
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
                        self.media
                            .videos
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
                            // ":" fait partie du libelle : il est rendu inline et
                            // suit donc le numero quelle que soit sa largeur.
                            // Tweak 0.15 calibre visuellement avec l'utilisateur
                            // (0.2 descendait trop le glyphe Lucide, 0.0 et 0.1 le
                            // remontaient trop ; cible = les ":" encadrent le rond
                            // du "d" de "duree"), puis revalide tel quel apres le
                            // passage du libelle a la pile Proportional.
                            label_slot(
                                ui,
                                &format!("{} {} :", char::from(Icon::Monitor), i + 1),
                                FONT_TITLE,
                                row_h,
                                0.15,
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
                                    // Boutons texte seul (Phase 8 : plus de bitmap
                                    // +1/+10, meme style que le repli deja present
                                    // ci-dessous pour rester coherent visuellement).
                                    ui.add_enabled_ui(ok10, |ui| {
                                        if small_button_utility(
                                            ui,
                                            tr(self.interface.lang, TrKey::LabelPlus10m),
                                        )
                                        .clicked()
                                        {
                                            self.seek_video_on(i, 600);
                                        }
                                    });
                                    ui.add_enabled_ui(ok1, |ui| {
                                        if small_button_utility(
                                            ui,
                                            tr(self.interface.lang, TrKey::LabelPlus1m),
                                        )
                                        .clicked()
                                        {
                                            self.seek_video_on(i, 60);
                                        }
                                    });
                                    ui.add_enabled_ui(okrecul, |ui| {
                                        if small_button_utility(
                                            ui,
                                            tr(self.interface.lang, TrKey::LabelMoins1m),
                                        )
                                        .clicked()
                                        {
                                            self.seek_video_on(i, -60);
                                        }
                                    });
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
                                            self.interface.lang,
                                            TrKey::LabelDureePlaceholder,
                                        ))
                                        .size(FONT_BODY)
                                        .color(ui.visuals().weak_text_color())
                                    } else {
                                        egui::RichText::new(dur)
                                            .size(FONT_BODY)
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

            // 12. Label de statut : vue etendue uniquement (le mode compact reste
            // sobre, demande utilisateur).
            if !self.config.compact {
                section_separator(ui);
                ui.label(&self.interface.status);
            }
            // Capture apres le dernier widget : min_rect.height() = hauteur du
            // contenu du panneau, independante de la taille de la fenetre.
            self.interface.bottom_used_h = ui.min_rect().height();
        });
    }
}
