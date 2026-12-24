//! Vue compacte 480 : console de régie calquée sur les maquettes HTML
//! (bande statut, transport Arrêter+◀◀+pause+▶▶+Écran noir, puits M1/M2, pied
//! INTERVALLE ± / Vue étendue / engrenage / Quitter). La bande transport est
//! aussi posée au pied de l'étendu. Hors compact : historique, langue, dossiers.

use crate::ds::*;
use crate::favoris;
use crate::i18n::{tr, TrKey};
use crate::profil;
use crate::App;

use super::intervalle::{bump_interval, poser_valeur};
use super::puits::puits_ecrans;

/// Carres transport : 44 px (maquette). L'ancienne valeur, 36, serrait ◀◀.
const CARRE_W: f32 = TRANSPORT_CARRE_W;

/// Ecart glyphe -> libelle du CTA. Reprend les deux espaces Segoe qui les
/// separaient quand ils partageaient FONT_BUTTON (~7.3 px) ; fige en points
/// pour que l'ecart ne suive plus la taille du texte, desormais differente de
/// celle du glyphe.
const CTA_GLYPHE_GAP: f32 = 7.0;
/// Bouton NOIR : 60 px maquette + LED 6 px. Les libellés i18n longs
/// (« Écran noir ») débordent : 72 px tient FR/EN courts, pas la phrase.
const NOIR_W: f32 = 72.0;
/// Diode du bouton NOIR (maquette : 6 px).
const NOIR_LED: f32 = 6.0;
/// Ecart entre pieces d'une bande (maquette : gap 6).
pub(in crate::ui_bas) const GUTTER: f32 = 6.0;
/// Hauteur unique du pied : Intervalle, ± et Vue etendue partagent cette
/// mediane (maquette : bandeau de pied a 26 px).
const PIED_H: f32 = 26.0;
/// Cote des boutons ± de l'intervalle (maquette : 20 x 20).
const PLUSMOINS_S: f32 = 20.0;
/// Padding horizontal interne des boutons texte du pied (Vue étendue, Quitter).
const PIED_BTN_PAD_X: f32 = 8.0;

pub(in crate::ui_bas) fn poser(
    app: &mut App,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    ecrans_actifs: &[usize],
) {
    // Maquette : padding 10–12 px. Les carres 44 px + CTA tiennent a 480.
    ui.spacing_mut().button_padding = egui::vec2(4.0, 4.0);
    ui.spacing_mut().item_spacing.x = GUTTER;
    bande_statut(app, ui);
    super::amorce_ui::poser(app, ui, ecrans_actifs);
    ui.add_space(SPACING_XS);
    if est_console_vide(app.config.folders.is_empty()) {
        etat_vide(app, ui);
        ui.add_space(SPACING_XS);
        bande_pied_vide(app, ui);
        return;
    }
    bande_transport(app, ui, ctx);
    ui.add_space(SPACING_XS);
    // Revue (Win+Maj+V / Win+Maj+B) : entre le transport et les puits, pour
    // que la liste des fonds tombe juste au-dessus des ecrans qui les portent.
    super::revue::poser(app, ui, ecrans_actifs);
    puits_ecrans(app, ui, ecrans_actifs, false);
    ui.add_space(SPACING_XS);
    bande_pied(app, ui);
}

/// Maquette : Démarrer = surface + filet ; survol/appui = PRIMARY_HOVER /
/// PRIMARY_ACTIVE. Arrêter = oxide_dim + LED (oxide), sans hover primaire.
fn cta_transport(
    running: bool,
    pal: Palette,
    fill_repos: egui::Color32,
    actif: bool,
    survole: bool,
    enfonce: bool,
) -> (egui::Color32, egui::Color32, egui::Color32) {
    if running {
        return (pal.oxide_dim, pal.oxide, pal.oxide_label());
    }
    if !actif {
        let fill = couleur_bouton_primaire(false, survole, enfonce);
        return (fill, fill, TEXT_SUR_PRIMARY_INERTE);
    }
    if survole || enfonce {
        let fill = couleur_bouton_primaire(true, survole, enfonce);
        return (fill, fill, egui::Color32::WHITE);
    }
    (fill_repos, pal.hairline, pal.ink)
}

/// Format du glyphe du CTA (LED pleine en marche, Play a l'arret).
///
/// Il reste a `FONT_BUTTON` alors que le libelle est a `FONT_REGIE_CTA` : sur
/// la ligne de base commune, le petit glyphe tombait visiblement trop bas.
/// `valign: Center` le recentre sur la hauteur de la ligne, comme la LED du
/// bouton STOP qui est peinte a `rect.center().y`.
fn format_glyphe_cta(fg: egui::Color32) -> egui::TextFormat {
    egui::TextFormat {
        font_id: egui::FontId::proportional(FONT_BUTTON),
        color: fg,
        valign: egui::Align::Center,
        ..Default::default()
    }
}

fn bande_statut(app: &mut App, ui: &mut egui::Ui) {
    let vide = app.config.folders.is_empty();
    let running = app.rotation.running;
    let en_pause = app.rotation.pause_reste.is_some();
    let (cle_statut, led) = if vide {
        (TrKey::LabelAucuneSource, TemoinEtat::Eteint)
    } else {
        let led = TemoinEtat::statut(running, en_pause);
        let cle = match led {
            TemoinEtat::Eteint => TrKey::LabelArrete,
            TemoinEtat::Pause => TrKey::LabelEnPause,
            TemoinEtat::Lecture => TrKey::LabelEnLecture,
        };
        (cle, led)
    };
    let lang = app.interface.lang;
    let maintenant = std::time::Instant::now();
    let visible = app.interface.status.visible_a(maintenant);
    let texte_epuisement = tr(lang, TrKey::StatutToutesVues);
    let contenu =
        super::contenu_bande_compacte(app.interface.cycle_epuise, visible, texte_epuisement);
    let n_dossiers = app.media.folder_infos.len();
    let (vues, total) = favoris::compteur_vues_total(
        app.config.favoris_actif,
        &app.media.folder_infos,
        app.media.playlist.as_ref(),
    );
    let comptes = format!(
        "· {n_dossiers} {} · {vues}/{total}",
        tr(lang, TrKey::LabelDossiers)
    );
    let profil_libelle = libelle_profil_courant(app);

    bande_surface(ui, |ui| {
        ui.horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.set_min_height(ui.spacing().interact_size.y);
            temoin(ui, led);
            match contenu {
                super::ContenuBandeCompacte::Overlay { texte, niveau } => {
                    let pal = palette_ui(ui);
                    let encre = match niveau {
                        crate::app_interface::NiveauStatut::Info => ui.visuals().weak_text_color(),
                        crate::app_interface::NiveauStatut::Avertissement => {
                            ui.visuals().text_color()
                        }
                        crate::app_interface::NiveauStatut::Erreur => pal.oxide_label(),
                    };
                    // FONT_MONO_MICRO : même médiane que libelle_capitale, pas
                    // FONT_UI_SMALL (12.5) qui agrandirait la bande.
                    let font_id = egui::FontId::monospace(FONT_MONO_MICRO);
                    let dispo = ui.available_width().max(0.0);
                    let affiche = elide_fin_px(texte, dispo, &|s: &str| {
                        ui.fonts(|f| {
                            f.layout_no_wrap(
                                s.to_owned(),
                                font_id.clone(),
                                egui::Color32::PLACEHOLDER,
                            )
                            .size()
                            .x
                        })
                    });
                    let nom = tr(lang, TrKey::StatusLigne);
                    let reponse = ui
                        .label(
                            egui::RichText::new(affiche)
                                .size(FONT_MONO_MICRO)
                                .monospace()
                                .color(encre),
                        )
                        .on_hover_text(texte);
                    reponse.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Label, true, nom.to_owned())
                    });
                }
                super::ContenuBandeCompacte::Idle => {
                    let encre = if matches!(led, TemoinEtat::Eteint) {
                        ui.visuals().weak_text_color()
                    } else {
                        ui.visuals().text_color()
                    };
                    libelle_capitale(ui, tr(lang, cle_statut), encre);
                    if !vide {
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
                    }
                }
            }
        });
    });

    if matches!(contenu, super::ContenuBandeCompacte::Overlay { .. }) {
        if let Some(reste) = app.interface.status.reste_a(maintenant) {
            ui.ctx().request_repaint_after(reste);
        }
    }
}

/// Nom du profil en cours, lectures Favoris et Hors favoris comprises.
pub(crate) fn libelle_profil_courant(app: &App) -> String {
    let lang = app.interface.lang;
    if app.config.favoris_actif {
        tr(lang, TrKey::ProfilFavoris).to_string()
    } else if app.config.hors_favoris_actif {
        tr(lang, TrKey::ProfilHorsFavoris).to_string()
    } else {
        app.config
            .profils
            .iter()
            .find(|p| p.nom == app.config.profil_actif)
            .map(|p| profil::libelle(p, lang))
            .unwrap_or_else(|| app.config.profil_actif.clone())
    }
}

fn etat_vide(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    ui.add_space(16.0);
    ui.label(
        egui::RichText::new(tr(lang, TrKey::TexteAucuneSource))
            .size(FONT_UI_SMALL)
            .color(ui.visuals().weak_text_color()),
    );
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(tr(lang, TrKey::AideEtatVideMasquer))
            .size(FONT_UI_SMALL)
            .color(ui.visuals().weak_text_color()),
    );
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(tr(lang, TrKey::EtatVideIntervalleHint))
            .size(FONT_UI_SMALL)
            .color(ui.visuals().weak_text_color()),
    );
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GUTTER;
        let pal = palette_ui(ui);
        let ajouter = egui::Button::new(
            egui::RichText::new(tr(lang, TrKey::BtnAjouterDossier))
                .size(FONT_BUTTON)
                .color(pal.oxide_label()),
        )
        .fill(pal.oxide_dim)
        .stroke(egui::Stroke::new(1.0, pal.oxide))
        .rounding(egui::Rounding::same(RADIUS));
        if ui.add(ajouter).clicked() {
            app.pick_folders();
        }
        if ui
            .add(
                egui::Button::new(
                    egui::RichText::new(tr(lang, TrKey::BtnParametres)).size(FONT_BUTTON),
                )
                .min_size(egui::vec2(0.0, 28.0))
                .rounding(egui::Rounding::same(RADIUS)),
            )
            .clicked()
        {
            app.interface.ouvrir_parametres_onglet_dossiers();
        }
    });
    ui.add_space(8.0);
}

pub(crate) fn zaps_transport_actifs(running: bool, en_noir: bool) -> bool {
    running && !en_noir
}

pub(in crate::ui_bas) fn bande_transport(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    let running = app.rotation.running;
    let en_pause = app.rotation.pause_reste.is_some();
    let en_noir = app.rotation.ecran_noir;
    let lang = app.interface.lang;
    let bascule_active = app.bascule_disponible();

    bande(ui, |ui| {
        ui.spacing_mut().item_spacing.x = GUTTER;
        ui.horizontal(|ui| {
            // Droite d'abord : écran noir et les carres ont leur slot, Arrêter
            // prend le reste. Calculer Arrêter avant la bande ignorait
            // les 16 px de marge et coupait le libellé.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(running, |ui| {
                    if bouton_noir(ui, lang, en_noir).clicked() {
                        crate::app_update::action_stop(app);
                    }
                    ui.add_enabled_ui(zaps_transport_actifs(running, en_noir), |ui| {
                        let maintenant = std::time::Instant::now();
                        let zap = app.rotation.zap_visuel;
                        if bouton_zap(ui, "▶▶", zap_carre_allume(zap, true, maintenant)).clicked()
                        {
                            app.action_next();
                        }
                        let pause_txt = glyphe_pause_transport(en_pause);
                        let pause_btn = match marquage_transport_actif(en_pause, palette_ui(ui)) {
                            Some((fill, fg)) => {
                                egui::Button::new(egui::RichText::new(pause_txt).color(fg))
                                    .min_size(egui::vec2(CARRE_W, TRANSPORT_H))
                                    .fill(fill)
                            }
                            None => egui::Button::new(pause_txt)
                                .min_size(egui::vec2(CARRE_W, TRANSPORT_H)),
                        };
                        if ui
                            .push_id("transport_pause", |ui| {
                                bouton_slot(ui, CARRE_W, TRANSPORT_H, pause_btn)
                            })
                            .inner
                            .clicked()
                        {
                            app.basculer_pause();
                        }
                        if bouton_zap(ui, "◀◀", zap_carre_allume(zap, false, maintenant)).clicked()
                        {
                            app.action_previous();
                        }
                        if let Some((_, jusqu_a)) = zap {
                            if maintenant < jusqu_a {
                                ctx.request_repaint_after(
                                    jusqu_a.saturating_duration_since(maintenant),
                                );
                            }
                        }
                    });
                });

                let w_cta = ui.available_width().max(72.0);
                let pal = palette_ui(ui);
                let fill_repos = ui.visuals().widgets.inactive.bg_fill;
                let glyphe = if running {
                    "●".to_owned()
                } else {
                    char::from(Icon::Play).to_string()
                };
                let texte = if running {
                    tr(lang, TrKey::BtnArreterCta)
                } else {
                    tr(lang, TrKey::BtnDemarrerCta)
                };
                let sense = if bascule_active {
                    egui::Sense::click()
                } else {
                    egui::Sense::hover()
                };
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(w_cta, TRANSPORT_H), sense);
                let (fill, stroke, fg) = cta_transport(
                    running,
                    pal,
                    fill_repos,
                    bascule_active,
                    resp.hovered(),
                    resp.is_pointer_button_down_on(),
                );
                if ui.is_rect_visible(rect) {
                    ui.painter()
                        .rect_filled(rect, egui::Rounding::same(RADIUS), fill);
                    ui.painter().rect_stroke(
                        rect,
                        egui::Rounding::same(RADIUS),
                        egui::Stroke::new(1.0, stroke),
                    );
                    // Glyphe et libelle dans une SEULE galley (LayoutJob) :
                    // le glyphe reste a FONT_BUTTON (l'icone ne grossit pas),
                    // seul le texte passe a FONT_REGIE_CTA, et le bloc garde
                    // le meme centrage dans le rect deja alloue. Le glyphe est
                    // recentre verticalement (voir `format_glyphe_cta`).
                    let mut job = egui::text::LayoutJob::default();
                    job.append(&glyphe, 0.0, format_glyphe_cta(fg));
                    job.append(
                        texte,
                        CTA_GLYPHE_GAP,
                        egui::TextFormat {
                            font_id: egui::FontId::proportional(FONT_REGIE_CTA),
                            color: fg,
                            ..Default::default()
                        },
                    );
                    let galley = ui.fonts(|f| f.layout_job(job));
                    let pos = egui::pos2(
                        rect.center().x - galley.size().x / 2.0,
                        rect.center().y - galley.size().y / 2.0,
                    );
                    ui.painter().galley(pos, galley, fg);
                }
                let resp = if bascule_active {
                    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                } else {
                    resp
                };
                if resp.clicked() && bascule_active {
                    let cible = !app.rotation.running;
                    let _ = app.set_rotation_enabled(cible);
                    ctx.request_repaint();
                }
            });
        });
    });
}

fn bande_pied(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let lbl_int = tr(lang, TrKey::TitreIntervalle);
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), PIED_H + 8.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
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
                        PIED_H,
                    );
                    poser_valeur(app, ui, PIED_H);
                    plus_moins_median(ui, PIED_H, PLUSMOINS_S, false, || bump_interval(app, -1));
                    plus_moins_median(ui, PIED_H, PLUSMOINS_S, true, || bump_interval(app, 1));
                });

            actions_pied_droite(app, ui);
        },
    );
}

fn bande_pied_vide(app: &mut App, ui: &mut egui::Ui) {
    bande_pied(app, ui);
}

/// RTL : Quitter (extrême droite), engrenage, Vue étendue calée sur le galley.
fn actions_pied_droite(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = GUTTER;
        let lib_quit = tr(lang, TrKey::BtnQuitter);
        if bouton_quitter_pied(ui, lib_quit).clicked() {
            let ctx = ui.ctx().clone();
            app.action_quitter(&ctx, "quit-bouton");
        }
        if bouton_slot(
            ui,
            PIED_H,
            PIED_H,
            egui::Button::new(char::from(Icon::Settings).to_string()),
        )
        .on_hover_text(tr(lang, TrKey::BtnParametres))
        .clicked()
        {
            app.interface.ouvrir_parametres();
        }
        let lib_vue = tr(lang, TrKey::BtnVueEtendue);
        let w_vue = largeur_bouton_texte_pied(galley_largeur_mono(
            ui,
            lib_vue,
            FONT_MONO_SMALL,
            ui.visuals().text_color(),
        ));
        if bouton_texte_centre(ui, lib_vue, w_vue, PIED_H, true, ui.visuals().text_color())
            .clicked()
        {
            app.action_basculer_vue(false);
        }
    });
}

fn largeur_bouton_texte_pied(largeur_galley: f32) -> f32 {
    largeur_galley + 2.0 * PIED_BTN_PAD_X
}

#[cfg(test)]
fn largeur_cluster_pied(w_vue: f32, w_quit: f32) -> f32 {
    w_vue + GUTTER + PIED_H + GUTTER + w_quit
}

fn galley_largeur_mono(ui: &egui::Ui, texte: &str, size: f32, couleur: egui::Color32) -> f32 {
    ui.fonts(|f| {
        f.layout_no_wrap(texte.to_owned(), egui::FontId::monospace(size), couleur)
            .size()
            .x
    })
}

fn bouton_quitter_pied(ui: &mut egui::Ui, lib: &str) -> egui::Response {
    let pal = palette_ui(ui);
    let encre = pal.oxide_label();
    let w = largeur_bouton_texte_pied(galley_largeur_mono(ui, lib, FONT_MONO_SMALL, encre));
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, PIED_H), egui::Sense::click());
    peindre_fond_bouton(ui, rect, &resp);
    ui.painter().rect_stroke(
        rect,
        egui::Rounding::same(RADIUS),
        egui::Stroke::new(1.0, pal.oxide.gamma_multiply(0.45)),
    );
    let galley = ui.fonts(|f| {
        f.layout_no_wrap(
            lib.to_owned(),
            egui::FontId::monospace(FONT_MONO_SMALL),
            encre,
        )
    });
    let pos = egui::pos2(
        rect.center().x - galley.size().x / 2.0,
        rect.center().y - FONT_MONO_SMALL * 0.5,
    );
    ui.painter().galley(pos, galley, encre);
    resp
}

fn est_console_vide(folders_vides: bool) -> bool {
    folders_vides
}

/// Texte des seeks : Y identique pour les 4 cases (pas le centre de chaque
/// galley — « -10 » et « +1 » n'ont pas la meme boite, d'ou le zigzag).
pub(in crate::ui_bas) fn bouton_texte_centre(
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
pub(in crate::ui_bas) fn texte_median(
    ui: &mut egui::Ui,
    texte: &str,
    size: f32,
    couleur: egui::Color32,
    h: f32,
) {
    let font = egui::FontId::monospace(size);
    let galley = ui.fonts(|f| f.layout_no_wrap(texte.to_owned(), font, couleur));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(galley.size().x + 4.0, h), egui::Sense::hover());
    let pos = egui::pos2(rect.left() + 2.0, rect.center().y - size * 0.5);
    ui.painter().galley(pos, galley, couleur);
}

pub(in crate::ui_bas) fn plus_moins_median(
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

fn glyphe_pause_transport(en_pause: bool) -> &'static str {
    if en_pause {
        "▶"
    } else {
        "❙❙"
    }
}

fn marquage_transport_actif(actif: bool, pal: Palette) -> Option<(egui::Color32, egui::Color32)> {
    actif.then_some((pal.oxide_dim, pal.oxide_label()))
}

fn zap_carre_allume(
    marque: Option<(bool, std::time::Instant)>,
    suivant: bool,
    maintenant: std::time::Instant,
) -> bool {
    matches!(marque, Some((sens, jusqu_a)) if sens == suivant && maintenant < jusqu_a)
}

fn bouton_zap(ui: &mut egui::Ui, glyphe: &str, allume: bool) -> egui::Response {
    let pal = palette_ui(ui);
    let bouton = match marquage_transport_actif(allume, pal) {
        Some((fill, fg)) => egui::Button::new(egui::RichText::new(glyphe).color(fg))
            .min_size(egui::vec2(CARRE_W, TRANSPORT_H))
            .fill(fill),
        None => egui::Button::new(glyphe).min_size(egui::vec2(CARRE_W, TRANSPORT_H)),
    };
    bouton_slot(ui, CARRE_W, TRANSPORT_H, bouton)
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

/// Libelle du bouton NOIR : toujours `STOP`, comme la touche d'un
/// magnetoscope. L'etat ne change pas le mot, seulement sa couleur.
fn cle_libelle_noir(_en_pause: bool) -> TrKey {
    TrKey::LabelNoir
}

/// Encre du libelle `STOP` : oxyde (rouge) quand l'arret est actif, encre
/// d'interaction normale au repos.
///
/// `STOP` fait quatre caracteres, identiques dans les six locales, largement
/// au large dans les ~50 px utiles de la boite de `NOIR_W` : la taille reste
/// `FONT_REGIE_CTA` dans les deux etats.
fn encre_libelle_noir(en_pause: bool, pal: &Palette, encre: egui::Color32) -> egui::Color32 {
    if en_pause {
        pal.oxide
    } else {
        encre
    }
}

/// NOIR : LED 6 px + libellé capitale (maquette 60×34, élargi à 72 pour i18n).
/// Bascule pause : LED allumée et STOP passé en oxyde, `running` inchangé.
fn bouton_noir(ui: &mut egui::Ui, lang: crate::i18n::Lang, en_pause: bool) -> egui::Response {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(NOIR_W, TRANSPORT_H), egui::Sense::click());
    let pal = palette_ui(ui);
    if let Some((fill, _)) = marquage_transport_actif(en_pause, pal) {
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(RADIUS), fill);
        ui.painter().rect_stroke(
            rect,
            egui::Rounding::same(RADIUS),
            egui::Stroke::new(1.0, pal.oxide),
        );
    } else {
        peindre_fond_bouton(ui, rect, &resp);
    }
    let led = egui::pos2(rect.left() + 10.0, rect.center().y);
    ui.painter().circle_filled(
        led,
        NOIR_LED / 2.0,
        couleur_led_noir(temoin_noir(en_pause), &pal),
    );
    let encre = encre_libelle_noir(en_pause, &pal, ui.style().interact(&resp).text_color());
    let cle = cle_libelle_noir(en_pause);
    let galley = ui.fonts(|f| {
        f.layout_no_wrap(
            tr(lang, cle).to_owned(),
            egui::FontId::monospace(FONT_REGIE_CTA),
            encre,
        )
    });
    let pos = egui::pos2(
        led.x + NOIR_LED / 2.0 + 5.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, encre);
    resp.on_hover_text(tr(lang, TrKey::TooltipEcranNoirSansQuitter))
}

#[cfg(test)]
mod tests {
    use super::super::intervalle::intervalle_apres_delta;
    use super::{
        cle_libelle_noir, cta_transport, encre_libelle_noir, est_console_vide, format_glyphe_cta,
        glyphe_pause_transport, largeur_bouton_texte_pied, largeur_cluster_pied,
        marquage_transport_actif, zap_carre_allume, zaps_transport_actifs, CARRE_W, GUTTER,
        NOIR_LED, NOIR_W, PIED_H, PLUSMOINS_S,
    };
    use crate::ds::{
        Palette, COMPACT_W, FONT_BUTTON, FONT_REGIE_CTA, PRIMARY_ACTIVE, PRIMARY_HOVER,
        PRIMARY_INERTE, TRANSPORT_CARRE_W,
    };
    use crate::i18n::TrKey;

    #[test]
    fn sans_dossier_la_console_compacte_est_un_etat_vide_sans_transport() {
        assert!(est_console_vide(true));
        assert!(!est_console_vide(false));
    }

    #[test]
    fn tooltip_noir_utilise_la_cle_sans_quitter() {
        assert_ne!(
            crate::i18n::tr(crate::i18n::Lang::Fr, TrKey::TooltipEcranNoirSansQuitter),
            crate::i18n::tr(crate::i18n::Lang::Fr, TrKey::BtnEcranNoir)
        );
    }

    #[test]
    fn libelle_noir_reste_stop_dans_les_deux_etats() {
        assert_eq!(cle_libelle_noir(false), TrKey::LabelNoir);
        assert_eq!(cle_libelle_noir(true), TrKey::LabelNoir);
        assert_eq!(
            crate::i18n::tr(crate::i18n::Lang::Fr, TrKey::LabelNoir),
            "STOP"
        );
    }

    #[test]
    fn stop_passe_en_oxyde_quand_l_arret_est_actif() {
        let pal = Palette::graphite();
        let repos = egui::Color32::from_rgb(1, 2, 3);
        assert_eq!(encre_libelle_noir(true, &pal, repos), pal.oxide);
        assert_eq!(encre_libelle_noir(false, &pal, repos), repos);
    }

    #[test]
    fn zaps_grises_quand_stop_arme() {
        assert!(zaps_transport_actifs(true, false));
        assert!(!zaps_transport_actifs(true, true));
        assert!(!zaps_transport_actifs(false, false));
    }

    #[test]
    fn glyphe_cta_est_centre_verticalement() {
        // Le glyphe est plus petit que le libelle : sans valign Center il
        // s'aligne sur la ligne de base et tombe trop bas.
        let fmt = format_glyphe_cta(egui::Color32::WHITE);
        assert_eq!(fmt.valign, egui::Align::Center);
        assert_eq!(fmt.font_id, egui::FontId::proportional(FONT_BUTTON));
    }

    #[test]
    fn stop_agrandi_tient_dans_la_boite_du_bouton_noir() {
        // Le texte demarre apres la LED (marge gauche 10 + rayon + 5) ; on
        // garde 4 px de respiration a droite. Mono Hack : avance ~0.6 em.
        let utile = NOIR_W - (10.0 + NOIR_LED / 2.0 + 5.0) - 4.0;
        let largeur_stop = 4.0 * 0.6 * FONT_REGIE_CTA;
        assert!(
            largeur_stop <= utile,
            "STOP deborde : {largeur_stop} > {utile}"
        );
    }

    #[test]
    fn intervalle_ne_descend_pas_sous_une_seconde() {
        assert_eq!(intervalle_apres_delta(1, -1), 1);
        assert_eq!(intervalle_apres_delta(2, -1), 1);
        assert_eq!(intervalle_apres_delta(1, 1), 2);
        assert_eq!(intervalle_apres_delta(300, 1), 301);
    }

    #[test]
    fn transport_tient_dans_le_compact() {
        // 480 − 2×12 (panneau) − 2×8 (bande) = 440 de contenu.
        let interieur = COMPACT_W - 40.0;
        let fixes = CARRE_W * 3.0 + NOIR_W + GUTTER * 4.0;
        assert!(
            fixes + 72.0 <= interieur,
            "fixes={fixes} + CTA min > interieur {interieur}"
        );
        assert_eq!(NOIR_W, 72.0);
    }

    #[test]
    fn pied_cluster_quitter_tient_sans_etirer_vue() {
        // Vue étendue et Quitter se calent sur le galley, pas sur l'espace restant.
        let w_vue = largeur_bouton_texte_pied(90.0);
        let w_quit = largeur_bouton_texte_pied(50.0);
        assert_eq!(w_vue, 106.0);
        assert_eq!(w_quit, 66.0);
        let cluster = largeur_cluster_pied(w_vue, w_quit);
        let interieur = COMPACT_W - 40.0;
        assert!(
            cluster + 200.0 <= interieur,
            "cluster={cluster} + intervalle déborde {interieur}"
        );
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
    fn glyphe_pause_est_play_quand_le_cycle_est_en_pause() {
        assert_eq!(glyphe_pause_transport(false), "❙❙");
        assert_eq!(glyphe_pause_transport(true), "▶");
    }

    #[test]
    fn carre_actif_passe_en_oxyde() {
        let pal = Palette::graphite();
        assert_eq!(marquage_transport_actif(false, pal), None);
        assert_eq!(
            marquage_transport_actif(true, pal),
            Some((pal.oxide_dim, pal.oxide_label()))
        );
    }

    #[test]
    fn zap_allume_seulement_le_sens_et_avant_echeance() {
        let now = std::time::Instant::now();
        let plus = now + std::time::Duration::from_millis(400);
        let moins = now - std::time::Duration::from_millis(1);
        assert!(zap_carre_allume(Some((true, plus)), true, now));
        assert!(!zap_carre_allume(Some((true, plus)), false, now));
        assert!(zap_carre_allume(Some((false, plus)), false, now));
        assert!(!zap_carre_allume(Some((true, moins)), true, now));
        assert!(!zap_carre_allume(None, true, now));
    }

    #[test]
    fn cta_repos_pas_oxide_cta_lecture_oxide() {
        let pal = Palette::graphite();
        let repos = pal.surface;
        let (fill, stroke, fg) = cta_transport(false, pal, repos, true, false, false);
        assert_eq!(fill, repos);
        assert_eq!(stroke, pal.hairline);
        assert_eq!(fg, pal.ink);
        let (fill, stroke, fg) = cta_transport(true, pal, repos, true, false, false);
        assert_eq!(fill, pal.oxide_dim);
        assert_eq!(stroke, pal.oxide);
        assert_eq!(fg, pal.oxide_label());
    }

    #[test]
    fn cta_demarrer_survol_et_appui_utilisent_primary() {
        let pal = Palette::graphite();
        let repos = pal.surface;
        let (fill, stroke, fg) = cta_transport(false, pal, repos, true, true, false);
        assert_eq!(fill, PRIMARY_HOVER);
        assert_eq!(stroke, PRIMARY_HOVER);
        assert_eq!(fg, egui::Color32::WHITE);
        let (fill, _, _) = cta_transport(false, pal, repos, true, true, true);
        assert_eq!(fill, PRIMARY_ACTIVE);
    }

    #[test]
    fn cta_demarrer_inerte_ignore_survol() {
        let pal = Palette::graphite();
        let repos = pal.surface;
        let (fill, _, _) = cta_transport(false, pal, repos, false, true, true);
        assert_eq!(fill, PRIMARY_INERTE);
        assert_ne!(fill, PRIMARY_HOVER);
    }

    #[test]
    fn cta_arreter_reste_oxide_meme_survole() {
        let pal = Palette::graphite();
        let repos = pal.surface;
        let (fill, stroke, fg) = cta_transport(true, pal, repos, true, true, true);
        assert_eq!(fill, pal.oxide_dim);
        assert_eq!(stroke, pal.oxide);
        assert_eq!(fg, pal.oxide_label());
        assert_ne!(fill, PRIMARY_HOVER);
        assert_ne!(fill, PRIMARY_ACTIVE);
    }
}
