//! Vue compacte 480 : console de régie calquée sur les maquettes HTML
//! (bande statut, transport Arrêter+◀◀+pause+▶▶+Écran noir, puits M1/M2, pied
//! INTERVALLE ± / Vue étendue / engrenage). La bande transport est aussi
//! posée au pied de l'étendu. Hors compact : historique, langue, dossiers.

use crate::config::MIN_INTERVAL_SECS;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::profil;
use crate::scanner;
use crate::App;

use super::prolonger::{etats_ligne_ecran, EtatsLigneEcran};

/// Carres transport : 44 px (maquette). L'ancienne valeur, 36, serrait ◀◀.
const CARRE_W: f32 = TRANSPORT_CARRE_W;
/// Bouton « Écran noir » (libellé explicite, plus large que le NOIR maquette).
const NOIR_W: f32 = 108.0;
/// Ecart entre pieces d'une bande (maquette : gap 6).
const GUTTER: f32 = 6.0;
/// Hauteur unique du pied : Intervalle, ± et Vue etendue partagent cette
/// mediane (maquette : bandeau de pied a 26 px).
const PIED_H: f32 = 26.0;
/// Cote des boutons ± de l'intervalle (maquette : 20 x 20).
const PLUSMOINS_S: f32 = 20.0;
/// Largeur du slot « M1 / M2 » d'un puits d'ecran (maquette : 20 px).
const PUITS_ECRAN_W: f32 = 22.0;
/// Largeur du slot chronometre d'un puits d'ecran (maquette : 52 px).
const PUITS_CHRONO_W: f32 = 52.0;

pub(in crate::ui_bas) fn poser(
    app: &mut App,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    ecrans_actifs: &[usize],
) {
    // Padding global 12 px : les carres 36/56 debordent et coupent Écran noir.
    ui.spacing_mut().button_padding = egui::vec2(4.0, 4.0);
    ui.spacing_mut().item_spacing.x = GUTTER;
    bande_statut(app, ui);
    ui.add_space(SPACING_XS);
    bande_transport(app, ui, ctx);
    ui.add_space(SPACING_XS);
    puits_ecrans(app, ui, ecrans_actifs);
    ui.add_space(SPACING_XS);
    bande_pied(app, ui);
}

/// Maquette : Démarrer = surface + filet ; Arrêter = oxide_dim + LED (oxide).
fn cta_transport(
    running: bool,
    pal: Palette,
    fill_repos: egui::Color32,
) -> (egui::Color32, egui::Color32, egui::Color32) {
    if running {
        (pal.oxide_dim, pal.oxide, pal.oxide_label())
    } else {
        (fill_repos, pal.hairline, pal.ink)
    }
}

fn bande_statut(app: &mut App, ui: &mut egui::Ui) {
    let running = app.rotation.running;
    let en_pause = app.rotation.pause_reste.is_some();
    let (cle_statut, led_on) = if !running {
        (TrKey::LabelArrete, false)
    } else if en_pause {
        (TrKey::LabelEnPause, true)
    } else {
        (TrKey::LabelEnLecture, true)
    };
    let n_dossiers = app.media.folder_infos.len();
    let vues: usize = app.media.folder_infos.iter().map(|f| f.vues).sum();
    let total: usize = app.media.folder_infos.iter().map(|f| f.total).sum();
    let lang = app.interface.lang;
    let comptes = format!(
        "{n_dossiers} {} · {vues}/{total}",
        tr(lang, TrKey::LabelDossiers)
    );
    let profil_libelle = app
        .config
        .profils
        .iter()
        .find(|p| p.nom == app.config.profil_actif)
        .map(|p| profil::libelle(p, lang))
        .unwrap_or_else(|| app.config.profil_actif.clone());

    bande(ui, |ui| {
        ui.horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            temoin(ui, led_on);
            libelle_capitale(ui, tr(lang, cle_statut), ui.visuals().text_color());
            ui.label(
                egui::RichText::new(comptes)
                    .size(FONT_MONO_SMALL)
                    .color(ui.visuals().weak_text_color())
                    .monospace(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.allocate_ui(egui::vec2(96.0, ui.spacing().interact_size.y), |ui| {
                    label_elide_px(ui, &profil_libelle, &profil_libelle);
                });
                libelle_capitale(
                    ui,
                    tr(lang, TrKey::LabelProfil),
                    ui.visuals().weak_text_color(),
                );
            });
        });
    });
}

pub(in crate::ui_bas) fn bande_transport(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    let running = app.rotation.running;
    let en_pause = app.rotation.pause_reste.is_some();
    let lang = app.interface.lang;
    let bascule_active = app.bascule_disponible();

    bande(ui, |ui| {
        ui.spacing_mut().item_spacing.x = GUTTER;
        ui.horizontal(|ui| {
            // Droite d'abord : écran noir et les carres ont leur slot, Arrêter
            // prend le reste. Calculer Arrêter avant la bande ignorait
            // les 16 px de marge et coupait le libellé.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let noir = egui::Button::new(
                    egui::RichText::new(tr(lang, TrKey::LabelNoir))
                        .size(FONT_MONO_MICRO)
                        .strong()
                        .monospace()
                        .extra_letter_spacing(MONO_TRACKING),
                )
                .min_size(egui::vec2(NOIR_W, TRANSPORT_H))
                .rounding(egui::Rounding::same(RADIUS));
                if bouton_slot(ui, NOIR_W, TRANSPORT_H, noir)
                    .on_hover_text(tr(lang, TrKey::BtnEcranNoir))
                    .clicked()
                {
                    app.rotation.running = false;
                    app.blacken_all_screens();
                }
                if bouton_slot(
                    ui,
                    CARRE_W,
                    TRANSPORT_H,
                    egui::Button::new("▶▶").min_size(egui::vec2(CARRE_W, TRANSPORT_H)),
                )
                .clicked()
                {
                    app.action_next();
                }
                let pause_txt = if en_pause { "▶" } else { "❙❙" };
                ui.add_enabled_ui(running, |ui| {
                    if bouton_slot(
                        ui,
                        CARRE_W,
                        TRANSPORT_H,
                        egui::Button::new(pause_txt).min_size(egui::vec2(CARRE_W, TRANSPORT_H)),
                    )
                    .clicked()
                    {
                        app.basculer_pause();
                    }
                });
                if bouton_slot(
                    ui,
                    CARRE_W,
                    TRANSPORT_H,
                    egui::Button::new("◀◀").min_size(egui::vec2(CARRE_W, TRANSPORT_H)),
                )
                .clicked()
                {
                    app.action_previous();
                }

                let w_cta = ui.available_width().max(72.0);
                let pal = palette_ui(ui);
                let fill_repos = ui.visuals().widgets.inactive.bg_fill;
                let (fill, stroke, fg) = cta_transport(running, pal, fill_repos);
                let glyphe = if running {
                    "●".to_owned()
                } else {
                    char::from(Icon::Play).to_string()
                };
                let texte = if running {
                    tr(lang, TrKey::BtnArreter)
                } else {
                    tr(lang, TrKey::BtnDemarrer)
                };
                let cta = egui::RichText::new(format!("{glyphe}  {texte}"))
                    .color(fg)
                    .size(FONT_BUTTON);
                let bouton_cta = egui::Button::new(cta)
                    .fill(fill)
                    .stroke(egui::Stroke::new(1.0, stroke))
                    .min_size(egui::vec2(w_cta, TRANSPORT_H))
                    .rounding(egui::Rounding::same(RADIUS));
                if bouton_slot(ui, w_cta, TRANSPORT_H, bouton_cta).clicked() && bascule_active {
                    app.rotation.running = !app.rotation.running;
                    crate::diag::log(&format!(
                        "running={} cause=bouton demarrer/arreter",
                        app.rotation.running
                    ));
                    app.rotation.pending_bascule = Some(app.rotation.running);
                    app.rotation.pending_frames = 0;
                    ctx.request_repaint();
                }
            });
        });
    });
}

pub(in crate::ui_bas) fn puits_ecrans(app: &mut App, ui: &mut egui::Ui, ecrans_actifs: &[usize]) {
    if ecrans_actifs.is_empty() {
        return;
    }
    let courants = app.media.current_batch.clone();
    let lang = app.interface.lang;
    let unite = tr(lang, TrKey::LabelUniteMinutes);

    for &i in ecrans_actifs {
        let fond = courants.get(i).filter(|p| !p.as_os_str().is_empty());
        let a_un_fond = fond.is_some();
        let est_vid = fond.is_some_and(|p| scanner::is_video(p));
        let video = app
            .media
            .videos
            .iter()
            .find(|v| v.screen == i)
            .map(|v| (v.position_secs(), v.duration_secs()));
        let e = etats_ligne_ecran(a_un_fond, video);
        let chrono = video
            .map(|(pos, _)| format_mmss(pos))
            .unwrap_or_else(|| "00:00".to_string());
        let duree_totale = if est_vid {
            video
                .and_then(|(_, d)| d)
                .map(format_mmss)
                .unwrap_or_else(|| "—".to_string())
        } else {
            "—".to_string()
        };
        let deja_favori = fond.is_some_and(|p| crate::favoris::est_favori(&app.state.favoris, p));
        let deja_banni = fond.is_some_and(|p| app.config.banned.contains(p));
        let tip_fav = if deja_favori {
            tr(lang, TrKey::TrayActionFavoriRetirer)
        } else {
            tr(lang, TrKey::TrayActionFavoriAjouter)
        };
        let tip_ban = if deja_banni {
            tr(lang, TrKey::BtnDebannir)
        } else {
            tr(lang, TrKey::BtnBannir)
        };
        let badge = if est_vid {
            tr(lang, TrKey::LabelVid)
        } else {
            tr(lang, TrKey::LabelImg)
        };

        bande(ui, |ui| {
            ui.horizontal(|ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                ui.add_sized(
                    [PUITS_ECRAN_W, TRANSPORT_H],
                    egui::Label::new(
                        egui::RichText::new(format!("M{}", i + 1))
                            .size(FONT_MONO_MICRO)
                            .strong()
                            .monospace()
                            .color(ui.visuals().weak_text_color()),
                    ),
                );
                ui.add_sized(
                    [PUITS_CHRONO_W, TRANSPORT_H],
                    egui::Label::new(egui::RichText::new(chrono).size(FONT_CHRONO).monospace()),
                );
                badge_type(ui, badge, est_vid);
                ui.add_sized(
                    [PUITS_CHRONO_W, TRANSPORT_H],
                    egui::Label::new(
                        egui::RichText::new(duree_totale)
                            .size(FONT_CHRONO)
                            .monospace()
                            .color(ui.visuals().weak_text_color()),
                    ),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    groupe_seek(ui, app, i, e, unite);
                    ui.add_enabled_ui(e.ban, |ui| {
                        if glyphe_teinte(
                            ui,
                            char::from(Icon::Ban).to_string(),
                            COLOR_ERROR,
                            deja_banni,
                        )
                        .on_hover_text(tip_ban)
                        .clicked()
                        {
                            app.basculer_ban_ecran(i);
                        }
                    });
                    ui.add_enabled_ui(e.favori, |ui| {
                        if glyphe_teinte(
                            ui,
                            char::from(Icon::Star).to_string(),
                            FAVORI,
                            deja_favori,
                        )
                        .on_hover_text(tip_fav)
                        .clicked()
                        {
                            app.basculer_favori_ecran(i);
                        }
                    });
                });
            });
        });
        ui.add_space(4.0);
    }
}

fn groupe_seek(ui: &mut egui::Ui, app: &mut App, ecran: usize, e: EtatsLigneEcran, unite: &str) {
    egui::Frame::none()
        .stroke(egui::Stroke::new(
            1.0,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ))
        .rounding(egui::Rounding::same(RADIUS))
        .inner_margin(egui::Margin::same(2.0))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.allocate_ui_with_layout(
                egui::vec2(largeur_groupe_seek(), SEEK_H),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    let l = SEEK_W_LARGE;
                    let p = SEEK_W_PETIT;
                    seek_txt(
                        ui,
                        app,
                        ecran,
                        e.moins10,
                        "-10",
                        -600,
                        unite,
                        SEEK_REWIND,
                        l,
                    );
                    seek_txt(ui, app, ecran, e.moins1, "-1", -60, unite, SEEK_REWIND, p);
                    seek_txt(ui, app, ecran, e.plus1, "+1", 60, unite, SEEK_FORWARD, p);
                    seek_txt(ui, app, ecran, e.plus10, "+10", 600, unite, SEEK_FORWARD, l);
                },
            );
        });
}

/// Largeur du groupe de seek : deux cases larges, deux etroites, plus les
/// trois ecarts de 2 px de la maquette.
fn largeur_groupe_seek() -> f32 {
    2.0 * SEEK_W_LARGE + 2.0 * SEEK_W_PETIT + 6.0
}

#[allow(clippy::too_many_arguments)]
fn seek_txt(
    ui: &mut egui::Ui,
    app: &mut App,
    ecran: usize,
    actif: bool,
    label: &str,
    secs: i64,
    unite: &str,
    encre: egui::Color32,
    w: f32,
) {
    // Pas de add_enabled_ui : le wrapper change la hauteur et casse la ligne.
    let resp = bouton_texte_centre(ui, label, w, SEEK_H, actif, encre)
        .on_hover_text(format!("{label} {unite}"));
    if actif && resp.clicked() {
        app.seek_video_on(ecran, secs);
    }
}

fn bande_pied(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let n = app.config.interval_secs;
    let lbl_int = tr(lang, TrKey::TitreIntervalle);
    let valeur = format!("{n} {}", tr(lang, TrKey::LabelSecondes));
    bande(ui, |ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), PIED_H),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                texte_median(
                    ui,
                    lbl_int,
                    FONT_MONO_MICRO,
                    ui.visuals().weak_text_color(),
                    PIED_H,
                );
                texte_median(
                    ui,
                    &valeur,
                    FONT_MONO_SMALL,
                    ui.visuals().text_color(),
                    PIED_H,
                );
                plus_moins_median(ui, PIED_H, PLUSMOINS_S, false, || bump_interval(app, -1));
                plus_moins_median(ui, PIED_H, PLUSMOINS_S, true, || bump_interval(app, 1));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if bouton_slot(
                        ui,
                        PIED_H,
                        PIED_H,
                        egui::Button::new(char::from(Icon::Settings).to_string()),
                    )
                    .on_hover_text(tr(lang, TrKey::BtnParametres))
                    .clicked()
                    {
                        app.interface.show_settings = true;
                    }
                    let w = ui.available_width().max(80.0);
                    let lib_vue = tr(lang, TrKey::BtnVueEtendue);
                    if bouton_texte_centre(ui, lib_vue, w, PIED_H, true, ui.visuals().text_color())
                        .clicked()
                    {
                        app.action_basculer_vue(false);
                    }
                });
            },
        );
    });
}

fn bump_interval(app: &mut App, delta: i64) {
    let v = (app.config.interval_secs as i64 + delta).max(MIN_INTERVAL_SECS as i64) as u64;
    app.config.interval_secs = v;
    app.rotation.interval_input = v.to_string();
    app.persist();
}

/// Texte des seeks : Y identique pour les 4 cases (pas le centre de chaque
/// galley — « -10 » et « +1 » n'ont pas la meme boite, d'ou le zigzag).
fn bouton_texte_centre(
    ui: &mut egui::Ui,
    label: &str,
    w: f32,
    h: f32,
    actif: bool,
    encre: egui::Color32,
) -> egui::Response {
    let sense = if actif {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    let vis = ui.style().interact(&resp);
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(RADIUS), vis.bg_fill);
    if vis.bg_stroke.width > 0.0 {
        ui.painter()
            .rect_stroke(rect, egui::Rounding::same(RADIUS), vis.bg_stroke);
    }
    let couleur = if actif {
        encre
    } else {
        ui.visuals().weak_text_color()
    };
    let galley = ui.fonts(|f| {
        f.layout_no_wrap(
            label.to_owned(),
            egui::FontId::monospace(FONT_MONO_SMALL),
            couleur,
        )
    });
    let pos = egui::pos2(
        rect.center().x - galley.size().x / 2.0,
        rect.center().y - FONT_MONO_SMALL * 0.5,
    );
    ui.painter().galley(pos, galley, couleur);
    resp
}

/// Libelle du pied, hauteur `h` : meme mediane que Vue etendue.
fn texte_median(ui: &mut egui::Ui, texte: &str, size: f32, couleur: egui::Color32, h: f32) {
    let font = egui::FontId::monospace(size);
    let galley = ui.fonts(|f| f.layout_no_wrap(texte.to_owned(), font, couleur));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(galley.size().x + 4.0, h), egui::Sense::hover());
    let pos = egui::pos2(rect.left() + 2.0, rect.center().y - size * 0.5);
    ui.painter().galley(pos, galley, couleur);
}

fn plus_moins_median(
    ui: &mut egui::Ui,
    rangee_h: f32,
    bouton_s: f32,
    plus: bool,
    mut on_click: impl FnMut(),
) {
    ui.allocate_ui_with_layout(
        egui::vec2(bouton_s, rangee_h),
        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
        |ui| {
            let resp = if plus {
                bouton_plus(ui, bouton_s)
            } else {
                bouton_moins(ui, bouton_s)
            };
            if resp.clicked() {
                on_click();
            }
        },
    );
}

/// Moins dessine (barre), pas le glyphe « − » qui colle au bord haut du bouton.
fn bouton_moins(ui: &mut egui::Ui, s: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(s, s), egui::Sense::click());
    peindre_fond_bouton(ui, rect, &resp);
    let barre = egui::Rect::from_center_size(rect.center(), egui::vec2(9.0, 1.5));
    ui.painter()
        .rect_filled(barre, 0.0, ui.style().interact(&resp).text_color());
    resp
}

fn bouton_plus(ui: &mut egui::Ui, s: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(s, s), egui::Sense::click());
    peindre_fond_bouton(ui, rect, &resp);
    let c = ui.style().interact(&resp).text_color();
    ui.painter().rect_filled(
        egui::Rect::from_center_size(rect.center(), egui::vec2(9.0, 1.5)),
        0.0,
        c,
    );
    ui.painter().rect_filled(
        egui::Rect::from_center_size(rect.center(), egui::vec2(1.5, 9.0)),
        0.0,
        c,
    );
    resp
}

fn peindre_fond_bouton(ui: &egui::Ui, rect: egui::Rect, resp: &egui::Response) {
    let vis = ui.style().interact(resp);
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(RADIUS), vis.bg_fill);
    if vis.bg_stroke.width > 0.0 {
        ui.painter()
            .rect_stroke(rect, egui::Rounding::same(RADIUS), vis.bg_stroke);
    }
}

/// Slot a largeur EXACTE : le Button egui gonfle avec `button_padding` et
/// deborde du parent, ce qui coupait NOIR et +10.
fn bouton_slot(ui: &mut egui::Ui, w: f32, h: f32, bouton: egui::Button<'_>) -> egui::Response {
    let bouton = bouton
        .min_size(egui::vec2(w, h))
        .rounding(egui::Rounding::same(RADIUS));
    ui.allocate_ui(egui::vec2(w, h), |ui| {
        ui.set_min_size(egui::vec2(w, h));
        ui.set_max_size(egui::vec2(w, h));
        ui.add(bouton)
    })
    .inner
}

/// Etoile toujours or, ban toujours rouge. `allume` = deja actif : fond
/// teinte. Clic = fond egui (hover / pressed), pas un changement de glyphe.
pub(in crate::ui_bas) fn glyphe_teinte(
    ui: &mut egui::Ui,
    glyphe: String,
    teinte: egui::Color32,
    allume: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(CHIP_W, CHIP_H), egui::Sense::click());
    let vis = ui.style().interact(&resp);
    let fond = if allume {
        teinte.gamma_multiply(0.22)
    } else {
        vis.bg_fill
    };
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(RADIUS), fond);
    if vis.bg_stroke.width > 0.0 {
        ui.painter()
            .rect_stroke(rect, egui::Rounding::same(RADIUS), vis.bg_stroke);
    }
    let galley =
        ui.fonts(|f| f.layout_no_wrap(glyphe, egui::FontId::proportional(FONT_UI_SMALL), teinte));
    let pos = egui::pos2(
        rect.center().x - galley.size().x / 2.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, teinte);
    resp
}

fn format_mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

#[cfg(test)]
mod tests {
    use super::{
        cta_transport, format_mmss, largeur_groupe_seek, CARRE_W, GUTTER, NOIR_W, PIED_H,
        PLUSMOINS_S,
    };
    use crate::ds::{Palette, COMPACT_W, SEEK_H, SEEK_W_LARGE, SEEK_W_PETIT, TRANSPORT_CARRE_W};

    #[test]
    fn format_mmss_tabulaire() {
        assert_eq!(format_mmss(0), "00:00");
        assert_eq!(format_mmss(72), "01:12");
        assert_eq!(format_mmss(4), "00:04");
    }

    #[test]
    fn transport_tient_dans_le_compact() {
        // 480 − 2×8 (panneau) − 2×8 (bande) = 448 de contenu.
        let interieur = COMPACT_W - 32.0;
        let fixes = CARRE_W * 3.0 + NOIR_W + GUTTER * 4.0;
        assert!(
            fixes + 72.0 <= interieur,
            "fixes={fixes} + CTA min > interieur {interieur}"
        );
    }

    #[test]
    fn seeks_a_la_mesure_maquette() {
        // Maquette : ±10 sur 34 px, ±1 sur 30 px, hauteur 20, ecarts de 2 px.
        assert_eq!(SEEK_W_LARGE, 34.0);
        assert_eq!(SEEK_W_PETIT, 30.0);
        assert_eq!(SEEK_H, 20.0);
        assert_eq!(largeur_groupe_seek(), 34.0 * 2.0 + 30.0 * 2.0 + 6.0);
        assert_eq!(PIED_H, 26.0);
        assert_eq!(PLUSMOINS_S, 20.0);
        const { assert!(PLUSMOINS_S < PIED_H) };
    }

    #[test]
    fn carres_transport_a_la_mesure_maquette() {
        assert_eq!(CARRE_W, TRANSPORT_CARRE_W);
        assert_eq!(CARRE_W, 44.0);
    }

    #[test]
    fn cta_repos_pas_oxide_cta_lecture_oxide() {
        let pal = Palette::graphite();
        let repos = pal.surface;
        let (fill, stroke, fg) = cta_transport(false, pal, repos);
        assert_eq!(fill, repos);
        assert_eq!(stroke, pal.hairline);
        assert_eq!(fg, pal.ink);
        let (fill, stroke, fg) = cta_transport(true, pal, repos);
        assert_eq!(fill, pal.oxide_dim);
        assert_eq!(stroke, pal.oxide);
        assert_eq!(fg, pal.oxide_label());
    }
}
