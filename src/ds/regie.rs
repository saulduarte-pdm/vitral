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
    ACTION_BTN_H, CHIP_H, CHIP_W, FONT_MONO_MICRO, FONT_UI_SMALL, MONO_TRACKING, PILL_H, PISTE_H,
    PISTE_MARGE, RADIUS,
};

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

/// Pastille 7 px de la bande statut (maquette).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemoinEtat {
    /// Cycle arrêté ou aucune source : pastille pleine, encre atténuée.
    Eteint,
    /// En lecture : pastille pleine oxyde.
    Lecture,
    /// En pause : anneau oxyde, centre vide (maquette 1b).
    Pause,
}

/// Témoin d'état : 7 px, oxyde plein / anneau / éteint.
pub fn temoin(ui: &mut Ui, etat: TemoinEtat) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
    let pal = palette_ui(ui);
    match etat {
        TemoinEtat::Eteint => {
            ui.painter()
                .circle_filled(rect.center(), 3.5, ui.visuals().weak_text_color());
        }
        TemoinEtat::Lecture => {
            ui.painter().circle_filled(rect.center(), 3.5, pal.oxide);
        }
        TemoinEtat::Pause => {
            ui.painter()
                .circle_stroke(rect.center(), 2.75, egui::Stroke::new(1.5, pal.oxide));
        }
    }
}

/// Étoile / ban d'un puits : chrome neutre au repos, puits oxide_dim + filet
/// oxide + encre saumon une fois enclenché (maquette : l'oxyde ne sert qu'à
/// « en lecture / enclenché »).
pub fn glyphe_teinte(ui: &mut Ui, glyphe: String, allume: bool) -> Response {
    let pal = palette_ui(ui);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(CHIP_W, CHIP_H), egui::Sense::click());
    let vis = ui.style().interact(&resp);
    let (fond, filet, encre) = if allume {
        (
            pal.oxide_dim,
            egui::Stroke::new(1.0, pal.oxide),
            pal.oxide_label(),
        )
    } else {
        (vis.bg_fill, vis.bg_stroke, vis.text_color())
    };
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(RADIUS), fond);
    if filet.width > 0.0 {
        ui.painter()
            .rect_stroke(rect, egui::Rounding::same(RADIUS), filet);
    }
    let galley =
        ui.fonts(|f| f.layout_no_wrap(glyphe, egui::FontId::proportional(FONT_UI_SMALL), encre));
    let pos = egui::pos2(
        rect.center().x - galley.size().x / 2.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, encre);
    resp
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

/// Largeur REELLE d'un bouton d'action : galley + les deux marges de bouton
/// du theme courant. Sert a mesurer un cluster AVANT de le poser (colonne
/// ACTIONS, rangee de boutons), pour que la mesure et le rendu coincident.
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
    galley + 2.0 * ui.spacing().button_padding.x
}

/// Bouton d'action d'une ligne : hauteur minimale `ACTION_BTN_H`, chrome du
/// theme (surface + filet hairline), texte a `FONT_UI_SMALL`. `accent` porte
/// l'encre saumon de la maquette (Corbeille, Supprimer) ; le fond reste
/// neutre, l'oxyde plein etant reserve au transport.
///
/// PIEGE EGUI : ce bouton s'ajoute DIRECTEMENT, sans `allocate_ui` imbrique.
/// Un sous-layout a largeur imposee pose dans un parent `right_to_left`
/// decale le curseur du parent : les boutons voisins se chevauchent et le
/// cluster deborde de sa bande (constate sur Favoris et Bannis).
pub fn bouton_action(ui: &mut Ui, texte: &str, accent: bool) -> Response {
    let couleur = if accent {
        palette_ui(ui).oxide_label()
    } else {
        ui.visuals().text_color()
    };
    ui.add(
        egui::Button::new(RichText::new(texte).size(FONT_UI_SMALL).color(couleur))
            .min_size(egui::vec2(0.0, ACTION_BTN_H))
            .rounding(egui::Rounding::same(RADIUS)),
    )
}

/// Piste segmentee qui EPOUSE son contenu, contrairement a
/// `widgets::segmented_track` qui occupe toute la largeur disponible (utile
/// pour caler un groupe a droite, mais qui pousse les options au bord). La
/// maquette aligne les pistes a GAUCHE et en pose plusieurs sur une meme
/// ligne : il faut donc une piste qui ne reclame que sa propre largeur.
pub fn piste_segmentee(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::none()
        .fill(ui.visuals().extreme_bg_color)
        .stroke(egui::Stroke::new(1.0, palette_ui(ui).hairline))
        .rounding(egui::Rounding::same(RADIUS))
        .inner_margin(egui::Margin::same(PISTE_MARGE))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = PUCE_GAP;
            // Hauteur EXACTE : les puces sont peintes a `PILL_H` (voir `puce`),
            // donc le cadre mesure toujours PISTE_H hors-tout, quel que soit
            // le texte des puces ou le `button_padding` du theme.
            ui.set_height(PILL_H);
            ui.horizontal(|ui| add_contents(ui));
        });
}

/// Marge horizontale interne d'une puce de piste (maquette : padding 0 10px).
pub const PUCE_PAD_X: f32 = 10.0;
/// Ecart entre deux puces d'une meme piste (maquette : gap 2).
pub const PUCE_GAP: f32 = 2.0;

/// Largeur NATURELLE d'une puce : galley + les deux marges. Sert a repartir la
/// largeur disponible entre les puces d'une rangee avant de les poser.
pub fn largeur_puce(ui: &Ui, texte: &str) -> f32 {
    let galley = ui.fonts(|f| {
        f.layout_no_wrap(
            texte.to_owned(),
            egui::FontId::proportional(FONT_UI_SMALL),
            Color32::PLACEHOLDER,
        )
        .size()
        .x
    });
    galley + 2.0 * PUCE_PAD_X
}

/// Puce d'une piste segmentee, PEINTE A LA MAIN : taille exactement `w` x
/// `PILL_H`. Ne passe pas par `egui::Button`, dont la hauteur vaut
/// `max(min_size.y, texte + 2 x button_padding.y)` -- elle depend donc du
/// theme et du contenu, ce qui faisait diverger la hauteur de deux pistes
/// voisines. Selection : puits oxide_dim + filet oxide + encre saumon.
pub fn puce(ui: &mut Ui, selected: bool, texte: &str, w: f32) -> Response {
    let pal = palette_ui(ui);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, PILL_H), egui::Sense::click());
    let survol_fill = ui.visuals().widgets.hovered.weak_bg_fill;
    let encre_repos = ui.visuals().text_color();
    let (fond, filet, encre) = if selected {
        (
            pal.oxide_dim,
            egui::Stroke::new(1.0, pal.oxide),
            pal.oxide_label(),
        )
    } else if resp.hovered() {
        (survol_fill, egui::Stroke::NONE, encre_repos)
    } else {
        (Color32::TRANSPARENT, egui::Stroke::NONE, encre_repos)
    };
    if fond != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(RADIUS), fond);
    }
    if filet.width > 0.0 {
        ui.painter()
            .rect_stroke(rect, egui::Rounding::same(RADIUS), filet);
    }
    let galley = ui.painter().layout_no_wrap(
        texte.to_owned(),
        egui::FontId::proportional(FONT_UI_SMALL),
        encre,
    );
    let pos = egui::pos2(
        rect.center().x - galley.size().x / 2.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, encre);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Cote de la pastille temoin d'un bouton (maquette : carre de 9 px devant
/// le libelle du CTA de transport).
pub const PASTILLE_TEMOIN_S: f32 = 9.0;

/// Largeur d'un `bouton_action_temoin` : celle du bouton plus la pastille et
/// son ecart. Sert a mesurer la rangee THEME avant de la poser.
pub fn largeur_bouton_action_temoin(ui: &Ui, texte: &str) -> f32 {
    largeur_bouton_action(ui, texte) + PASTILLE_TEMOIN_S + 6.0
}

/// Bouton d'action precede d'une pastille carree oxyde. Meme chrome que
/// `bouton_action` ; la pastille signale que le bouton ouvre quelque chose de
/// lie a la couleur (maquette : le bouton « Jetons… » porte ce temoin).
/// `allume` passe le libelle a l'encre saumon quand le volet est deplie.
pub fn bouton_action_temoin(ui: &mut Ui, texte: &str, allume: bool) -> Response {
    let pal = palette_ui(ui);
    let w = largeur_bouton_action_temoin(ui, texte);
    // PISTE_H et non ACTION_BTN_H : ce bouton partage sa rangee avec les
    // pistes segmentees de la bande THEME et doit faire la meme hauteur.
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, PISTE_H), egui::Sense::click());
    // Copie des trois champs de style AVANT de peindre : `interact` emprunte
    // le style, le painter emprunte l'ui.
    let (fond, filet, encre_repos) = {
        let v = ui.style().interact(&resp);
        (v.weak_bg_fill, v.bg_stroke, v.text_color())
    };
    let encre = if allume {
        pal.oxide_label()
    } else {
        encre_repos
    };
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(RADIUS), fond);
    if filet.width > 0.0 {
        ui.painter()
            .rect_stroke(rect, egui::Rounding::same(RADIUS), filet);
    }
    let galley = ui.painter().layout_no_wrap(
        texte.to_owned(),
        egui::FontId::proportional(FONT_UI_SMALL),
        encre,
    );
    let total = PASTILLE_TEMOIN_S + 6.0 + galley.size().x;
    let x = rect.center().x - total / 2.0;
    let carre = egui::Rect::from_center_size(
        egui::pos2(x + PASTILLE_TEMOIN_S / 2.0, rect.center().y),
        egui::vec2(PASTILLE_TEMOIN_S, PASTILLE_TEMOIN_S),
    );
    ui.painter().rect_filled(carre, 0.0, pal.oxide);
    let pos = egui::pos2(
        x + PASTILLE_TEMOIN_S + 6.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, encre);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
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
    fn temoin_pause_n_est_pas_lecture() {
        assert_ne!(TemoinEtat::Pause, TemoinEtat::Lecture);
        assert_ne!(TemoinEtat::Pause, TemoinEtat::Eteint);
    }

    #[test]
    fn largeur_bouton_action_ajoute_les_deux_marges() {
        let ctx = egui::Context::default();
        let mut mesure = 0.0;
        let mut brut = 0.0;
        let mut pad = 0.0;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                mesure = largeur_bouton_action(ui, "Ouvrir");
                pad = ui.spacing().button_padding.x;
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
        assert!((mesure - (brut + 2.0 * pad)).abs() < f32::EPSILON);
        assert!(mesure > 2.0 * pad);
    }
}
