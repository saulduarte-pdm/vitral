//! Section de revue detaillee du panneau du bas.
//!
//! Liste ligne par ligne le lot en cours ou le lot precedent : duree, boutons
//! de seek relatif pour les videos en lecture, Ouvrir / Bannir / Corbeille,
//! libelle elide en pixels, et bouton de fermeture. Extrait de `ui_bas.rs`
//! sans changement de comportement : meme ordre d'emission des widgets, memes
//! mutations.

use crate::app_media::EffetBan;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::rotation::review_label;
use crate::{shellops, App, ReviewKind};

use super::prolonger::{etats_ligne_ecran, EtatsLigneEcran};

/// Pose la section de revue dans `ui`, si une revue est ouverte.
///
/// `ecrans_actifs` est calcule UNE FOIS par frame par le parent
/// (`ui_panneau_bas`) et passe par reference : ne jamais le recalculer ici,
/// chaque appel coute un aller-retour COM par ecran.
pub(in crate::ui_bas) fn poser(app: &mut App, ui: &mut egui::Ui, ecrans_actifs: &[usize]) {
    if app.review_state.review.is_none() {
        return;
    }
    // Echap ferme la revue, comme le bouton du bas. Garde sur `capturing` :
    // pendant une capture de raccourci, Echap ANNULE la capture (voir
    // hotkeys::issue_frappe) et ne doit pas etre consomme ici. Les deux
    // surfaces ne coexistent pas aujourd'hui (la page Parametres remplace le
    // panneau du bas), la garde protege ce lot d'une evolution future.
    // `saisie_intervalle` consomme Echap comme `capturing` : la revue est posee
    // AVANT le pied, donc `key_pressed` ici verrait la touche avant le widget.
    if app.interface.capturing.is_none()
        && !app.interface.saisie_intervalle
        && ui.input(|i| i.key_pressed(egui::Key::Escape))
    {
        app.fermer_revue();
        return;
    }
    {
        let Some(kind) = app.review_state.review else {
            return;
        };
        let batch = match kind {
            ReviewKind::Current => app.media.current_batch.clone(),
            ReviewKind::Previous => app.media.previous_batch.clone(),
        };
        // Chemins video en cours de lecture -> etats des quatre boutons de
        // seek, collecte avant la boucle pour eviter un conflit d'emprunt
        // avec &mut self dans le closure egui. Le seek est applique apres la
        // boucle. `etats_ligne_ecran` est la MEME fonction que celle des
        // puits : le grisage de -10 / -1 / +1 / +10 est identique des deux
        // cotes par construction, pas par recopie de la regle.
        let video_seek_ok: std::collections::HashMap<std::path::PathBuf, EtatsLigneEcran> = app
            .media
            .videos
            .iter()
            .map(|v| {
                let etats = etats_ligne_ecran(true, Some((v.position_secs(), v.duration_secs())));
                (v.path.clone(), etats)
            })
            .collect();
        section_separator(ui);
        ui.label(match kind {
            ReviewKind::Current => tr(app.interface.lang, TrKey::TitreImagesEnCours),
            ReviewKind::Previous => tr(app.interface.lang, TrKey::TitreImagesPrecedentes),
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
                let dims = app
                    .review_state
                    .review_dims
                    .get(i)
                    .cloned()
                    .unwrap_or_default();
                // Duree du media, servie par le cache par chemin.
                let dur = app.review_duration(path);
                // Ligne video en lecture : deux boutons de seek en plus.
                let seek_ok = if kind == ReviewKind::Current && !is_black {
                    video_seek_ok.get(path).copied()
                } else {
                    None
                };
                ui.horizontal(|ui| {
                    let line = review_label(i, path, &app.config.folders, app.interface.lang);
                    // Layout droite-a-gauche : le cluster ACTIONS (min 204)
                    // est ancre a droite, puis seeks / duree, le libelle
                    // prend la largeur restante et s'elide en pixels.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !is_black {
                            let banni = app.config.banned.iter().any(|p| p == path);
                            let lbl_ouvrir = tr(app.interface.lang, TrKey::BtnOuvrir);
                            let lbl_ban = if banni {
                                tr(app.interface.lang, TrKey::BtnDebannir)
                            } else {
                                tr(app.interface.lang, TrKey::BtnBannir)
                            };
                            let lbl_corbeille = tr(app.interface.lang, TrKey::BtnCorbeille);
                            let mesure = |t: &str| {
                                ui.fonts(|f| {
                                    f.layout_no_wrap(
                                        t.to_owned(),
                                        egui::TextStyle::Body.resolve(ui.style()),
                                        egui::Color32::PLACEHOLDER,
                                    )
                                    .size()
                                    .x
                                })
                            };
                            let needed = mesure(lbl_ouvrir)
                                + mesure(lbl_ban)
                                + mesure(lbl_corbeille)
                                + ui.spacing().item_spacing.x * 2.0
                                + ui.spacing().button_padding.x * 6.0
                                + 24.0;
                            let h = ui.spacing().interact_size.y;
                            ui.allocate_ui_with_layout(
                                egui::vec2(largeur_cluster_actions(needed), h),
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let pal = palette_ui(ui);
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(icon_label(
                                                    Icon::Trash2,
                                                    lbl_corbeille,
                                                ))
                                                .color(encre_corbeille(&pal)),
                                            )
                                            .small(),
                                        )
                                        .clicked()
                                    {
                                        app.recycle(path.clone(), i, kind);
                                    }
                                    if banni {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new(lbl_ban)
                                                        .color(encre_bannir(&pal)),
                                                )
                                                .small(),
                                            )
                                            .clicked()
                                        {
                                            app.debannir(path);
                                        }
                                    } else if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(icon_label(Icon::Ban, lbl_ban))
                                                    .color(encre_bannir(&pal)),
                                            )
                                            .small(),
                                        )
                                        .clicked()
                                    {
                                        let effet = if kind == ReviewKind::Current {
                                            EffetBan::Remplacer
                                        } else {
                                            EffetBan::Laisser
                                        };
                                        app.ban(path.clone(), i, effet);
                                    }
                                    if ui.small_button(lbl_ouvrir).clicked() {
                                        shellops::open_in_viewer(path);
                                    }
                                },
                            );
                            // Boutons de seek relatif : uniquement pour les
                            // videos du lot en cours effectivement en lecture.
                            // Layout droite-a-gauche : emis dans l'ordre +10,
                            // +1, -1, -10 pour s'AFFICHER -10, -1, +1, +10,
                            // exactement comme le groupe de seek d'un puits.
                            if let Some(etats) = seek_ok {
                                if ui
                                    .add_enabled(
                                        etats.plus10,
                                        egui::Button::new(tr(
                                            app.interface.lang,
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
                                        etats.plus1,
                                        egui::Button::new(tr(
                                            app.interface.lang,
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
                                        etats.moins1,
                                        egui::Button::new(tr(
                                            app.interface.lang,
                                            TrKey::LabelMoins1m,
                                        ))
                                        .small(),
                                    )
                                    .clicked()
                                {
                                    seek_pending = Some((path.clone(), -60));
                                }
                                if ui
                                    .add_enabled(
                                        etats.moins10,
                                        egui::Button::new(tr(
                                            app.interface.lang,
                                            TrKey::LabelMoins10m,
                                        ))
                                        .small(),
                                    )
                                    .clicked()
                                {
                                    seek_pending = Some((path.clone(), -600));
                                }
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
                        if let Some(inner) = ui.ctx().input(|i| i.viewport().inner_rect) {
                            let needed =
                                (inner.width() - ui.available_width() + full_w + REVIEW_SLACK_W)
                                    .ceil();
                            app.review_state.review_needed_w =
                                Some(app.review_state.review_needed_w.unwrap_or(0.0).max(needed));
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
                    });
                });
            }
        });
        // Appliquer le seek en dehors de la boucle et du closure egui.
        if let Some((seek_path, secs)) = seek_pending {
            if let Some(session) = app.media.videos.iter().find(|v| v.path == seek_path) {
                session.seek(secs);
            }
        }
        if ui
            .button(icon_label(
                Icon::X,
                tr(app.interface.lang, TrKey::BtnFermerRevue),
            ))
            .clicked()
        {
            app.fermer_revue();
        }
    }
}
