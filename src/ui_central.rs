//! Panneau central de l'interface (`App::ui_panneau_central`).
//!
//! Affiche le titre, la synthese des dossiers (chips), la toolbar et la
//! liste scrollable des dossiers. Extrait de ui.rs sans changement de
//! comportement.

use crate::config::FolderSort;
use crate::ds::*;
use crate::folders::ordre_dossiers;
use crate::i18n::{tr, TrKey};
use crate::ui_parametres::{
    confirmation_reset_visible, confirmation_retrait_visible, largeur_colonnes_egales,
    tout_recommencer_actif,
};
use crate::App;

impl App {
    /// Gestion des dossiers (chips, ajout, scan, filtre, liste) sans `CentralPanel`.
    ///
    /// Onglet Dossiers des Paramètres : la liste prend le reste sous la barre.
    /// Réemploie `pick_folders`, `refresh`, `persist` et `action_tout_retirer`.
    pub(crate) fn ui_gestion_dossiers(&mut self, ui: &mut egui::Ui) {
        // Synthese et tri : utilise le cache folder_infos.
        let compteurs: Vec<(usize, usize)> = self
            .media
            .folder_infos
            .iter()
            .map(|fi| (fi.vues, fi.total))
            .collect();
        let ordre = ordre_dossiers(
            &self.media.folder_infos,
            self.config.folder_sort,
            &self.interface.filter_input,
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
            // Epuises en ambre si > 0 (docs/DESIGN.md : plus d'orange
            // hors Demarrer/Arreter).
            let epuises_color = if n_epuises > 0 {
                Some(palette_ui(ui).lisible(AMBER))
            } else {
                None
            };
            let mut chips: Vec<(String, &str, Option<egui::Color32>)> = vec![
                (
                    n_dossiers.to_string(),
                    tr(self.interface.lang, TrKey::ChipDossiers),
                    None,
                ),
                (
                    n_epuises.to_string(),
                    tr(self.interface.lang, TrKey::ChipEpuises),
                    epuises_color,
                ),
                (
                    format!("{total_vues}/{total_images}"),
                    tr(self.interface.lang, TrKey::ChipVues),
                    None,
                ),
            ];
            if !self.interface.filter_input.is_empty() {
                chips.push((
                    format!("{n_affiches}/{n_dossiers}"),
                    tr(self.interface.lang, TrKey::ChipAffiches),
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

        // Ligne 1 : Ajouter | Rafraîchir | Filtrer. La confirmation n'est
        // jamais un remplacement de cette ligne (même règle P1-8).
        {
            let w = largeur_colonnes_egales(ui.available_width(), ui.spacing().item_spacing.x, 3);
            ui.horizontal(|ui| {
                let label_ajouter = icon_label(
                    Icon::FolderPlus,
                    tr(self.interface.lang, TrKey::BtnAjouterDossier),
                );
                if button_utility_sized(ui, label_ajouter, w).clicked() {
                    self.pick_folders();
                }
                if button_neutral_sized(
                    ui,
                    tr(self.interface.lang, TrKey::BtnRafraichir),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.refresh();
                }
                let label_filtrer = tr(self.interface.lang, TrKey::BtnFiltrer);
                if button_utility_sized(ui, label_filtrer, w).clicked() {
                    self.interface.show_filter = !self.interface.show_filter;
                }
            });
        }

        ui.add_space(SPACING_XS);

        // Ligne 2 : Tout recommencer | Tout supprimer.
        {
            let w = largeur_colonnes_egales(ui.available_width(), ui.spacing().item_spacing.x, 2);
            ui.horizontal(|ui| {
                ui.add_enabled_ui(tout_recommencer_actif(n_dossiers, total_vues), |ui| {
                    if button_neutral_sized(
                        ui,
                        tr(self.interface.lang, TrKey::BtnToutRecommencer),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.interface.armer_confirm_tout_recommencer();
                    }
                });
                ui.add_enabled_ui(!self.config.folders.is_empty(), |ui| {
                    if button_neutral_sized(
                        ui,
                        egui::RichText::new(tr(self.interface.lang, TrKey::BtnToutSupprimer))
                            .color(palette_ui(ui).lisible(COLOR_ERROR)),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.interface.armer_confirm_tout_retirer();
                    }
                });
            });
        }

        if confirmation_reset_visible(
            self.interface.confirm_reset_all,
            self.config.folders.len(),
            total_vues,
        ) {
            ui.add_space(SPACING_XS);
            let w = largeur_colonnes_egales(ui.available_width(), ui.spacing().item_spacing.x, 2);
            ui.horizontal(|ui| {
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(
                        self.interface.lang,
                        TrKey::BtnConfirmerToutRecommencer,
                    ))
                    .color(palette_ui(ui).lisible(egui::Color32::LIGHT_RED)),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.action_reset_cycle();
                }
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(self.interface.lang, TrKey::BtnAnnuler))
                        .color(palette_ui(ui).lisible(COLOR_ERROR)),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.interface.confirm_reset_all = false;
                }
            });
        } else if confirmation_retrait_visible(
            self.interface.confirm_remove_all,
            self.config.folders.len(),
        ) {
            ui.add_space(SPACING_XS);
            let w = largeur_colonnes_egales(ui.available_width(), ui.spacing().item_spacing.x, 2);
            ui.horizontal(|ui| {
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(self.interface.lang, TrKey::BtnConfirmerRetraitTout))
                        .color(palette_ui(ui).lisible(egui::Color32::LIGHT_RED)),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.action_tout_retirer();
                }
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(self.interface.lang, TrKey::BtnAnnuler))
                        .color(palette_ui(ui).lisible(COLOR_ERROR)),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.interface.confirm_remove_all = false;
                }
            });
        }

        ui.add_space(SPACING_XS);

        // Controles tri + filtre : visibles seulement si show_filter est vrai.
        if self.interface.show_filter {
            ui.horizontal(|ui| {
                let mut sort_changed = false;
                let lbl_ordre_ajout = tr(self.interface.lang, TrKey::TriOrdreAjout);
                let lbl_nom = tr(self.interface.lang, TrKey::TriNom);
                let lbl_avancement = tr(self.interface.lang, TrKey::TriAvancement);
                egui::ComboBox::from_label(tr(self.interface.lang, TrKey::TriLabel))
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
                ui.label(tr(self.interface.lang, TrKey::LabelFiltrerDeuxPoints));
                ui.add(
                    egui::TextEdit::singleline(&mut self.interface.filter_input)
                        .desired_width(FILTER_INPUT_W),
                );
                if ui
                    .button(tr(self.interface.lang, TrKey::BtnEffacer))
                    .clicked()
                {
                    self.interface.filter_input.clear();
                }
            });
        }

        // Onglet Dossiers : le reste sous les chips et la toolbar, plancher
        // SCROLL_BAN_H (plus de plafond 160 px : la vue étendue n'héberge plus
        // cette liste).
        let list_max_h = (ui.available_height() - 8.0).max(SCROLL_BAN_H);
        let mut to_remove = None;
        let mut reset_folder = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .max_height(list_max_h)
            .show(ui, |ui| {
                for &idx in &ordre {
                    // `ordre` vient de folder_infos (le cache), la ligne lit
                    // config.folders (la liste reelle) : un cache en retard
                    // d'une frame porte un indice de trop. On saute la ligne
                    // au lieu de paniquer -- la frame suivante, le cache
                    // reconstruit, la liste est de nouveau complete.
                    let Some(f) = self.config.folders.get(idx) else {
                        continue;
                    };
                    // Compteur vues/total : reutilise le cache (compteurs extrait
                    // en debut de frame, jamais de recompte par image ici).
                    // scanned : vrai si folder_images contient une entree pour
                    // ce dossier (cache rempli apres le 1er refresh).
                    let scanned = self.media.folder_images.get(idx).is_some();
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
                            palette_ui(ui).lisible(AMBER),
                            char::from(Icon::Folder).to_string(),
                        );
                        // Layout droite-a-gauche : croix (droite), Recommencer, compteur,
                        // puis nom + chemin sur deux lignes (gauche, largeur restante).
                        // Troncature manuelle : `Label::truncate()` provoque une
                        // boucle de repaint permanente (piege documente).
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // (1) Croix rouge de suppression ancree a droite (RTL : premier).
                            // Phase 8 (quota d'icones) : glyphe retire, libelle
                            // texte ajoute (le bouton n'en portait aucun avant).
                            if small_button_danger(ui, tr(self.interface.lang, TrKey::BtnSupprimer))
                                .clicked()
                            {
                                to_remove = Some(idx);
                            }
                            // (2) Recommencer ce dossier : toujours visible, inactif
                            // tant qu'aucune image de ce dossier n'est vue.
                            if ui
                                .add_enabled(
                                    seen > 0,
                                    egui::Button::new(tr(
                                        self.interface.lang,
                                        TrKey::BtnRecommencer,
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
                                    tr(self.interface.lang, TrKey::LabelAucuneImage),
                                    StatusKind::Empty,
                                );
                            } else if total > 0 && seen >= total {
                                status_label(
                                    ui,
                                    &format!(
                                        "{}{seen}/{total}",
                                        tr(self.interface.lang, TrKey::PrefixeEpuise)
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
                        });
                    });
                    ui.add_space(SPACING_XS);
                }
            });
        if let Some(i) = to_remove {
            // Retire le dossier ET invalide folder_infos : refresh() est
            // asynchrone et ne leve ce drapeau que bien plus tard, le cache
            // resterait plus long que la liste pendant plusieurs frames.
            crate::folders::retirer_dossier(
                &mut self.config.folders,
                &mut self.media.folder_images,
                &mut self.media.folder_infos_dirty,
                i,
            );
            crate::profil::synchroniser_actif(&mut self.config);
            self.persist();
            self.refresh();
        }
        if let Some(i) = reset_folder {
            if let Some(images) = self.media.folder_images.get(i) {
                for p in images.clone() {
                    self.media.seen.remove(&p);
                }
                self.media.folder_infos_dirty = true;
            }
            self.persist_state();
            self.refresh();
        }
    }

    /// Affiche le panneau central (titre, dossiers, liste scrollable).
    ///
    /// Parametres supplementaires issus de update() :
    /// - `work_area` : RECT de la zone de travail Windows, calcule une seule fois
    ///   par frame dans update() via `work_area_rect()` et reutilise ici pour le
    ///   calcul de `list_max_h`. Evite un second appel systeme par frame.
    /// - `title_bar_h` : hauteur de la barre de titre en pixels logiques, calculee
    ///   une seule fois dans update() et necessaire au meme calcul de `list_max_h`.
    #[allow(dead_code)]
    pub(crate) fn ui_panneau_central(
        &mut self,
        ctx: &egui::Context,
        _work_area: windows::Win32::Foundation::RECT,
        _title_bar_h: f32,
    ) {
        self.ensure_stitch_textures(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.config.compact {
                // Pas de titre en compact : la barre de titre de la fenetre
                // porte deja le nom du produit (seule la vue etendue garde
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
                    if let Some(tex) = self.interface.stitch_tex.as_ref() {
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
                    let libelle_dossiers = icon_label(
                        Icon::Maximize2,
                        tr(self.interface.lang, TrKey::BtnVueEtendue),
                    );
                    let bouton = egui::Button::new(
                        egui::RichText::new(&libelle_dossiers)
                            .size(FONT_BUTTON)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(ACCENT)
                    .min_size(egui::vec2(w, h_btn))
                    .rounding(egui::Rounding::same(RADIUS));
                    if add_button_centered(ui, w, h_btn, bouton).clicked() {
                        clicked = true;
                    }
                    // Selecteur de langues : meme hauteur que le bouton "Vue
                    // etendue" (h_btn), drapeau seul, pas de centrage bricole.
                    self.ui_selecteur_langue(ui, 40.0, h_btn, egui::vec2(24.0, 16.0));
                });
                if clicked {
                    self.action_basculer_vue(false);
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
                                    // Titre cale optiquement sur l'icone : famille
                                    // "accent" (Bahnschrift, comme les libelles
                                    // Ecran/Theme). C'est l'ENCRE des glyphes
                                    // (`mesh_bounds`) qui doit faire la hauteur de
                                    // l'icone, pas la hauteur de ligne : celle-ci
                                    // inclut ascendante et descendante inutilisees
                                    // et donnerait un titre visuellement trop petit.
                                    const TITRE_BASE: f32 = 44.0;
                                    let couleur = ui.visuals().text_color();
                                    let poser = |ui: &egui::Ui, taille: f32| {
                                        ui.painter().layout_no_wrap(
                                            crate::APP_NAME.to_owned(),
                                            accent_font(taille),
                                            couleur,
                                        )
                                    };
                                    let base = poser(ui, TITRE_BASE);
                                    let espace_texte =
                                        (zone_titre - icon_s - ui.spacing().item_spacing.x)
                                            .max(1.0);
                                    // Hauteur visee = celle de l'icone ; largeur
                                    // bornee pour ne jamais tronquer un nom long.
                                    let taille = (TITRE_BASE * icon_s
                                        / base.mesh_bounds.height().max(1.0))
                                    .min(TITRE_BASE * espace_texte / base.size().x.max(1.0))
                                    .clamp(20.0, 96.0);
                                    let galley = poser(ui, taille);
                                    let total_w =
                                        icon_s + ui.spacing().item_spacing.x + galley.size().x;
                                    ui.add_space(((zone_titre - total_w) / 2.0).max(0.0));
                                    if let Some(tex) = self.interface.stitch_tex.as_ref() {
                                        let icon_tex = egui::load::SizedTexture::new(
                                            tex.app_icon.id(),
                                            egui::vec2(icon_s, icon_s),
                                        );
                                        ui.add(egui::Image::new(icon_tex));
                                    }
                                    // Rangee allouee a icon_s exactement, glyphes
                                    // peints centres dessus : la hauteur de ligne,
                                    // superieure a l'encre, ne doit pas gonfler la
                                    // mise en page (espace mort sous l'en-tete).
                                    let encre = galley.mesh_bounds;
                                    let (rect, _) = ui.allocate_exact_size(
                                        egui::vec2(galley.size().x, icon_s),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().galley(
                                        egui::pos2(rect.min.x, rect.center().y - encre.center().y),
                                        galley,
                                        couleur,
                                    );
                                },
                            );
                        },
                    );
                }

                section_separator(ui);
                self.ui_gestion_dossiers(ui);
            }

            // Capture apres le dernier widget : hauteur du contenu reellement
            // place, mesuree par l'avancee du curseur. PIEGE : min_rect().height()
            // ne convient pas ici car CentralPanel fait expand_to_include_rect
            // (max_rect) et son min_rect couvre donc toujours le panneau entier.
            self.interface.central_used_h = ui.cursor().top() - ui.min_rect().min.y;
        });
    }
}
