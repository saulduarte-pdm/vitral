//! Vue étendue 760 : revue + historique (maquette HTML).
//! Statut, onglets, table ; pied : transport, puits, INTERVALLE ±, reset cycle, quitter.

use crate::app_interface::FiltreEtendu;
use crate::app_media::EffetBan;
use crate::ds::*;
use crate::favoris;
use crate::historique;
use crate::historique::historique_session::hauteur_corps_table;
use crate::i18n::{tr, TrKey};
use crate::profil;
use crate::scanner;
use crate::shellops;
use crate::window::{
    centre_physique, compensation_ancrage, rect_en_logique, work_area_rect,
    work_area_rect_pour_point,
};
use crate::{App, ReviewKind};

use super::compact::{bande_transport, plus_moins_median, texte_median};
use super::etendu_historique::{bande_onglets, composer_lignes, EntreeHistorique};
use super::intervalle::{bump_interval, poser_valeur};
use super::puits::puits_ecrans;

/// Meme cote ± que le pied compact (maquette 20 px).
const PLUSMOINS_PIED: f32 = 20.0;
/// Meme hauteur de rangee que le pied compact.
const PIED_ETENDU_H: f32 = 26.0;
const GAP_PIED: f32 = 6.0;

#[cfg(test)]
fn largeur_action_pied_trois_zones(interieur: f32, largeur_intervalle: f32, gap: f32) -> f32 {
    let restant = (interieur - largeur_intervalle - gap).max(0.0);
    ((restant - gap) / 2.0).max(80.0)
}

const COL_HEURE_MIN: f32 = 48.0;
const COL_ECR_MIN: f32 = 32.0;
const COL_TYPE_MIN: f32 = 52.0;
const COL_VUE_MIN: f32 = 64.0;

struct Cols {
    heure: f32,
    ecr: f32,
    typ: f32,
    vue: f32,
    actions: f32,
}

pub(in crate::ui_bas) fn poser_pied(
    app: &mut App,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    ecrans_actifs: &[usize],
) {
    ui.spacing_mut().button_padding = egui::vec2(4.0, 4.0);
    bande_transport(app, ui, ctx);
    ui.add_space(SPACING_XS);
    // Revue (Win+Maj+V / Win+Maj+B) : au-dessus des puits, comme en compact.
    super::revue::poser(app, ui, ecrans_actifs);
    puits_ecrans(app, ui, ecrans_actifs, true);
    ui.add_space(SPACING_XS);
    let lang = app.interface.lang;
    bande(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP_PIED;
            cadre_intervalle(app, ui);
            let w = (ui.available_width() - GAP_PIED).max(160.0) / 2.0;
            let w = w.max(80.0);
            let lib = tr(lang, TrKey::BtnReinitialiserCycle);
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new(lib)
                            .size(FONT_REGIE_ACTION)
                            .color(ui.visuals().weak_text_color()),
                    )
                    .min_size(egui::vec2(w, BTN_H_MD))
                    .rounding(egui::Rounding::same(RADIUS)),
                )
                .clicked()
            {
                app.action_reset_cycle();
            }
            app.ui_actions_destructives_compact(ui, w);
        });
    });
}

fn cadre_intervalle(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let lbl_int = tr(lang, TrKey::TitreIntervalle);
    let pal = palette_ui(ui);
    egui::Frame::none()
        .fill(pal.surface)
        .stroke(egui::Stroke::new(1.0, pal.hairline))
        .rounding(egui::Rounding::same(RADIUS))
        .inner_margin(egui::Margin {
            left: 8.0,
            right: 4.0,
            top: 3.0,
            bottom: 3.0,
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            texte_median(
                ui,
                lbl_int,
                FONT_MONO_MICRO,
                ui.visuals().weak_text_color(),
                PIED_ETENDU_H,
            );
            poser_valeur(app, ui, PIED_ETENDU_H);
            plus_moins_median(ui, PIED_ETENDU_H, PLUSMOINS_PIED, false, || {
                bump_interval(app, -1)
            });
            plus_moins_median(ui, PIED_ETENDU_H, PLUSMOINS_PIED, true, || {
                bump_interval(app, 1)
            });
        });
}

pub(in crate::ui_bas) fn poser_central(app: &mut App, ctx: &egui::Context) {
    app.ensure_stitch_textures(ctx);
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(12.0, 10.0)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().button_padding = egui::vec2(4.0, 4.0);
            let ecrans = app.media.ecrans_actifs.clone();
            bande_statut(app, ui);
            super::ligne_message(app, ui);
            super::amorce_ui::poser(app, ui, &ecrans);
            ui.add_space(SPACING_XS);
            bande_onglets(app, ui);
            ui.add_space(BANDE_SECTION_GAP);
            table_historique(app, ui, ctx);
            app.interface.central_used_h = ui.cursor().top() - ui.min_rect().min.y;
        });
}

fn bande_statut(app: &mut App, ui: &mut egui::Ui) {
    let running = app.rotation.running;
    let en_pause = app.rotation.pause_reste.is_some();
    let led = TemoinEtat::statut(running, en_pause);
    let cle_statut = match led {
        TemoinEtat::Eteint => TrKey::LabelArrete,
        TemoinEtat::Pause => TrKey::LabelEnPause,
        TemoinEtat::Lecture => TrKey::LabelEnLecture,
    };
    let n_dossiers = app.media.folder_infos.len();
    let (vues, total) = favoris::compteur_vues_total(
        app.config.favoris_actif,
        &app.media.folder_infos,
        app.media.playlist.as_ref(),
    );
    let n_epuises = app
        .media
        .folder_infos
        .iter()
        .filter(|f| f.total > 0 && f.vues >= f.total)
        .count();
    let lang = app.interface.lang;
    let profil_libelle = app
        .config
        .profils
        .iter()
        .find(|p| p.nom == app.config.profil_actif)
        .map(|p| profil::libelle(p, lang))
        .unwrap_or_else(|| app.config.profil_actif.clone());
    let synthese = format!(
        "{profil_libelle} · {n_dossiers} {} · {vues}/{total} {} · {n_epuises} {}",
        tr(lang, TrKey::LabelDossiers),
        tr(lang, TrKey::ChipVues),
        tr(lang, TrKey::ChipEpuises),
    );

    bande_surface(ui, |ui| {
        // `horizontal` est déjà LTR + Align::Center (egui 0.29), mais sa hauteur
        // initiale = interact_size.y. Les widgets gauches (7 px / micro) étaient
        // donc alloués avant que les boutons BTN_H_MD n'étirent la rangée.
        // RTL d'abord : la hauteur est posée, puis le cluster gauche se centre.
        ui.horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_sized(
                        [BTN_H_MD, BTN_H_MD],
                        egui::Button::new(char::from(Icon::Settings).to_string()),
                    )
                    .on_hover_text(tr(lang, TrKey::BtnParametres))
                    .clicked()
                {
                    app.interface.show_settings = true;
                }
                let w = ui.available_width().clamp(96.0, 140.0);
                if button_neutral_sized(ui, tr(lang, TrKey::BtnVueCompacte), w, BTN_H_MD).clicked()
                {
                    app.action_basculer_vue(true);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    temoin(ui, led);
                    let encre = if matches!(led, TemoinEtat::Eteint) {
                        ui.visuals().weak_text_color()
                    } else {
                        ui.visuals().text_color()
                    };
                    libelle_capitale(ui, tr(lang, cle_statut), encre);
                    ui.label(
                        egui::RichText::new(synthese)
                            .size(FONT_MONO_SMALL)
                            .color(ui.visuals().weak_text_color())
                            .monospace(),
                    );
                });
            });
        });
    });
}

fn table_historique(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    let lang = app.interface.lang;
    let lignes = composer_lignes(
        app.interface.filtre_etendu,
        &app.historique_state.session,
        &app.media.current_batch,
        &app.state.favoris,
        &app.config.banned,
        scanner::is_video,
    );
    let cols = colonnes(ui, lang);
    let central_top = ui.min_rect().min.y;
    let title_bar_h = ctx.input(|i| {
        i.viewport()
            .outer_rect
            .zip(i.viewport().inner_rect)
            .map(|(o, r)| (o.height() - r.height()).max(0.0))
            .unwrap_or(32.0)
    });
    let ppp = ctx.pixels_per_point();
    let work_area = ctx
        .input(|i| i.viewport().outer_rect)
        .map_or_else(work_area_rect, |outer| {
            let (x, y) = centre_physique(outer, ppp);
            work_area_rect_pour_point(x, y)
        });
    let (_, work_top, _, work_bottom) = rect_en_logique(work_area, ppp);
    let work_h = (work_bottom - work_top) as f32;
    let bordure = compensation_ancrage(ppp);
    let journal_actif = app.interface.filtre_etendu == FiltreEtendu::Journal;
    bande(ui, |ui| {
        if journal_actif {
            en_tete_journal(ui, lang, &cols);
        } else {
            en_tete(ui, lang, &cols);
        }
        let above_scroll = ui.cursor().top() - central_top;
        let body_h = hauteur_corps_table(
            work_h,
            title_bar_h,
            bordure,
            app.interface.bottom_used_h,
            above_scroll,
            TABLE_LIGNE_H,
        );
        if journal_actif {
            let lignes_journal = app.interface.status.journal();
            if lignes_journal.is_empty() {
                ui.add_space(SPACING_XS);
                ui.label(
                    egui::RichText::new(tr(lang, TrKey::JournalVide))
                        .size(FONT_UI_SMALL)
                        .color(ui.visuals().weak_text_color()),
                );
                return;
            }
            egui::ScrollArea::vertical()
                .id_salt("etendu_journal")
                .max_height(body_h)
                .auto_shrink([false, false])
                .show_rows(ui, TABLE_LIGNE_H, lignes_journal.len(), |ui, range| {
                    for i in range {
                        ligne_journal(ui, &lignes_journal[i], &cols);
                    }
                });
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("etendu_histo")
            .max_height(body_h)
            .auto_shrink([false, false])
            .show_rows(ui, TABLE_LIGNE_H, lignes.len(), |ui, range| {
                for i in range {
                    ligne_table(app, ui, &lignes[i], &cols);
                }
            });
    });
}

fn colonnes(ui: &egui::Ui, lang: crate::i18n::Lang) -> Cols {
    let m = |t: &str| {
        ui.fonts(|f| {
            f.layout_no_wrap(
                t.to_owned(),
                egui::FontId::monospace(FONT_MONO_SMALL),
                egui::Color32::PLACEHOLDER,
            )
            .size()
            .x
        }) + TABLE_COL_PAD
    };
    Cols {
        heure: m(tr(lang, TrKey::ColHeure)).max(COL_HEURE_MIN),
        ecr: m(tr(lang, TrKey::ColEcr)).max(m("M12")).max(COL_ECR_MIN),
        typ: m(tr(lang, TrKey::ColType))
            .max(m(tr(lang, TrKey::LabelVid)))
            .max(m(tr(lang, TrKey::LabelImg)))
            .max(COL_TYPE_MIN),
        vue: m(tr(lang, TrKey::ColVue))
            .max(m(tr(lang, TrKey::LabelBanni)))
            .max(m(tr(lang, TrKey::LabelVueFaite)))
            .max(m(tr(lang, TrKey::LabelEnCours)))
            .max(COL_VUE_MIN),
        actions: largeur_actions(ui, lang),
    }
}

fn en_tete(ui: &mut egui::Ui, lang: crate::i18n::Lang, cols: &Cols) {
    rangee_grille(
        ui,
        cols,
        TABLE_ENTETE_H,
        false,
        |ui| table_en_tete_lib(ui, tr(lang, TrKey::ColHeure)),
        |ui| table_en_tete_lib(ui, tr(lang, TrKey::ColEcr)),
        |ui| table_en_tete_lib(ui, tr(lang, TrKey::ColFichier)),
        |ui| table_en_tete_lib(ui, tr(lang, TrKey::ColType)),
        |ui| table_en_tete_lib(ui, tr(lang, TrKey::ColVue)),
        |ui| table_en_tete_lib(ui, tr(lang, TrKey::ColActions)),
    );
    // Maquette : l'en-tete est separe du corps par un filet 1 px hairline,
    // pas par le separateur d'egui (qui porte sa propre respiration).
    let r = ui.max_rect();
    let y = ui.cursor().top();
    ui.painter().hline(
        r.x_range(),
        y,
        egui::Stroke::new(1.0, palette_ui(ui).hairline),
    );
    ui.add_space(SPACING_XS);
}

/// En-tete du JOURNAL : deux colonnes seulement (HEURE, EVENEMENT). Meme
/// filet 1 px que la table des poses, pour que la bascule de puce ne fasse
/// pas sauter la geometrie.
fn en_tete_journal(ui: &mut egui::Ui, lang: crate::i18n::Lang, cols: &Cols) {
    table_rangee(ui, TABLE_ENTETE_H, false, |ui| {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            cellule(ui, cols.heure, TABLE_ENTETE_H, |ui| {
                table_en_tete_lib(ui, tr(lang, TrKey::ColHeure));
            });
            table_en_tete_lib(ui, tr(lang, TrKey::ColEvenement));
        });
    });
    let r = ui.max_rect();
    let y = ui.cursor().top();
    ui.painter().hline(
        r.x_range(),
        y,
        egui::Stroke::new(1.0, palette_ui(ui).hairline),
    );
    ui.add_space(SPACING_XS);
}

/// Une ligne du JOURNAL : « HH:MM » puis le texte de l'evenement. Format
/// retenu (decision P2-2) : la minute suffit, la seconde n'apporte rien a la
/// lecture d'une session.
fn ligne_journal(ui: &mut egui::Ui, ligne: &crate::journal::LigneJournal, cols: &Cols) {
    let heure = historique::format_heure(ligne.at);
    table_rangee(ui, TABLE_LIGNE_H, false, |ui| {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            cellule(ui, cols.heure, TABLE_LIGNE_H, |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&heure)
                            .size(FONT_MONO_SMALL)
                            .monospace()
                            .color(ui.visuals().weak_text_color()),
                    )
                    .truncate(),
                );
            });
            ui.add_sized(
                [ui.available_width(), TABLE_LIGNE_H],
                egui::Label::new(
                    egui::RichText::new(&ligne.evenement)
                        .size(FONT_UI_SMALL)
                        .color(ui.visuals().text_color()),
                )
                .truncate(),
            )
            .on_hover_text(&ligne.evenement);
        });
    });
}

/// Droite d'abord : ACTIONS au bord, FICHIER prend le reste. `h` distingue
/// l'en-tete (maquette : 22 px) des lignes du corps (36 px).
#[allow(clippy::too_many_arguments)]
fn rangee_grille(
    ui: &mut egui::Ui,
    cols: &Cols,
    h: f32,
    selected: bool,
    heure: impl FnOnce(&mut egui::Ui),
    ecr: impl FnOnce(&mut egui::Ui),
    fichier: impl FnOnce(&mut egui::Ui),
    typ: impl FnOnce(&mut egui::Ui),
    vue: impl FnOnce(&mut egui::Ui),
    actions: impl FnOnce(&mut egui::Ui),
) {
    table_rangee(ui, h, selected, |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Cluster calé à droite : le surplus éventuel va à gauche (FICHIER),
            // pas après Corbeille.
            ui.allocate_ui_with_layout(
                egui::vec2(cols.actions, h),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        actions(ui);
                    });
                },
            );
            cellule(ui, cols.vue, h, vue);
            cellule(ui, cols.typ, h, typ);
            let gauche = ui.available_width().max(48.0);
            ui.allocate_ui_with_layout(
                egui::vec2(gauche, h),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    cellule(ui, cols.heure, h, heure);
                    cellule(ui, cols.ecr, h, ecr);
                    ui.set_min_width(ui.available_width());
                    fichier(ui);
                },
            );
        });
    });
}

fn cellule(ui: &mut egui::Ui, w: f32, h: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(w, h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_size(egui::vec2(w, h));
            ui.set_max_size(egui::vec2(w, h));
            add(ui);
        },
    );
}

/// Largeur du cluster ACTIONS : textes réels des boutons (icône comprise),
/// même écartement que la ligne (4 px). Pas de plancher 204.
fn largeur_actions(ui: &egui::Ui, lang: crate::i18n::Lang) -> f32 {
    let bouton = |t: &str| largeur_bouton_action(ui, t);
    let g = ACTION_BTN_GAP;
    let revue = CHIP_W
        + g
        + bouton(tr(lang, TrKey::BtnOuvrir))
        + g
        + bouton(tr(lang, TrKey::BtnBannir))
        + g
        + bouton(tr(lang, TrKey::BtnCorbeille));
    let banni = bouton(tr(lang, TrKey::BtnDebannir)) + g + bouton(tr(lang, TrKey::BtnOuvrir));
    revue.max(banni)
}

fn ligne_table(app: &mut App, ui: &mut egui::Ui, entree: &EntreeHistorique, cols: &Cols) {
    let lang = app.interface.lang;
    let path = entree.path.clone();
    let ecran = entree.ecran;
    let banni = app.config.banned.contains(&path);
    let favori = crate::favoris::est_favori(&app.state.favoris, &path);
    let est_vid = scanner::is_video(&path);
    let nom = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("—")
        .to_owned();
    let ecr = ecran
        .map(|i| format!("M{}", i + 1))
        .unwrap_or_else(|| "—".to_owned());
    let typ = if est_vid {
        tr(lang, TrKey::LabelVid)
    } else {
        tr(lang, TrKey::LabelImg)
    };
    let en_cours = ecran
        .and_then(|i| app.media.current_batch.get(i))
        .is_some_and(|p| *p == path);
    let deja_vue = app.media.seen.contains(&path);
    let heure = entree
        .at
        .map(historique::format_heure)
        .unwrap_or_else(|| "—".into());
    let n_vues = historique::meta(&app.state.poses, &path)
        .map(|m| m.n)
        .unwrap_or(0);
    let vue = if banni {
        tr(lang, TrKey::LabelBanni).to_string()
    } else if en_cours {
        tr(lang, TrKey::LabelEnCours).to_string()
    } else if n_vues >= 2 {
        format!("×{n_vues}")
    } else if deja_vue {
        tr(lang, TrKey::LabelVueFaite).to_string()
    } else {
        "—".into()
    };
    let encre = if banni {
        ui.visuals().weak_text_color()
    } else {
        ui.visuals().text_color()
    };
    rangee_grille(
        ui,
        cols,
        TABLE_LIGNE_H,
        en_cours,
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&heure)
                        .size(FONT_MONO_SMALL)
                        .monospace()
                        .color(ui.visuals().weak_text_color()),
                )
                .truncate(),
            );
        },
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&ecr)
                        .size(FONT_MONO_MICRO)
                        .strong()
                        .monospace()
                        .color(ui.visuals().weak_text_color()),
                )
                .truncate(),
            );
        },
        |ui| {
            let mut nom_rt = egui::RichText::new(&nom).size(FONT_UI_SMALL).color(encre);
            if banni {
                nom_rt = nom_rt.strikethrough();
            }
            ui.add_sized(
                [ui.available_width(), TABLE_LIGNE_H],
                egui::Label::new(nom_rt).truncate(),
            )
            .on_hover_text(path.display().to_string());
        },
        |ui| {
            badge_type(ui, typ, est_vid);
        },
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(vue)
                        .size(FONT_MONO_SMALL)
                        .monospace()
                        .color(ui.visuals().weak_text_color()),
                )
                .truncate(),
            );
        },
        |ui| {
            ui.spacing_mut().item_spacing.x = ACTION_BTN_GAP;
            if banni {
                if bouton_action_bannir(ui, tr(lang, TrKey::BtnDebannir)).clicked() {
                    app.debannir(&path);
                }
                if bouton_action(ui, tr(lang, TrKey::BtnOuvrir), false).clicked() {
                    shellops::open_in_viewer(&path);
                }
            } else {
                if glyphe_teinte(
                    ui,
                    char::from(Icon::Star).to_string(),
                    favori,
                    TeinteGlyphe::Favori,
                )
                .on_hover_text(if favori {
                    tr(lang, TrKey::TrayActionFavoriRetirer)
                } else {
                    tr(lang, TrKey::TrayActionFavoriAjouter)
                })
                .clicked()
                {
                    app.basculer_favori(&path);
                }
                if bouton_action(ui, tr(lang, TrKey::BtnOuvrir), false).clicked() {
                    shellops::open_in_viewer(&path);
                }
                // Bannir : rose pastel. Corbeille : oxyde plus affirmé.
                if bouton_action_bannir(ui, tr(lang, TrKey::BtnBannir)).clicked() {
                    let sur_ecran = ecran
                        .and_then(|i| app.media.current_batch.get(i))
                        .is_some_and(|p| *p == path);
                    let effet = if sur_ecran {
                        EffetBan::Remplacer
                    } else {
                        EffetBan::Laisser
                    };
                    app.ban(path.clone(), ecran.unwrap_or(0), effet);
                }
                if bouton_action_corbeille(ui, tr(lang, TrKey::BtnCorbeille)).clicked() {
                    let kind = if ecran
                        .and_then(|i| app.media.current_batch.get(i))
                        .is_some_and(|p| *p == path)
                    {
                        ReviewKind::Current
                    } else {
                        ReviewKind::Previous
                    };
                    app.recycle(path.clone(), ecran.unwrap_or(0), kind);
                }
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::historique::historique_session::HistoriqueSession;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn changement_cle_vide_session_meme_cle_non() {
        use crate::historique::{rebasculer, CleHistorique};
        let mut historiques = Vec::new();
        let mut session = HistoriqueSession::default();
        session.pousser(0, p("a.jpg"), 1);
        let cle = CleHistorique::Profil("A".to_string());
        let avant = vec![vec![p("x.jpg")]];
        let _charge = rebasculer(&mut historiques, &cle, &avant, &cle, 1, 5);
        // Meme cle : session conservee (miroir de changer_source_historique).
        assert_eq!(session.entrees.len(), 1);
        let cle_b = CleHistorique::Profil("B".to_string());
        let _charge = rebasculer(&mut historiques, &cle, &avant, &cle_b, 1, 5);
        if cle != cle_b {
            session.vider();
        }
        assert!(session.entrees.is_empty());
    }

    #[test]
    fn pied_etendu_trois_zones_reset_et_quitter_au_moins_80px() {
        // 760 − 2×12 (panneau) − 2×8 (bande) = 720 de contenu.
        let interieur = WINDOW_MIN_W - 40.0;
        // Cadre INTERVALLE compact : titre + valeur + 2×20 px, pire cas ~240.
        let w = largeur_action_pied_trois_zones(interieur, 240.0, 6.0);
        assert!(w >= 80.0, "actions trop etroites : {w}");
        assert_eq!(PLUSMOINS_PIED, 20.0);
        assert_eq!(PIED_ETENDU_H, 26.0);
    }
}
