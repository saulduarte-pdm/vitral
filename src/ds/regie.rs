//! Primitives de regie calquees sur la maquette Claude Design
//! (`Vitral UI redesign mockups/Vitral Console.dc.html`).
//!
//! La maquette pose trois motifs que les vues compacte et etendue repetent :
//! le libelle mono capitale (EN LECTURE, PROFIL, INTERVALLE, en-tetes de
//! table), le badge de type borde (VID / IMG) et le bouton d'action de ligne
//! (Ouvrir, Bannir, Corbeille). Ils vivent ici plutot que dans `widgets.rs`
//! pour tenir la limite de 800 lignes de ce dernier.

use egui::{Color32, Response, RichText, Ui};

use crate::ds::palette::{palette_ui, Palette};
use crate::ds::tokens::{
    ACTION_BTN_H, ACTION_BTN_PAD_X, FONT_MONO_MICRO, FONT_UI_SMALL, MONO_TRACKING, RADIUS,
};
use crate::ds::widgets::add_button_centered;

/// Interpole `a` vers `b` par `t` (0 = `a`, 1 = `b`), canal par canal.
/// Fonction pure : sert a deriver un filet a partir d'un jeton sans
/// introduire de huitieme couleur dans la palette.
pub fn melange(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let c = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(c(a.r(), b.r()), c(a.g(), b.g()), c(a.b(), b.b()))
}

/// Filet du badge VID : oxyde tire vers le fond de fenetre (maquette :
/// #6D3327 sur Night Graphite). Jamais l'oxyde plein, reserve au transport.
pub fn filet_badge_video(pal: Palette) -> Color32 {
    melange(pal.oxide, pal.bg, 0.55)
}

/// Temoin d'etat de la bande statut : pastille de 7 px, oxyde en lecture,
/// encre attenuee a l'arret (maquette : `width:7px;border-radius:50%`).
pub fn temoin(ui: &mut Ui, allume: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
    let couleur = if allume {
        palette_ui(ui).oxide
    } else {
        ui.visuals().weak_text_color()
    };
    ui.painter().circle_filled(rect.center(), 3.5, couleur);
}

/// Libelle mono capitale de la maquette : `FONT_MONO_MICRO`, gras, tracking.
/// Employe pour EN LECTURE, PROFIL, INTERVALLE, HISTORIQUE et les en-tetes
/// de la table session.
pub fn libelle_capitale(ui: &mut Ui, texte: &str, couleur: Color32) -> Response {
    ui.label(
        RichText::new(texte)
            .size(FONT_MONO_MICRO)
            .strong()
            .monospace()
            .extra_letter_spacing(MONO_TRACKING)
            .color(couleur),
    )
}

/// Badge de type d'un media (VID / IMG) : mono capitale bordee, encre oxyde
/// pour la video, encre attenuee pour l'image. La maquette le dessine avec un
/// filet de 1 px et une marge interne de 2 x 5 px, sans aplat : l'oxyde plein
/// reste reserve au transport.
pub fn badge_type(ui: &mut Ui, texte: &str, est_video: bool) -> Response {
    let pal = palette_ui(ui);
    let (encre, filet) = if est_video {
        (pal.oxide, filet_badge_video(pal))
    } else {
        (pal.ink_muted, pal.hairline)
    };
    egui::Frame::none()
        .stroke(egui::Stroke::new(1.0, filet))
        .rounding(egui::Rounding::same(RADIUS))
        .inner_margin(egui::Margin::symmetric(5.0, 2.0))
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            libelle_capitale(ui, texte, encre);
        })
        .response
}

/// Largeur d'un bouton d'action de ligne : galley reelle + `2 x
/// ACTION_BTN_PAD_X` (maquette : `padding:0 8px`). Sert aussi au calcul de la
/// largeur du cluster ACTIONS, pour que la mesure et le rendu coincident.
pub fn largeur_bouton_action(ui: &Ui, texte: &str) -> f32 {
    let galley = ui.fonts(|f| {
        f.layout_no_wrap(
            texte.to_owned(),
            egui::FontId::proportional(FONT_UI_SMALL),
            Color32::PLACEHOLDER,
        )
        .size()
        .x
    });
    galley + 2.0 * ACTION_BTN_PAD_X
}

/// Bouton d'action d'une ligne de table : hauteur `ACTION_BTN_H`, chrome du
/// theme (surface + filet hairline), texte a `FONT_UI_SMALL`. `accent` porte
/// l'encre saumon de la maquette (Corbeille) ; le fond reste neutre, l'oxyde
/// plein etant reserve au transport.
pub fn bouton_action(ui: &mut Ui, texte: &str, accent: bool) -> Response {
    let couleur = if accent {
        palette_ui(ui).oxide_label()
    } else {
        ui.visuals().text_color()
    };
    let w = largeur_bouton_action(ui, texte);
    let bouton = egui::Button::new(RichText::new(texte).size(FONT_UI_SMALL).color(couleur))
        .min_size(egui::vec2(w, ACTION_BTN_H))
        .rounding(egui::Rounding::same(RADIUS));
    add_button_centered(ui, w, ACTION_BTN_H, bouton)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn melange_aux_bornes_rend_les_extremites() {
        let a = Color32::from_rgb(0, 10, 20);
        let b = Color32::from_rgb(200, 100, 60);
        assert_eq!(melange(a, b, 0.0), a);
        assert_eq!(melange(a, b, 1.0), b);
        // Hors bornes : borne, pas de debordement.
        assert_eq!(melange(a, b, -3.0), a);
        assert_eq!(melange(a, b, 7.0), b);
    }

    #[test]
    fn melange_milieu_est_la_moyenne() {
        let a = Color32::from_rgb(0, 0, 0);
        let b = Color32::from_rgb(100, 200, 50);
        assert_eq!(melange(a, b, 0.5), Color32::from_rgb(50, 100, 25));
    }

    #[test]
    fn filet_badge_video_entre_oxyde_et_fond() {
        // Le filet du badge VID est plus sombre que l'oxyde et plus clair que
        // le fond : c'est un filet, pas un aplat (maquette #6D3327).
        for pal in [Palette::graphite(), Palette::ardoise()] {
            let filet = filet_badge_video(pal);
            assert!(filet.r() < pal.oxide.r());
            assert!(filet.r() > pal.bg.r());
            assert_ne!(filet, pal.oxide);
        }
    }

    #[test]
    fn filet_badge_video_suit_la_palette_papier() {
        // Sur Day Paper le fond est clair : le filet remonte vers le papier
        // au lieu de descendre. L'invariant est qu'il reste entre les deux.
        let pal = Palette::papier();
        let filet = filet_badge_video(pal);
        assert!(filet.r() > pal.oxide.r());
        assert!(filet.r() < pal.bg.r());
    }

    #[test]
    fn largeur_bouton_action_ajoute_les_deux_marges() {
        let ctx = egui::Context::default();
        let mut mesure = 0.0;
        let mut brut = 0.0;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                mesure = largeur_bouton_action(ui, "Ouvrir");
                brut = ui.fonts(|f| {
                    f.layout_no_wrap(
                        "Ouvrir".to_owned(),
                        egui::FontId::proportional(FONT_UI_SMALL),
                        Color32::PLACEHOLDER,
                    )
                    .size()
                    .x
                });
            });
        });
        assert!((mesure - (brut + 2.0 * ACTION_BTN_PAD_X)).abs() < f32::EPSILON);
        assert!(mesure > 2.0 * ACTION_BTN_PAD_X);
    }
}
