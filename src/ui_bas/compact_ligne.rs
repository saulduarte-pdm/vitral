//! Ligne d'écran compacte/étendue : actions favori/ban/corbeille et groupe seek.
//! Extraite de `compact.rs` pour le plafond de 800 lignes de production.

use crate::ds::*;
use crate::{App, ReviewKind};

use super::compact::{bouton_texte_centre, GUTTER};
use super::prolonger::EtatsLigneEcran;
use super::puits::{GUTTER_LIBELLE_CHRONO, PUITS_CHRONO_W, PUITS_ECRAN_W};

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

#[allow(clippy::too_many_arguments)]
pub(in crate::ui_bas) fn actions_fav_ban_seek(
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
pub(in crate::ui_bas) fn boutons_favori_ban_corbeille(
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
pub(in crate::ui_bas) fn gap_bloc_actions(disponible: f32) -> f32 {
    let reste = disponible - largeur_bloc_media() - largeur_bloc_actions() - largeur_bloc_seeks();
    if reste >= 2.0 * GAP_ACTIONS_MIN {
        GAP_ACTIONS_MIN + (reste - 2.0 * GAP_ACTIONS_MIN) / 2.0
    } else {
        GAP_ACTIONS_MIN
    }
}

pub(in crate::ui_bas) fn groupe_seek(
    ui: &mut egui::Ui,
    app: &mut App,
    ecran: usize,
    e: EtatsLigneEcran,
    unite: &str,
) {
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
    let encre = palette_ui(ui).lisible(encre);
    let resp = bouton_texte_centre(ui, label, w, SEEK_H, actif, encre)
        .on_hover_text(format!("{label} {unite}"));
    if actif && resp.clicked() {
        app.seek_video_on(ecran, secs);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        encre_seek, gap_bloc_actions, largeur_bloc_actions, largeur_bloc_media, largeur_bloc_seeks,
        largeur_groupe_seek, GAP_ACTIONS_MIN,
    };
    use crate::ds::{
        COLOR_ERROR, MEDIA_IMG, MEDIA_VID, SEEK_BACK_INK, SEEK_FWD_INK, SEEK_H, SEEK_INK,
        SEEK_W_LARGE, SEEK_W_PETIT,
    };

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
