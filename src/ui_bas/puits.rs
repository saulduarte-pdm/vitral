//! Puits d'écrans (M1/M2, chrono, badge) partagés compact / étendu.
//! Extraite de `compact.rs` pour le plafond de 800 lignes de production.

use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::scanner;
use crate::App;

use super::compact::GUTTER;
use super::compact_ligne::{
    actions_fav_ban_seek, boutons_favori_ban_corbeille, gap_bloc_actions, groupe_seek,
};
use super::prolonger::{appliquer_verrou_stop, etats_ligne_ecran};

/// Largeur du slot « M1 / M2 » d'un puits d'ecran (maquette : 20 px).
pub(in crate::ui_bas) const PUITS_ECRAN_W: f32 = 22.0;
/// Largeur du slot chronometre d'un puits d'ecran (maquette : 52 px).
pub(in crate::ui_bas) const PUITS_CHRONO_W: f32 = 52.0;
/// Gap local M{n} -> chrono sur la ligne unique etendue serree (running &&
/// serre), plus etroit que GUTTER (6.0) pour liberer de la place pour le
/// badge IMG/VID. N'affecte que cet intervalle : chrono -> badge et
/// badge -> actions restent a GUTTER (restaure juste apres le chrono).
pub(in crate::ui_bas) const GUTTER_LIBELLE_CHRONO: f32 = 2.0;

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
    use super::{
        chrono_puits, chrono_serre, duree_totale_puits, format_min_dixieme, format_mmss,
        puits_en_deux_colonnes, taille_libelle_puits_compacte,
    };
    use crate::ds::{FONT_CHRONO, FONT_MONO_MICRO};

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
    fn taille_libelle_puits_compacte_seuil_m9_m10() {
        assert_eq!(taille_libelle_puits_compacte(8), FONT_CHRONO); // M9
        assert_eq!(taille_libelle_puits_compacte(9), FONT_MONO_MICRO); // M10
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
    fn puits_deux_colonnes_seulement_en_etendu_avec_deux_ecrans() {
        assert!(!puits_en_deux_colonnes(false, 2));
        assert!(!puits_en_deux_colonnes(true, 1));
        assert!(!puits_en_deux_colonnes(true, 0));
        assert!(puits_en_deux_colonnes(true, 2));
        assert!(puits_en_deux_colonnes(true, 3));
        assert!(puits_en_deux_colonnes(true, 4));
    }
}
