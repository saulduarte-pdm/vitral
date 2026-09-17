//! Vue compacte 480 : console de régie calquée sur les maquettes HTML
//! (bande statut, transport Arrêter+◀◀+pause+▶▶+Écran noir, puits M1/M2, pied
//! INTERVALLE ± / Vue étendue / engrenage / Quitter). La bande transport est
//! aussi posée au pied de l'étendu. Hors compact : historique, langue, dossiers.

use crate::ds::*;
use crate::favoris;
use crate::historique::{self, CleHistorique};
use crate::i18n::{tr, TrKey};
use crate::profil;
use crate::scanner;
use crate::{App, ReviewKind};

use super::intervalle::{bump_interval, poser_valeur};
use super::prolonger::{appliquer_verrou_stop, etats_ligne_ecran, EtatsLigneEcran};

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
const GUTTER: f32 = 6.0;
/// Hauteur unique du pied : Intervalle, ± et Vue etendue partagent cette
/// mediane (maquette : bandeau de pied a 26 px).
const PIED_H: f32 = 26.0;
/// Cote des boutons ± de l'intervalle (maquette : 20 x 20).
const PLUSMOINS_S: f32 = 20.0;
/// Padding horizontal interne des boutons texte du pied (Vue étendue, Quitter).
const PIED_BTN_PAD_X: f32 = 8.0;
/// Largeur du slot « M1 / M2 » d'un puits d'ecran (maquette : 20 px).
const PUITS_ECRAN_W: f32 = 22.0;
/// Largeur du slot chronometre d'un puits d'ecran (maquette : 52 px).
const PUITS_CHRONO_W: f32 = 52.0;
/// Gap local M{n} -> chrono sur la ligne unique etendue serree (running &&
/// serre), plus etroit que GUTTER (6.0) pour liberer de la place pour le
/// badge IMG/VID. N'affecte que cet intervalle : chrono -> badge et
/// badge -> actions restent a GUTTER (restaure juste apres le chrono).
const GUTTER_LIBELLE_CHRONO: f32 = 2.0;
/// Ecart interne fixe entre les trois boutons du bloc actions (Etoile,
/// Bannir/Debannir, Corbeille) sur la ligne unique etendue serree. Meme
/// valeur que l'ancien `item_spacing.x = 4.0` de `actions_fav_ban_seek`.
const ACTIONS_GAP_INTERNE: f32 = 4.0;
/// Marge interne (chaque cote) du cadre du groupe seeks (`groupe_seek`).
const SEEK_FRAME_MARGIN: f32 = 2.0;
/// Ecart minimal -- et, hors surplus, unique -- badge <-> bloc actions et
/// bloc actions <-> seeks sur la ligne unique etendue serree. Meme valeur
/// que GUTTER (maquette : gap 6) : toujours strictement positif, pour que
/// le badge IMG/VID ne soit jamais recouvert par Etoile.
const GAP_ACTIONS_MIN: f32 = GUTTER;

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
    let contenu = super::contenu_bande_compacte(
        app.interface.cycle_epuise,
        visible,
        texte_epuisement,
    );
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
    let profil_libelle =
        match historique::cle_courante(&app.config.profil_actif, app.config.favoris_actif) {
            CleHistorique::Favoris => tr(lang, TrKey::ProfilFavoris).to_string(),
            CleHistorique::Profil(_) => app
                .config
                .profils
                .iter()
                .find(|p| p.nom == app.config.profil_actif)
                .map(|p| profil::libelle(p, lang))
                .unwrap_or_else(|| app.config.profil_actif.clone()),
        };

    bande_surface(ui, |ui| {
        ui.horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.set_min_height(ui.spacing().interact_size.y);
            temoin(ui, led);
            match contenu {
                super::ContenuBandeCompacte::Overlay { texte, niveau } => {
                    let pal = palette_ui(ui);
                    let encre = match niveau {
                        crate::app_interface::NiveauStatut::Info => {
                            ui.visuals().weak_text_color()
                        }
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
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Label,
                            true,
                            nom.to_owned(),
                        )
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

pub(in crate::ui_bas) fn puits_en_deux_colonnes(etendu: bool, n_ecrans: usize) -> bool {
    etendu && n_ecrans >= 2
}

pub(in crate::ui_bas) fn puits_ecrans(
    app: &mut App,
    ui: &mut egui::Ui,
    ecrans_actifs: &[usize],
    deux_colonnes: bool,
) {
    if ecrans_actifs.is_empty() {
        return;
    }
    let courants = app.media.current_batch.clone();
    let lang = app.interface.lang;
    let unite = tr(lang, TrKey::LabelUniteMinutes).to_owned();

    let serre = puits_en_deux_colonnes(deux_colonnes, ecrans_actifs.len());
    if serre {
        let ecrans: Vec<usize> = ecrans_actifs.to_vec();
        ui.columns(2, |cols| {
            for (k, &i) in ecrans.iter().enumerate() {
                puits_un_ecran(app, &mut cols[k % 2], i, &courants, lang, &unite, true);
            }
        });
        return;
    }

    for &i in ecrans_actifs {
        puits_un_ecran(app, ui, i, &courants, lang, &unite, false);
    }
}

fn puits_un_ecran(
    app: &mut App,
    ui: &mut egui::Ui,
    i: usize,
    courants: &[std::path::PathBuf],
    lang: crate::i18n::Lang,
    unite: &str,
    serre: bool,
) {
    let fond = courants.get(i).filter(|p| !p.as_os_str().is_empty());
    let a_un_fond = fond.is_some();
    let est_vid = fond.is_some_and(|p| scanner::is_video(p));
    let video = app
        .media
        .videos
        .iter()
        .find(|v| v.screen == i)
        .map(|v| (v.position_secs(), v.duration_secs()));
    let e = appliquer_verrou_stop(etats_ligne_ecran(a_un_fond, video), app.rotation.ecran_noir);
    let running = app.rotation.running;
    let chrono = chrono_puits(est_vid, running, video.map(|(pos, _)| pos));
    let duree_totale = duree_totale_puits(est_vid, video.and_then(|(_, d)| d));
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
    let tip_corbeille = tr(lang, TrKey::BtnCorbeille);
    let badge = if est_vid {
        tr(lang, TrKey::LabelVid)
    } else {
        tr(lang, TrKey::LabelImg)
    };

    let opacite = if running { 1.0 } else { 0.55 };
    ui.scope(|ui| {
        ui.set_opacity(opacite);
        bande(ui, |ui| {
            if running && serre {
                ui.horizontal(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    // Mesuree en tete de ligne, avant tout widget : sert a
                    // calculer l'ecart badge <-> actions <-> seeks plus bas.
                    let disponible = ui.available_width();
                    // GUTTER (6.0) au lieu du defaut egui item_spacing.x=8.0 :
                    // etendu::poser_pied, contrairement a compact::poser, ne
                    // fixe pas item_spacing.x pour cette ligne.
                    ui.spacing_mut().item_spacing.x = GUTTER;
                    let couleur_chrono = if est_vid {
                        ui.visuals().text_color()
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    // Trois groupes explicites, poses en sequence strictement
                    // LTR : media (M{n} + chrono + badge), actions (Etoile ->
                    // Bannir/Debannir -> Corbeille), seeks (-10 -> -1 -> +1 ->
                    // +10). Le badge etait recouvert par Etoile car les
                    // actions etaient posees dans un with_layout(RTL) : ce
                    // paquet s'empile depuis le bord droit et, des que son
                    // contenu (actions + seeks) depasse la largeur restante,
                    // deborde VERS LA GAUCHE par-dessus le badge deja peint --
                    // egui ne retrecit ni ne clippe ce paquet. En posant les
                    // trois groupes dans l'ordre de lecture, rien n'est plus
                    // jamais dessine avant un groupe deja pose : le badge ne
                    // peut plus etre recouvert, quelle que soit la largeur.
                    //
                    // FONT_CHRONO (pas FONT_MONO_MICRO) : add_sized centre
                    // M{n} dans son slot PUITS_ECRAN_W (Layout::centered_and_
                    // justified) ; un glyphe plus grand reduit le vide autour,
                    // largeur du slot inchangee.
                    // item_spacing lu au moment ou le widget PRECEDENT le gap
                    // est ajoute (avance du curseur juste apres son ajout) :
                    // GUTTER_LIBELLE_CHRONO doit donc etre actif AVANT
                    // libelle_moniteur_puits pour ne reduire QUE M{n} ->
                    // chrono, puis GUTTER est restaure avant le chrono pour
                    // que chrono -> badge reste inchange.
                    ui.spacing_mut().item_spacing.x = GUTTER_LIBELLE_CHRONO;
                    libelle_moniteur_puits(ui, i, FONT_CHRONO);
                    ui.spacing_mut().item_spacing.x = GUTTER;
                    ui.add_sized(
                        [PUITS_CHRONO_W, TRANSPORT_H],
                        egui::Label::new(
                            egui::RichText::new(&chrono)
                                .size(FONT_CHRONO)
                                .monospace()
                                .color(couleur_chrono),
                        ),
                    );
                    // Ecart badge -> actions : fixe AVANT le badge (meme regle
                    // de lecture que ci-dessus), pour qu'il gouverne bien ce
                    // gap et non le precedent (chrono -> badge, reste GUTTER).
                    let gap_actions = gap_bloc_actions(disponible);
                    ui.spacing_mut().item_spacing.x = gap_actions;
                    badge_type_chip(ui, badge, est_vid);
                    boutons_favori_ban_corbeille(
                        ui,
                        app,
                        i,
                        e,
                        deja_favori,
                        deja_banni,
                        tip_fav,
                        tip_ban,
                        tip_corbeille,
                        gap_actions,
                    );
                    groupe_seek(ui, app, i, e, unite);
                });
            } else {
                ui.horizontal(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    // Appel historique partage compacte + etendu `!(running &&
                    // serre)`. Ne pas substituer FONT_CHRONO ici : l'etendu
                    // 1 col / arrete / non serre doit rester FONT_MONO_MICRO.
                    // Compacte : FONT_CHRONO M1–M9, repli FONT_MONO_MICRO dès
                    // M10 (slot 22 px, pas de troncature).
                    let taille_m = if app.config.compact {
                        taille_libelle_puits_compacte(i)
                    } else {
                        FONT_MONO_MICRO
                    };
                    libelle_moniteur_puits(ui, i, taille_m);
                    if !running {
                        ui.label(
                            egui::RichText::new(tr(lang, TrKey::LabelArrete))
                                .size(FONT_UI_SMALL)
                                .color(ui.visuals().weak_text_color()),
                        );
                    } else {
                        ui.add_sized(
                            [PUITS_CHRONO_W, TRANSPORT_H],
                            egui::Label::new(
                                egui::RichText::new(chrono)
                                    .size(FONT_CHRONO)
                                    .monospace()
                                    .color(if est_vid {
                                        ui.visuals().text_color()
                                    } else {
                                        ui.visuals().weak_text_color()
                                    }),
                            ),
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
                            actions_fav_ban_seek(
                                ui,
                                app,
                                i,
                                e,
                                unite,
                                deja_favori,
                                deja_banni,
                                tip_fav,
                                tip_ban,
                                tip_corbeille,
                            );
                        });
                    }
                });
            }
        });
    });
    ui.add_space(4.0);
}

/// `taille` : choisie par l'appelant. Ligne unique etendue serree
/// (`running && serre`) : FONT_CHRONO. Branche `!(running && serre)` : etendu
/// inchange (FONT_MONO_MICRO) ; compacte via `taille_libelle_puits_compacte`.
fn libelle_moniteur_puits(ui: &mut egui::Ui, i: usize, taille: f32) {
    ui.add_sized(
        [PUITS_ECRAN_W, TRANSPORT_H],
        egui::Label::new(
            egui::RichText::new(format!("M{}", i + 1))
                .size(taille)
                .strong()
                .monospace()
                .color(ui.visuals().weak_text_color()),
        ),
    );
}

/// Vue compacte seulement. M1–M9 tiennent en FONT_CHRONO dans PUITS_ECRAN_W ;
/// M10+ replie sur FONT_MONO_MICRO (pas d'elargissement de slot, pas de clip).
fn taille_libelle_puits_compacte(i: usize) -> f32 {
    if i + 1 >= 10 {
        FONT_MONO_MICRO
    } else {
        FONT_CHRONO
    }
}

#[allow(clippy::too_many_arguments)]
fn actions_fav_ban_seek(
    ui: &mut egui::Ui,
    app: &mut App,
    i: usize,
    e: EtatsLigneEcran,
    unite: &str,
    deja_favori: bool,
    deja_banni: bool,
    tip_fav: &str,
    tip_ban: &str,
    tip_corbeille: &str,
) {
    groupe_seek(ui, app, i, e, unite);
    ui.add_space(8.0);
    // Parent RTL : premier appel = plus à droite. Ordre visible LTR :
    // Étoile → Bannir/Débannir → Corbeille | −10 → −1 → +1 → +10.
    ui.add_enabled_ui(e.favori, |ui| {
        if glyphe_corbeille(ui, char::from(Icon::Trash2).to_string())
            .on_hover_text(tip_corbeille)
            .clicked()
        {
            if let Some(path) = app.media.current_batch.get(i).cloned() {
                if !path.as_os_str().is_empty() {
                    app.recycle(path, i, ReviewKind::Current);
                }
            }
        }
    });
    ui.add_enabled_ui(e.ban, |ui| {
        if glyphe_teinte(
            ui,
            char::from(Icon::Ban).to_string(),
            deja_banni,
            TeinteGlyphe::Ban,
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
            deja_favori,
            TeinteGlyphe::Favori,
        )
        .on_hover_text(tip_fav)
        .clicked()
        {
            app.basculer_favori_ecran(i);
        }
    });
}

/// Bloc actions seul (Etoile -> Bannir/Debannir -> Corbeille), sans les
/// seeks : reservee a la ligne unique etendue serree (`running && serre`),
/// qui pose les trois groupes en sequence LTR plutot que dans le
/// `with_layout(RTL)` de [`actions_fav_ban_seek`] (qui reste, lui, inchange
/// et sert toujours l'autre branche). Memes handlers/tooltips/ordre visible
/// que `actions_fav_ban_seek`, simplement composes en LTR direct.
///
/// `gap_apres_corbeille` fixe l'ecart AVANT la Corbeille (pas apres, cf.
/// regle de lecture de `item_spacing` documentee sur le site d'appel) pour
/// qu'il gouverne le gap Corbeille -> seeks a la sortie de cette fonction.
#[allow(clippy::too_many_arguments)]
fn boutons_favori_ban_corbeille(
    ui: &mut egui::Ui,
    app: &mut App,
    i: usize,
    e: EtatsLigneEcran,
    deja_favori: bool,
    deja_banni: bool,
    tip_fav: &str,
    tip_ban: &str,
    tip_corbeille: &str,
    gap_apres_corbeille: f32,
) {
    ui.spacing_mut().item_spacing.x = ACTIONS_GAP_INTERNE;
    ui.add_enabled_ui(e.favori, |ui| {
        if glyphe_teinte(
            ui,
            char::from(Icon::Star).to_string(),
            deja_favori,
            TeinteGlyphe::Favori,
        )
        .on_hover_text(tip_fav)
        .clicked()
        {
            app.basculer_favori_ecran(i);
        }
    });
    ui.add_enabled_ui(e.ban, |ui| {
        if glyphe_teinte(
            ui,
            char::from(Icon::Ban).to_string(),
            deja_banni,
            TeinteGlyphe::Ban,
        )
        .on_hover_text(tip_ban)
        .clicked()
        {
            app.basculer_ban_ecran(i);
        }
    });
    ui.spacing_mut().item_spacing.x = gap_apres_corbeille;
    ui.add_enabled_ui(e.favori, |ui| {
        if glyphe_corbeille(ui, char::from(Icon::Trash2).to_string())
            .on_hover_text(tip_corbeille)
            .clicked()
        {
            if let Some(path) = app.media.current_batch.get(i).cloned() {
                if !path.as_os_str().is_empty() {
                    app.recycle(path, i, ReviewKind::Current);
                }
            }
        }
    });
}

/// Largeur fixe du groupe media (M{n} + chrono + badge) de la ligne unique
/// etendue serree.
fn largeur_bloc_media() -> f32 {
    PUITS_ECRAN_W + GUTTER_LIBELLE_CHRONO + PUITS_CHRONO_W + GUTTER + CHIP_W
}

/// Largeur fixe du bloc actions (Etoile, Bannir/Debannir, Corbeille).
fn largeur_bloc_actions() -> f32 {
    3.0 * CHIP_W + 2.0 * ACTIONS_GAP_INTERNE
}

/// Largeur fixe du groupe seeks, cadre de `groupe_seek` inclus.
fn largeur_bloc_seeks() -> f32 {
    largeur_groupe_seek() + 2.0 * SEEK_FRAME_MARGIN
}

/// Ecart badge <-> bloc actions <-> seeks de la ligne unique etendue serree.
/// `disponible` : largeur restante mesuree en tete de ligne, avant tout
/// widget. Reserve toujours au moins `GAP_ACTIONS_MIN` de chaque cote du
/// bloc actions (jamais de recouvrement du badge, quelle que soit la
/// largeur) ; si `disponible` depasse la somme des trois blocs fixes + les
/// deux ecarts minimaux, le surplus est reparti a parts egales pour centrer
/// le bloc actions entre le badge et les seeks. Sinon, faute de place pour
/// les trois groupes avec deux ecarts positifs, la ligne deborde a droite
/// (jamais de chevauchement, jamais de largeur forcee ni de valeur negative).
fn gap_bloc_actions(disponible: f32) -> f32 {
    let reste = disponible - largeur_bloc_media() - largeur_bloc_actions() - largeur_bloc_seeks();
    if reste >= 2.0 * GAP_ACTIONS_MIN {
        GAP_ACTIONS_MIN + (reste - 2.0 * GAP_ACTIONS_MIN) / 2.0
    } else {
        GAP_ACTIONS_MIN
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
                        encre_seek(false),
                        l,
                    );
                    seek_txt(
                        ui,
                        app,
                        ecran,
                        e.moins1,
                        "-1",
                        -60,
                        unite,
                        encre_seek(false),
                        p,
                    );
                    seek_txt(
                        ui,
                        app,
                        ecran,
                        e.plus1,
                        "+1",
                        60,
                        unite,
                        encre_seek(true),
                        p,
                    );
                    seek_txt(
                        ui,
                        app,
                        ecran,
                        e.plus10,
                        "+10",
                        600,
                        unite,
                        encre_seek(true),
                        l,
                    );
                },
            );
        });
}

/// Largeur du groupe de seek : deux cases larges, deux etroites, plus les
/// trois ecarts de 2 px de la maquette.
fn largeur_groupe_seek() -> f32 {
    2.0 * SEEK_W_LARGE + 2.0 * SEEK_W_PETIT + 6.0
}

fn encre_seek(avant: bool) -> egui::Color32 {
    if avant {
        SEEK_FWD_INK
    } else {
        SEEK_BACK_INK
    }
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
    // Actif : chrome neutre. Éteint : encre faible.
    let resp = bouton_texte_centre(ui, label, w, SEEK_H, actif, encre)
        .on_hover_text(format!("{label} {unite}"));
    if actif && resp.clicked() {
        app.seek_video_on(ecran, secs);
    }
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
    peindre_fond_bouton(ui, rect, &resp);
    let pal = palette_ui(ui);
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

fn chrono_puits(est_vid: bool, running: bool, pos: Option<u64>) -> String {
    if est_vid && running {
        format_mmss(pos.unwrap_or(0))
    } else {
        "—:—".into()
    }
}

fn duree_totale_puits(est_vid: bool, duree: Option<u64>) -> String {
    if est_vid {
        duree.map(format_mmss).unwrap_or_else(|| "—".into())
    } else {
        "—".into()
    }
}

/// Ancien format condense de la ligne 1 etendue serree (minutes-dixiemes).
/// Plus appele par `puits_un_ecran` depuis que la ligne 1 reutilise le rendu
/// compact (chrono_puits/duree_totale_puits) ; garde teste comme fonction
/// pure, au cas ou un format condense redevienne necessaire.
#[allow(dead_code)]
fn format_min_dixieme(secs: u64) -> String {
    format!("{:.1}", secs as f32 / 60.0).replace('.', ",")
}

/// Vue étendue 2 colonnes : position / durée en minutes (0,2 / 4,6).
#[allow(dead_code)]
fn chrono_serre(est_vid: bool, running: bool, pos: Option<u64>, duree: Option<u64>) -> String {
    if est_vid && running {
        let a = format_min_dixieme(pos.unwrap_or(0));
        let b = duree.map(format_min_dixieme).unwrap_or_else(|| "—".into());
        format!("{a} / {b}")
    } else {
        chrono_puits(est_vid, running, pos)
    }
}

fn format_mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

#[cfg(test)]
mod tests {
    use super::super::intervalle::intervalle_apres_delta;
    use super::{
        chrono_puits, chrono_serre, cle_libelle_noir, cta_transport, duree_totale_puits,
        encre_libelle_noir, encre_seek, est_console_vide, format_glyphe_cta, format_min_dixieme,
        format_mmss, gap_bloc_actions, largeur_bloc_actions, largeur_bloc_media,
        largeur_bloc_seeks, largeur_bouton_texte_pied, largeur_cluster_pied, largeur_groupe_seek,
        puits_en_deux_colonnes, taille_libelle_puits_compacte, zaps_transport_actifs, CARRE_W,
        GAP_ACTIONS_MIN, GUTTER, NOIR_LED, NOIR_W, PIED_H, PLUSMOINS_S,
    };
    use crate::ds::{
        Palette, COLOR_ERROR, COMPACT_W, FONT_BUTTON, FONT_CHRONO, FONT_MONO_MICRO, FONT_REGIE_CTA,
        MEDIA_IMG, MEDIA_VID, PRIMARY_ACTIVE, PRIMARY_HOVER, PRIMARY_INERTE, SEEK_BACK_INK,
        SEEK_FWD_INK, SEEK_H, SEEK_INK, SEEK_W_LARGE, SEEK_W_PETIT, TRANSPORT_CARRE_W,
    };
    use crate::i18n::TrKey;

    #[test]
    fn format_min_dixieme_virgule_fr() {
        assert_eq!(format_min_dixieme(0), "0,0");
        assert_eq!(format_min_dixieme(6), "0,1");
        assert_eq!(format_min_dixieme(30), "0,5");
        assert_eq!(format_min_dixieme(72), "1,2");
    }

    #[test]
    fn chrono_serre_video_slash_minutes_image_placeholder() {
        assert_eq!(chrono_serre(true, true, Some(14), Some(30)), "0,2 / 0,5");
        assert_eq!(chrono_serre(true, true, Some(0), None), "0,0 / —");
        assert_eq!(chrono_serre(false, true, Some(14), Some(30)), "—:—");
        assert_eq!(chrono_serre(true, false, Some(72), Some(72)), "—:—");
    }

    #[test]
    fn format_mmss_tabulaire() {
        assert_eq!(format_mmss(0), "00:00");
        assert_eq!(format_mmss(72), "01:12");
        assert_eq!(format_mmss(4), "00:04");
    }

    #[test]
    fn sans_dossier_la_console_compacte_est_un_etat_vide_sans_transport() {
        assert!(est_console_vide(true));
        assert!(!est_console_vide(false));
    }

    #[test]
    fn taille_libelle_puits_compacte_seuil_m9_m10() {
        assert_eq!(taille_libelle_puits_compacte(8), FONT_CHRONO); // M9
        assert_eq!(taille_libelle_puits_compacte(9), FONT_MONO_MICRO); // M10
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
    }

    #[test]
    fn chrono_puits_video_en_lecture_sinon_placeholder() {
        assert_eq!(chrono_puits(true, true, Some(72)), "01:12");
        assert_eq!(chrono_puits(true, true, Some(4)), "00:04");
        assert_eq!(chrono_puits(false, true, Some(4)), "—:—");
        assert_eq!(chrono_puits(true, false, Some(72)), "—:—");
        assert_eq!(chrono_puits(false, false, None), "—:—");
    }

    #[test]
    fn duree_totale_video_sinon_tiret() {
        assert_eq!(duree_totale_puits(true, Some(274)), "04:34");
        assert_eq!(duree_totale_puits(true, Some(0)), "00:00");
        assert_eq!(duree_totale_puits(true, None), "—");
        assert_eq!(duree_totale_puits(false, Some(274)), "—");
        assert_eq!(duree_totale_puits(false, None), "—");
    }

    #[test]
    fn seeks_directionnels_recul_bleu_avance_rose() {
        // -10/-1 partagent une teinte, +1/+10 partagent l'autre (comportement
        // historique restaure, cf. commit 9042429 qui les avait neutralisees).
        assert_eq!(encre_seek(false), SEEK_BACK_INK);
        assert_eq!(encre_seek(true), SEEK_FWD_INK);
        assert_ne!(encre_seek(false), encre_seek(true));
        // Distinctes du gris neutre (ancien SEEK_INK, toujours utilise pour
        // l'etat desactive via bouton_texte_centre / weak_text_color).
        assert_ne!(encre_seek(false), SEEK_INK);
        assert_ne!(encre_seek(true), SEEK_INK);
        // Distinctes des badges/filtres media (reserves depuis P2-3).
        assert_ne!(encre_seek(false), MEDIA_IMG);
        assert_ne!(encre_seek(false), MEDIA_VID);
        assert_ne!(encre_seek(true), MEDIA_IMG);
        assert_ne!(encre_seek(true), MEDIA_VID);
        // Jamais l'aplat plein d'erreur sur +10/+1.
        assert_ne!(encre_seek(true), COLOR_ERROR);
        assert_ne!(encre_seek(false), COLOR_ERROR);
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

    #[test]
    fn puits_deux_colonnes_seulement_en_etendu_avec_deux_ecrans() {
        assert!(!puits_en_deux_colonnes(false, 2));
        assert!(!puits_en_deux_colonnes(true, 1));
        assert!(!puits_en_deux_colonnes(true, 0));
        assert!(puits_en_deux_colonnes(true, 2));
        assert!(puits_en_deux_colonnes(true, 3));
        assert!(puits_en_deux_colonnes(true, 4));
    }

    #[test]
    fn largeurs_blocs_ligne_unique_etendue_serree() {
        // 22 (M{n}) + 2 (gap libelle->chrono) + 52 (chrono) + 6 (GUTTER) + 28
        // (badge, CHIP_W).
        assert_eq!(largeur_bloc_media(), 110.0);
        // 3 chips (28 chacune) + 2 ecarts internes de 4.
        assert_eq!(largeur_bloc_actions(), 92.0);
        // groupe_seek (134) + 2 marges de cadre de 2.
        assert_eq!(largeur_bloc_seeks(), largeur_groupe_seek() + 4.0);
        assert_eq!(largeur_bloc_seeks(), 138.0);
    }

    #[test]
    fn gap_bloc_actions_reste_toujours_positif_et_jamais_sous_le_minimum() {
        // Largeur nulle, negative ou tres etroite : jamais de gap sous
        // GAP_ACTIONS_MIN (donc jamais de recouvrement du badge), jamais de
        // valeur negative.
        assert_eq!(gap_bloc_actions(0.0), GAP_ACTIONS_MIN);
        assert_eq!(gap_bloc_actions(-500.0), GAP_ACTIONS_MIN);
        assert_eq!(gap_bloc_actions(100.0), GAP_ACTIONS_MIN);
        const { assert!(GAP_ACTIONS_MIN > 0.0) };
    }

    #[test]
    fn gap_bloc_actions_seuil_exact_du_minimum() {
        // Sous ce seuil (somme des 3 blocs + 2 ecarts minimaux), repli sur le
        // minimum ; au seuil et au-dela, le minimum reste le plancher.
        let seuil = largeur_bloc_media()
            + largeur_bloc_actions()
            + largeur_bloc_seeks()
            + 2.0 * GAP_ACTIONS_MIN;
        assert_eq!(seuil, 352.0);
        assert_eq!(gap_bloc_actions(seuil - 1.0), GAP_ACTIONS_MIN);
        assert_eq!(gap_bloc_actions(seuil), GAP_ACTIONS_MIN);
    }

    #[test]
    fn gap_bloc_actions_centre_le_bloc_actions_quand_la_place_le_permet() {
        // Au-dela du seuil, le surplus est reparti a parts egales : le bloc
        // actions est centre entre le badge et les seeks, et la ligne remplit
        // exactement `disponible` (les seeks restent cales sur le bord droit).
        let seuil = largeur_bloc_media()
            + largeur_bloc_actions()
            + largeur_bloc_seeks()
            + 2.0 * GAP_ACTIONS_MIN;
        for disponible in [seuil + 1.0, seuil + 20.0, seuil + 200.0] {
            let gap = gap_bloc_actions(disponible);
            assert!(gap > GAP_ACTIONS_MIN);
            let largeur_ligne =
                largeur_bloc_media() + gap + largeur_bloc_actions() + gap + largeur_bloc_seeks();
            assert!((largeur_ligne - disponible).abs() < 0.01);
        }
    }
}
