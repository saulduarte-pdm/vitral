//! Primitives de regie calquees sur la maquette Claude Design
//! (`Vitral UI redesign mockups/Vitral Console.dc.html`).
//!
//! La maquette pose trois motifs que les vues compacte et etendue repetent :
//! le libelle mono capitale (EN LECTURE, PROFIL, INTERVALLE, en-tetes de
//! table), le badge de type borde (VID / IMG) et le bouton d'action de ligne
//! (Ouvrir, Bannir, Corbeille). Ils vivent ici plutot que dans `widgets.rs`
//! pour tenir la limite de 800 lignes de ce dernier.

use egui::{Color32, Response, RichText, Ui};

use crate::ds::palette::{encre_faible, palette_ui, Palette};
use crate::ds::tokens::{
    ACTION_BTN_H, CHIP_H, CHIP_W, FAVORI, FONT_MONO_MICRO, FONT_UI_SMALL, MEDIA_IMG, MEDIA_VID,
    MONO_TRACKING, PILL_H, PISTE_H, PISTE_MARGE, RADIUS,
};

/// Interpole `a` vers `b` par `t` (0 = `a`, 1 = `b`), canal par canal.
/// Fonction pure : sert a deriver un filet a partir d'un jeton sans
/// introduire de huitieme couleur dans la palette.
pub fn melange(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let c = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(c(a.r(), b.r()), c(a.g(), b.g()), c(a.b(), b.b()))
}

/// Filet d'un badge de type : accent (sable / cyan) tiré vers le fond.
pub fn filet_badge_type(bg: Color32, accent: Color32) -> Color32 {
    melange(accent, bg, 0.55)
}

/// Encre VID (sable) / IMG (cyan). L'oxyde reste au transport, le chrome au seek.
pub fn encre_type_media(est_video: bool) -> Color32 {
    if est_video {
        MEDIA_VID
    } else {
        MEDIA_IMG
    }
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

impl TemoinEtat {
    /// Bande statut : éteint si la rotation est arrêtée, anneau si pause,
    /// oxyde plein sinon. Ne lit pas `running = false` pour une pause NOIR.
    pub fn statut(running: bool, en_pause: bool) -> Self {
        if !running {
            Self::Eteint
        } else if en_pause {
            Self::Pause
        } else {
            Self::Lecture
        }
    }
}

/// LED du bouton NOIR : éteinte au repos, allumée en pause (bascule
/// sans `running = false`).
pub fn temoin_noir(en_pause: bool) -> TemoinEtat {
    if en_pause {
        TemoinEtat::Pause
    } else {
        TemoinEtat::Eteint
    }
}

/// Diode 6 px : `ink_muted` au repos (DESIGN), oxyde allumée.
pub fn couleur_led_noir(etat: TemoinEtat, pal: &Palette) -> Color32 {
    match etat {
        TemoinEtat::Eteint => pal.ink_muted,
        TemoinEtat::Lecture | TemoinEtat::Pause => pal.oxide,
    }
}

/// Témoin d'état : 7 px, oxyde plein / anneau / éteint.
pub fn temoin(ui: &mut Ui, etat: TemoinEtat) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
    let pal = palette_ui(ui);
    match etat {
        TemoinEtat::Eteint => {
            ui.painter()
                .circle_filled(rect.center(), 3.5, encre_faible(ui));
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

/// Temoin 7 px d'une couleur libre : meme pastille que `temoin`, mais la
/// couleur porte une severite (ligne de statut P0-1) et non un etat de
/// rotation. Deux fonctions plutot qu'un parametre sur `temoin` : la bande
/// statut historique garde son vocabulaire (Eteint / Lecture / Pause).
pub fn temoin_couleur(ui: &mut Ui, couleur: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, couleur);
}

/// Rôle d'un chip glyphe : or pour l'étoile, pastel pour le ban réversible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeinteGlyphe {
    Favori,
    Ban,
}

/// Tirage de `oxide_label` vers le pôle clair (pastel Bannir).
const BAN_MELANGE_CLAIR: f32 = 0.38;
/// Tirage de `oxide_label` vers `oxide` (Corbeille plus affirmée).
const CORBEILLE_MELANGE_OXIDE: f32 = 0.42;

/// Pôle clair du thème : fond sur Papier, encre sur Graphite / Ardoise.
fn pole_clair(pal: &Palette) -> Color32 {
    if pal.bg.r() > 128 {
        pal.bg
    } else {
        pal.ink
    }
}

/// Palette d'usine du meme cote (clair ou sombre) : bannir et supprimer
/// gardent leur rouge quand la couleur principale est libre.
fn famille_oxyde(pal: &Palette) -> Palette {
    if pal.est_clair() {
        Palette::instrument_jour()
    } else {
        Palette::instrument_nuit()
    }
}

/// Encre Bannir : rose pastel de la famille oxyde (réversible).
/// Distinct de `COLOR_ERROR` (erreurs vraies) et de `encre_corbeille`.
pub fn encre_bannir(pal: &Palette) -> Color32 {
    if pal.accent_libre {
        return pal.lisible(encre_bannir(&famille_oxyde(pal)));
    }
    pal.lisible(melange(
        pal.oxide_label(),
        pole_clair(pal),
        BAN_MELANGE_CLAIR,
    ))
}

/// Encre Corbeille : oxyde plus saturé que Bannir, moins que `COLOR_ERROR`.
pub fn encre_corbeille(pal: &Palette) -> Color32 {
    if pal.accent_libre {
        return pal.lisible(encre_corbeille(&famille_oxyde(pal)));
    }
    melange(pal.oxide_label(), pal.oxide, CORBEILLE_MELANGE_OXIDE)
}

/// Accent du glyphe (or / pastel bannir). Fonction pure, testable hors egui.
pub fn accent_glyphe(teinte: TeinteGlyphe, pal: &Palette) -> Color32 {
    match teinte {
        TeinteGlyphe::Favori => pal.lisible(FAVORI),
        TeinteGlyphe::Ban => encre_bannir(pal),
    }
}

/// Fond, filet et encre d'un chip étoile / ban.
/// Repos : chrome neutre, glyphe déjà teinté. Enclenché : case teintée,
/// glyphe blanc, ou à l'encre du thème en clair (contraste sur la case).
pub fn couleurs_glyphe(
    allume: bool,
    teinte: TeinteGlyphe,
    pal: &Palette,
    chrome_fond: Color32,
    chrome_filet: egui::Stroke,
) -> (Color32, egui::Stroke, Color32) {
    let accent = accent_glyphe(teinte, pal);
    if allume {
        (
            melange(accent, pal.bg, 0.55),
            egui::Stroke::new(1.0, accent),
            if pal.est_clair() {
                pal.ink
            } else {
                Color32::WHITE
            },
        )
    } else {
        (chrome_fond, chrome_filet, accent)
    }
}

/// Corbeille d'un puits : chip 28x24, encre oxyde affirmée (action destructive
/// fichier). Chrome neutre au repos, comme ban/etoile ; pas d'etat enclenche.
pub fn glyphe_corbeille(ui: &mut Ui, glyphe: String) -> Response {
    let pal = palette_ui(ui);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(CHIP_W, CHIP_H), egui::Sense::click());
    let vis = ui.style().interact(&resp);
    let fond = vis.bg_fill;
    let filet = vis.bg_stroke;
    let encre = encre_corbeille(&pal);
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

/// Étoile / ban d'un puits : glyphe or ou pastel au repos ; case teintée
/// et glyphe blanc une fois enclenché.
pub fn glyphe_teinte(ui: &mut Ui, glyphe: String, allume: bool, teinte: TeinteGlyphe) -> Response {
    let pal = palette_ui(ui);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(CHIP_W, CHIP_H), egui::Sense::click());
    let vis = ui.style().interact(&resp);
    let (fond, filet, encre) = couleurs_glyphe(allume, teinte, &pal, vis.bg_fill, vis.bg_stroke);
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

/// Badge de type (VID / IMG) : encre sable / cyan des seeks, filet dérivé.
/// Sans aplat : l'oxyde plein reste réservé au transport.
pub fn badge_type(ui: &mut Ui, texte: &str, est_video: bool) -> Response {
    let pal = palette_ui(ui);
    let encre = pal.lisible(encre_type_media(est_video));
    let filet = filet_badge_type(pal.bg, encre);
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

/// Badge de type (VID / IMG) au gabarit des boutons de ligne (Étoile,
/// Bannir/Débannir, Corbeille) : même boîte `CHIP_W x CHIP_H` et même
/// centrage que `glyphe_teinte` / `glyphe_corbeille`. Réservé à la ligne
/// unique étendue serrée ; `badge_type` garde son gabarit auto-dimensionné
/// pour la colonne TYPE de la table (etendu.rs).
pub fn badge_type_chip(ui: &mut Ui, texte: &str, est_video: bool) -> Response {
    let pal = palette_ui(ui);
    let encre = pal.lisible(encre_type_media(est_video));
    let filet = filet_badge_type(pal.bg, encre);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(CHIP_W, CHIP_H), egui::Sense::hover());
    ui.painter().rect_stroke(
        rect,
        egui::Rounding::same(RADIUS),
        egui::Stroke::new(1.0, filet),
    );
    let mut job = egui::text::LayoutJob::default();
    job.append(
        texte,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::monospace(FONT_MONO_MICRO),
            extra_letter_spacing: MONO_TRACKING,
            color: encre,
            ..Default::default()
        },
    );
    let galley = ui.fonts(|f| f.layout_job(job));
    let pos = egui::pos2(
        rect.center().x - galley.size().x / 2.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, encre);
    resp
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
    let pal = palette_ui(ui);
    let couleur = if accent && pal.accent_libre {
        encre_corbeille(&pal)
    } else if accent {
        pal.oxide_label()
    } else {
        ui.visuals().text_color()
    };
    bouton_action_couleur(ui, texte, couleur)
}

/// Même géométrie que `bouton_action` ; encre pastel Bannir (réversible).
pub fn bouton_action_bannir(ui: &mut Ui, texte: &str) -> Response {
    bouton_action_couleur(ui, texte, encre_bannir(&palette_ui(ui)))
}

/// Même géométrie que `bouton_action` ; encre Corbeille (oxyde affirmé).
pub fn bouton_action_corbeille(ui: &mut Ui, texte: &str) -> Response {
    bouton_action_couleur(ui, texte, encre_corbeille(&palette_ui(ui)))
}

fn bouton_action_couleur(ui: &mut Ui, texte: &str, couleur: Color32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(texte).size(FONT_UI_SMALL).color(couleur))
            .min_size(egui::vec2(0.0, ACTION_BTN_H))
            .rounding(egui::Rounding::same(RADIUS)),
    )
}

/// Piste segmentee qui EPOUSE son contenu. La maquette aligne les pistes a
/// GAUCHE et en pose plusieurs sur une meme ligne : il faut donc une piste
/// qui ne reclame que sa propre largeur.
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
    use crate::ds::tokens::COLOR_ERROR;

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
    fn encre_type_media_sable_vid_cyan_img() {
        assert_eq!(encre_type_media(true), MEDIA_VID);
        assert_eq!(encre_type_media(false), MEDIA_IMG);
        assert_ne!(MEDIA_VID, MEDIA_IMG);
    }

    #[test]
    fn filet_badge_type_entre_accent_et_fond_sombre() {
        // Nuit : le filet est plus sombre que l'accent (sable / cyan) et plus
        // clair que le fond — jamais un aplat.
        for pal in [Palette::graphite(), Palette::ardoise()] {
            for accent in [MEDIA_VID, MEDIA_IMG] {
                let filet = filet_badge_type(pal.bg, accent);
                assert!(filet.r() < accent.r());
                assert!(filet.r() > pal.bg.r());
                assert_ne!(filet, accent);
            }
        }
    }

    #[test]
    fn filet_badge_type_suit_la_palette_papier() {
        // Jour : le fond est plus clair que les accents ; le filet remonte
        // vers le papier au lieu de descendre.
        let pal = Palette::papier();
        for accent in [MEDIA_VID, MEDIA_IMG] {
            let filet = filet_badge_type(pal.bg, accent);
            assert!(filet.r() > accent.r());
            assert!(filet.r() < pal.bg.r());
        }
    }

    #[test]
    fn temoin_pause_n_est_pas_lecture() {
        assert_ne!(TemoinEtat::Pause, TemoinEtat::Lecture);
        assert_ne!(TemoinEtat::Pause, TemoinEtat::Eteint);
    }

    #[test]
    fn temoin_noir_eteint_hors_pause() {
        assert_eq!(temoin_noir(false), TemoinEtat::Eteint);
    }

    #[test]
    fn temoin_noir_allume_en_pause() {
        assert_eq!(temoin_noir(true), TemoinEtat::Pause);
    }

    #[test]
    fn temoin_statut_pause_si_running_et_en_pause() {
        assert_eq!(TemoinEtat::statut(true, true), TemoinEtat::Pause);
        assert_eq!(TemoinEtat::statut(true, false), TemoinEtat::Lecture);
        assert_eq!(TemoinEtat::statut(false, true), TemoinEtat::Eteint);
        assert_eq!(TemoinEtat::statut(false, false), TemoinEtat::Eteint);
    }

    #[test]
    fn couleur_led_noir_oxyde_en_pause_ink_muted_au_repos() {
        let pal = Palette::graphite();
        assert_eq!(couleur_led_noir(TemoinEtat::Pause, &pal), pal.oxide);
        assert_eq!(couleur_led_noir(TemoinEtat::Eteint, &pal), pal.ink_muted);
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

    #[test]
    fn glyphe_favori_or_au_repos_case_or_enclenchee() {
        let chrome = Color32::from_rgb(34, 37, 40);
        let filet_neutre = egui::Stroke::new(1.0, Color32::from_rgb(49, 53, 58));
        let pal = Palette::graphite();
        let (_, _, encre) =
            couleurs_glyphe(false, TeinteGlyphe::Favori, &pal, chrome, filet_neutre);
        assert_eq!(encre, FAVORI);
        let (fond, filet, encre_on) =
            couleurs_glyphe(true, TeinteGlyphe::Favori, &pal, chrome, filet_neutre);
        assert_eq!(encre_on, Color32::WHITE);
        assert_eq!(filet.color, FAVORI);
        assert_ne!(fond, chrome);
        assert_ne!(fond, FAVORI);
    }

    #[test]
    fn glyphe_ban_pastel_au_repos_case_teintee_enclenchee() {
        let chrome = Color32::from_rgb(34, 37, 40);
        let filet_neutre = egui::Stroke::new(1.0, Color32::from_rgb(49, 53, 58));
        let pal = Palette::graphite();
        let ban = encre_bannir(&pal);
        let (_, _, encre) = couleurs_glyphe(false, TeinteGlyphe::Ban, &pal, chrome, filet_neutre);
        assert_eq!(encre, ban);
        assert_ne!(encre, COLOR_ERROR);
        let (fond, filet, encre_on) =
            couleurs_glyphe(true, TeinteGlyphe::Ban, &pal, chrome, filet_neutre);
        assert_eq!(encre_on, Color32::WHITE);
        assert_eq!(filet.color, ban);
        assert_ne!(fond, chrome);
        assert_ne!(
            accent_glyphe(TeinteGlyphe::Favori, &pal),
            accent_glyphe(TeinteGlyphe::Ban, &pal)
        );
    }

    fn chroma(c: Color32) -> u16 {
        let mx = u16::from(c.r().max(c.g()).max(c.b()));
        let mn = u16::from(c.r().min(c.g()).min(c.b()));
        mx - mn
    }

    #[test]
    fn encre_bannir_distincte_erreur_et_corbeille() {
        for pal in [Palette::graphite(), Palette::papier(), Palette::ardoise()] {
            let ban = encre_bannir(&pal);
            let cor = encre_corbeille(&pal);
            assert_ne!(ban, COLOR_ERROR);
            assert_ne!(cor, COLOR_ERROR);
            assert_ne!(ban, cor);
            assert_ne!(ban, FAVORI);
            assert_ne!(cor, FAVORI);
            assert_eq!(accent_glyphe(TeinteGlyphe::Ban, &pal), ban);
            assert!(
                chroma(cor) > chroma(ban),
                "corbeille plus chromatique que bannir"
            );
            assert!(
                chroma(COLOR_ERROR) > chroma(cor),
                "erreur plus chromatique que corbeille"
            );
        }
    }
}
