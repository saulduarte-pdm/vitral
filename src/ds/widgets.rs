use egui::{Color32, Response, RichText, Ui};

use crate::ds::icons::Icon;
use crate::ds::palette::{encre_faible, palette_ui};
use crate::ds::tokens::{
    BANDE_TITRE_GAP, BANDE_TITRE_SIZE, BANDE_TITRE_TRACKING, BTN_H_LG, BTN_H_MD, COLOR_EMPTY,
    COLOR_ERROR, COLOR_WARNING, FONT_BODY, FONT_BUTTON, FONT_UI_SMALL, LABEL_SLOT_W, PIED_BTN,
    PRIMARY, PRIMARY_ACTIVE, PRIMARY_HOVER, PRIMARY_INERTE, RADIUS, TEXT_SUR_PRIMARY_INERTE,
};

/// Libelle fort dans un slot de largeur fixe `LABEL_SLOT_W`, aligne a gauche et
/// centre verticalement sur `row_h`, peint directement (voir le corps de la
/// fonction : rectangle a taille EXACTE, jamais elargi par le rendu du texte).
/// Le texte est descendu de `size * tweak` sous le centrage geometrique
/// (compensation OPTIQUE). Les deux valeurs en place chez les appelants (0.15
/// pour la carte Prolonger, 0.55 pour la carte Theme) ont ete calibrees
/// visuellement contre la police employee jusqu'au lot F1, puis revalidees
/// visuellement apres le passage a la pile Proportional : elles sont
/// conservees.
pub fn label_slot(ui: &mut Ui, text: &str, size: f32, row_h: f32, tweak: f32) {
    // Rectangle a taille EXACTE + dessin direct du texte : contrairement a un
    // sous-layout, le slot ne peut jamais s'elargir avec le rendu du texte
    // (sinon la colonne suivante bouge d'une ligne a l'autre selon le DPI).
    let (rect, _) = ui.allocate_exact_size(egui::vec2(LABEL_SLOT_W, row_h), egui::Sense::hover());
    let color = ui.visuals().strong_text_color();
    let font_id = egui::FontId::proportional(size);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font_id, color);
    let y = rect.top() + ((row_h - galley.size().y) / 2.0 + size * tweak).max(0.0);
    ui.painter()
        .galley(egui::pos2(rect.left(), y), galley, color);
}

/// Elide `s` par la gauche en se basant sur un budget en pixels.
///
/// Semantique :
///   - si `measure(s) <= max_w`, retourne s inchange.
///   - sinon retourne "\u{2026}" (ELLIPSIS) suivi du plus long SUFFIXE de `s`
///     tel que la chaine complete (ellipsis comprise) mesure <= max_w.
///   - si meme l'ellipsis seule depasse max_w, retourne l'ellipsis seule.
///
/// Implementation par recherche binaire sur les indices de char (O(log n) appels
/// a `measure`). Les frontieres sont toujours des limites de chars UTF-8 : pas
/// de panic sur les chaines multi-octets.
pub fn elide_start_px(s: &str, max_w: f32, measure: &dyn Fn(&str) -> f32) -> String {
    if measure(s) <= max_w {
        return s.to_string();
    }
    // Collecte les indices d'octets correspondant a chaque debut de char.
    // Ces indices servent a decouper s sans jamais couper au milieu d'un codepoint.
    let char_starts: Vec<usize> = s.char_indices().map(|(b, _)| b).collect();
    let n = char_starts.len();
    // L'ellipsis seule constitue le cas degenere : on ne peut pas faire moins.
    let ellipsis = "\u{2026}";
    if measure(ellipsis) > max_w {
        return ellipsis.to_string();
    }
    // Recherche binaire : on cherche le plus grand nombre de chars a conserver
    // (depuis la fin de s) tel que `ellipsis + suffixe` tienne dans max_w.
    // `lo` = nb de chars gardes connu trop court (ou nul), `hi` = trop long.
    let mut lo = 0usize; // 0 chars gardes => juste l'ellipsis, on sait que ca tient
    let mut hi = n; // n chars gardes => la chaine entiere, on sait que ca depasse
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        // Indice d'octet du premier char du suffixe quand on garde `mid` chars.
        let byte_start = char_starts[n - mid];
        let candidate = format!("{}{}", ellipsis, &s[byte_start..]);
        if measure(&candidate) <= max_w {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if lo == 0 {
        ellipsis.to_string()
    } else {
        let byte_start = char_starts[n - lo];
        format!("{}{}", ellipsis, &s[byte_start..])
    }
}

/// Label affichant un texte elide en pixels, avec `tooltip` au survol
/// (typiquement le chemin complet du fichier).
/// N'utilise PAS `Label::truncate()` : ce flag provoque une boucle de repaint
/// permanente (piege documente, cf. section dossiers de ui.rs).
/// Utilise a la place `elide_start_px` avec la mesure reelle de la police Body.
pub fn label_elide_px(ui: &mut egui::Ui, full: &str, tooltip: &str) -> egui::Response {
    let font_id = egui::TextStyle::Body.resolve(ui.style());
    let available = ui.available_width();
    let text = {
        let font_id_clone = font_id.clone();
        let text_owned = full.to_owned();
        let w = ui.fonts(|f| {
            f.layout_no_wrap(text_owned, font_id_clone, egui::Color32::PLACEHOLDER)
                .size()
                .x
        });
        if w <= available {
            full.to_string()
        } else {
            let font_id_clone2 = font_id.clone();
            elide_start_px(full, available, &|s: &str| {
                ui.fonts(|f| {
                    f.layout_no_wrap(
                        s.to_owned(),
                        font_id_clone2.clone(),
                        egui::Color32::PLACEHOLDER,
                    )
                    .size()
                    .x
                })
            })
        }
    };
    ui.label(text).on_hover_text(tooltip)
}

/// Variante attenuee de `label_elide_px` : meme taille que le corps, couleur faible.
/// `TextStyle::Small` est enregistre sur TEXT_SMALL, alias de FONT_BODY : la
/// distinction ne tient plus qu'a la couleur.
/// Mesure la largeur avec la police Small pour que l'elision corresponde au rendu.
/// N'utilise PAS `Label::truncate()` (piege repaint, cf. label_elide_px).
pub fn label_elide_px_weak(ui: &mut egui::Ui, full: &str, tooltip: &str) -> egui::Response {
    let font_id = egui::TextStyle::Small.resolve(ui.style());
    let available = ui.available_width();
    let weak_color = encre_faible(ui);
    let text = {
        let font_id_clone = font_id.clone();
        let text_owned = full.to_owned();
        let w = ui.fonts(|f| {
            f.layout_no_wrap(text_owned, font_id_clone, egui::Color32::PLACEHOLDER)
                .size()
                .x
        });
        if w <= available {
            full.to_string()
        } else {
            let font_id_clone2 = font_id.clone();
            elide_start_px(full, available, &|s: &str| {
                ui.fonts(|f| {
                    f.layout_no_wrap(
                        s.to_owned(),
                        font_id_clone2.clone(),
                        egui::Color32::PLACEHOLDER,
                    )
                    .size()
                    .x
                })
            })
        }
    };
    ui.label(egui::RichText::new(text).small().color(weak_color))
        .on_hover_text(tooltip)
}

/// Elide `s` par la DROITE en se basant sur un budget en pixels : le contraire
/// de `elide_start_px`, qui garde la fin (chemins de fichier). Un message de
/// statut se lit par le debut, c'est donc la queue qui saute.
///
/// Semantique :
///   - si `measure(s) <= max_w`, retourne s inchange ;
///   - sinon retourne le plus long PREFIXE de `s` suivi de "\u{2026}" tel que
///     la chaine complete mesure <= max_w ;
///   - si meme l'ellipsis seule depasse max_w, retourne l'ellipsis seule.
///
/// Recherche binaire sur les indices de char : jamais de coupe au milieu d'un
/// codepoint UTF-8 (les messages sont traduits en 6 langues, dont HI et ZH).
pub fn elide_fin_px(s: &str, max_w: f32, measure: &dyn Fn(&str) -> f32) -> String {
    if measure(s) <= max_w {
        return s.to_string();
    }
    let char_starts: Vec<usize> = s.char_indices().map(|(b, _)| b).collect();
    let n = char_starts.len();
    let ellipsis = "\u{2026}";
    if measure(ellipsis) > max_w {
        return ellipsis.to_string();
    }
    // `lo` = nb de chars gardes qui tient, `hi` = nb qui depasse.
    let mut lo = 0usize;
    let mut hi = n;
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        let byte_end = char_starts[mid];
        let candidate = format!("{}{}", &s[..byte_end], ellipsis);
        if measure(&candidate) <= max_w {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if lo == 0 {
        ellipsis.to_string()
    } else {
        format!("{}{}", &s[..char_starts[lo]], ellipsis)
    }
}

/// Ligne de message de la console (P0-1, « statut vivant »).
///
/// Temoin 7 px colore par la severite, puis le message elide par la fin, le
/// texte complet en infobulle. La ligne n'existe pas quand `texte` est vide :
/// pas de bandeau fantome, la fenetre ne reserve aucune hauteur.
///
/// `nom_accessible` porte la cle i18n `StatusLigne` : le lecteur d'ecran
/// annonce le role de la ligne, l'infobulle donne le message.
pub fn ligne_statut(
    ui: &mut Ui,
    texte: &str,
    couleur_temoin: Color32,
    encre: Color32,
    nom_accessible: &str,
) {
    if texte.is_empty() {
        return;
    }
    let reponse = ui
        .horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.spacing_mut().item_spacing.x = LIGNE_STATUT_GAP;
            crate::ds::regie::temoin_couleur(ui, couleur_temoin);
            let font_id = egui::FontId::proportional(FONT_UI_SMALL);
            let dispo = (ui.available_width() - LIGNE_STATUT_GAP).max(0.0);
            let affiche = elide_fin_px(texte, dispo, &|s: &str| {
                ui.fonts(|f| {
                    f.layout_no_wrap(s.to_owned(), font_id.clone(), Color32::PLACEHOLDER)
                        .size()
                        .x
                })
            });
            ui.label(RichText::new(affiche).size(FONT_UI_SMALL).color(encre))
                .on_hover_text(texte);
        })
        .response;
    let nom = nom_accessible.to_owned();
    reponse.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, nom.clone()));
}

/// Variante de `ligne_statut` avec une action inline (P0-5, « cycle epuise »).
///
/// Meme rendu que `ligne_statut` (temoin colore + libelle elide par la fin,
/// meme `FONT_UI_SMALL`, meme `LIGNE_STATUT_GAP`, meme `widget_info`
/// accessible), mais reserve d'abord la largeur du bouton a droite : le
/// budget d'elision du texte tient compte de la place prise par le bouton,
/// qui lui ne s'elide jamais et ne deborde jamais de la ligne. Le bouton
/// reprend l'apparence des petits boutons de la console (voir le bouton
/// « Reinitialiser le cycle » du pied etendu). Retourne `true` uniquement a
/// la frame ou le bouton est clique.
pub fn ligne_statut_action(
    ui: &mut Ui,
    texte: &str,
    couleur_temoin: Color32,
    encre: Color32,
    nom_accessible: &str,
    libelle_bouton: &str,
) -> bool {
    if texte.is_empty() {
        return false;
    }
    let mut clique = false;
    let reponse = ui
        .horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.spacing_mut().item_spacing.x = LIGNE_STATUT_GAP;
            crate::ds::regie::temoin_couleur(ui, couleur_temoin);
            let font_id = egui::FontId::proportional(FONT_UI_SMALL);
            let mesure = |s: &str| {
                ui.fonts(|f| {
                    f.layout_no_wrap(s.to_owned(), font_id.clone(), Color32::PLACEHOLDER)
                        .size()
                        .x
                })
            };
            // Largeur du bouton reservee AVANT l'elision du texte : le
            // bouton ne s'elide jamais, seul le message cede la place.
            let btn_texte_w = mesure(libelle_bouton);
            let btn_w = btn_texte_w + ui.spacing().button_padding.x * 2.0;
            let dispo = (ui.available_width() - LIGNE_STATUT_GAP - btn_w).max(0.0);
            let affiche = elide_fin_px(texte, dispo, &mesure);
            ui.label(RichText::new(affiche).size(FONT_UI_SMALL).color(encre))
                .on_hover_text(texte);
            if ui
                .add(
                    egui::Button::new(RichText::new(libelle_bouton).size(FONT_UI_SMALL))
                        .min_size(egui::vec2(btn_w, BTN_H_MD))
                        .rounding(egui::Rounding::same(RADIUS)),
                )
                .on_hover_text(libelle_bouton)
                .clicked()
            {
                clique = true;
            }
        })
        .response;
    let nom = nom_accessible.to_owned();
    reponse.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, nom.clone()));
    clique
}

/// Ecart entre le temoin de la ligne de statut et son message.
const LIGNE_STATUT_GAP: f32 = 6.0;

/// Semantic status kind for colored labels.
pub enum StatusKind {
    /// Plus construit depuis que la carte Raccourcis peint elle-meme sa
    /// colonne de combinaisons (encre COLOR_ERROR sur un libelle dimensionne).
    /// Reserve comme ses voisins : le PRD exclut la chasse au code mort.
    #[allow(dead_code)]
    Error,
    Warning,
    Empty,
}

/// Colored label whose color is determined by semantic status kind.
pub fn status_label(ui: &mut Ui, text: &str, kind: StatusKind) -> Response {
    let color = match kind {
        StatusKind::Error => COLOR_ERROR,
        StatusKind::Warning => COLOR_WARNING,
        StatusKind::Empty => COLOR_EMPTY,
    };
    ui.colored_label(palette_ui(ui).lisible(color), text)
}

/// Bouton plein en couleur primaire (orange), texte blanc. Hierarchie primaire lecture.
#[allow(dead_code)]
pub fn button_primary(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Button::new(RichText::new(text).color(egui::Color32::WHITE)).fill(PRIMARY))
}

/// Variante compacte de `button_utility`. Taille small.
pub fn small_button_utility(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(text)
            .small()
            .rounding(egui::Rounding::same(RADIUS)),
    )
}

/// Bouton danger compact : fond secondaire du theme, texte en COLOR_ERROR. Taille small.
pub fn small_button_danger(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(palette_ui(ui).lisible(COLOR_ERROR))).small(),
    )
}

/// Button whose label flips between `label_on` (when `active`) and `label_off`.
/// Returns `true` when clicked. Caller is responsible for toggling state.
/// Rendu en primaire (fond ACCENT, texte blanc) — sert au bouton Demarrer/Arreter.
#[allow(dead_code)]
pub fn toggle_button(ui: &mut Ui, active: bool, label_on: &str, label_off: &str) -> bool {
    let label = if active { label_on } else { label_off };
    button_primary(ui, label).clicked()
}

/// Checkbox that signals whether the value changed (caller handles side effects).
pub fn setting_checkbox(ui: &mut Ui, value: &mut bool, label: &str) -> bool {
    ui.checkbox(value, label).changed()
}

/// Chip de statistique : fond faint_bg_color (SURFACE en sombre, gris clair en
/// clair), coins RADIUS, largeur IMPOSEE `w`
/// (marges comprises), contenu "valeur + libelle" centre horizontalement.
/// La valeur est en couleur forte (ou `value_color` si fourni), le libelle en
/// couleur de texte normale. Le texte est une seule galley (LayoutJob) pour un
/// centrage exact et une hauteur identique entre chips, a `FONT_BODY` (echelle
/// a trois valeurs, critere de succes 7 du PRD : la chip etait a TEXT_BODY, 18,
/// jusqu'au 2026-08-20 -- une chip de statut est du corps, pas un titre).
pub fn stat_chip(ui: &mut Ui, value: &str, label: &str, value_color: Option<Color32>, w: f32) {
    const MARGIN_X: f32 = 10.0;
    let value_fg = value_color.unwrap_or_else(|| ui.visuals().strong_text_color());
    let label_fg = ui.visuals().text_color();
    let font = egui::FontId::proportional(FONT_BODY);
    let mut job = egui::text::LayoutJob::default();
    job.append(
        value,
        0.0,
        egui::TextFormat {
            font_id: font.clone(),
            color: value_fg,
            ..Default::default()
        },
    );
    job.append(
        label,
        5.0,
        egui::TextFormat {
            font_id: font,
            color: label_fg,
            ..Default::default()
        },
    );
    let galley = ui.fonts(|f| f.layout_job(job));
    egui::Frame::none()
        .fill(ui.visuals().faint_bg_color)
        .rounding(egui::Rounding::same(RADIUS))
        .inner_margin(egui::Margin::symmetric(MARGIN_X, 6.0))
        .show(ui, |ui| {
            let inner_w = (w - MARGIN_X * 2.0).max(galley.size().x);
            ui.set_min_width(inner_w);
            ui.horizontal(|ui| {
                ui.add_space(((inner_w - galley.size().x) / 2.0).max(0.0));
                ui.label(galley);
            });
        });
}

/// Bouton taille explicite (w, h) en couleur primaire (orange), texte blanc centre.
/// Coins arrondis RADIUS. Modelise sur button_neutral_sized.
///
/// Plus consomme depuis la reprise design du 2026-08-20 (critere de succes 6 du
/// PRD) : son seul appelant etait "Ajouter un dossier" (`ui_central.rs`), passe
/// a `button_utility_sized` parce que l'orange est reserve a Demarrer/Arreter.
/// Conserve comme ses voisins : le PRD exclut la chasse au code mort.
#[allow(dead_code)]
pub fn button_primary_sized(ui: &mut Ui, text: impl Into<egui::WidgetText>, w: f32) -> Response {
    let bouton = egui::Button::new(text)
        .fill(PRIMARY)
        .min_size(egui::vec2(w, BTN_H_MD))
        .rounding(egui::Rounding::same(RADIUS));
    add_button_centered(ui, w, BTN_H_MD, bouton)
}

/// Bouton taille explicite (w, h), chrome du theme, texte centre.
/// Coins arrondis RADIUS. Modelise sur button_neutral_sized.
pub fn button_utility_sized(ui: &mut Ui, text: impl Into<egui::WidgetText>, w: f32) -> Response {
    let bouton = egui::Button::new(text)
        .min_size(egui::vec2(w, BTN_H_MD))
        .rounding(egui::Rounding::same(RADIUS));
    add_button_centered(ui, w, BTN_H_MD, bouton)
}

/// Bouton taille explicite (w, BTN_H_MD) en couleur d'erreur (rouge), texte
/// blanc centre a `FONT_BUTTON` (echelle a trois valeurs, critere de succes 7
/// du PRD : le texte etait agrandi a TEXT_BTN_FULL jusqu'au 2026-08-20). Coins
/// arrondis RADIUS. Modelise sur button_primary_sized ; reserve aux
/// actions de sortie (Quitter en vue etendue).
#[allow(dead_code)]
pub fn button_danger_sized(ui: &mut Ui, text: &str, w: f32) -> Response {
    let bouton = egui::Button::new(
        RichText::new(text)
            .size(FONT_BUTTON)
            .color(egui::Color32::WHITE),
    )
    .fill(COLOR_ERROR)
    .min_size(egui::vec2(w, BTN_H_MD))
    .rounding(egui::Rounding::same(RADIUS));
    add_button_centered(ui, w, BTN_H_MD, bouton)
}

/// Conteneur carte a fond legerement plus clair que le fond de fenetre,
/// coins arrondis RADIUS, marge interne 12 px, occupant toute la largeur
/// disponible. Suit le theme (clair ou sombre) via faint_bg_color.
pub fn card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    let fill = ui.visuals().faint_bg_color;
    egui::Frame::none()
        .fill(fill)
        .rounding(egui::Rounding::same(RADIUS))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

/// Largeur mini de la valeur numerique de l'intervalle (3 chiffres tabulaires).
pub const PASTILLE_INTERVALLE_W: f32 = 38.0;

/// Largeur mini du cluster ACTIONS d'une ligne de revue (maquette).
pub const ACTIONS_REVUE_MIN_W: f32 = 204.0;

/// Largeur du champ intervalle : galley + marge, jamais sous 38 px.
pub fn largeur_valeur_intervalle(galley_w: f32) -> f32 {
    (galley_w + 10.0).max(PASTILLE_INTERVALLE_W)
}

/// Largeur du cluster ACTIONS : au moins 204 px, plus si les libelles l'exigent.
pub fn largeur_cluster_actions(needed: f32) -> f32 {
    ACTIONS_REVUE_MIN_W.max(needed)
}

/// Bande de régie : filet hairline, pleine largeur, fond `fill`.
fn bande_fill(ui: &mut egui::Ui, fill: Color32, add_contents: impl FnOnce(&mut egui::Ui)) {
    let pal = palette_ui(ui);
    egui::Frame::none()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, pal.hairline))
        .rounding(egui::Rounding::same(RADIUS))
        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui);
        });
}

/// Puits (wells, table) : fond page, plus sombre que la bande statut.
pub fn bande(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    bande_fill(ui, ui.visuals().extreme_bg_color, add_contents);
}

/// Bande statut (maquette : surface #15171A, hauteur ~30 px).
pub fn bande_surface(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    bande_fill(ui, palette_ui(ui).surface, add_contents);
}

/// Titre de bande paramètres (mono, tracking, ink-muted), hors du cadre.
pub fn titre_bande(ui: &mut egui::Ui, texte: &str) {
    let pal = palette_ui(ui);
    ui.label(
        egui::RichText::new(texte)
            .size(BANDE_TITRE_SIZE)
            .strong()
            .monospace()
            .extra_letter_spacing(BANDE_TITRE_TRACKING)
            .color(pal.ink_muted),
    );
}

/// Section paramètres : titre au-dessus du filet, contenu dans le cadre.
pub fn bande_section(ui: &mut egui::Ui, titre: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    titre_bande(ui, titre);
    ui.add_space(BANDE_TITRE_GAP);
    bande(ui, add_contents);
}

/// Pastille intervalle : libelle nowrap + valeur mono tabulaire (min 38 px).
#[allow(dead_code)]
pub fn pastille_intervalle(ui: &mut egui::Ui, label: &str, n: u64) -> egui::Response {
    ui.horizontal(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        ui.add(egui::Label::new(label).wrap_mode(egui::TextWrapMode::Extend));
        let h = ui.spacing().interact_size.y;
        ui.add_sized(
            [PASTILLE_INTERVALLE_W, h],
            egui::Label::new(
                egui::RichText::new(format!("{n}")).font(egui::FontId::monospace(FONT_BODY)),
            )
            .wrap_mode(egui::TextWrapMode::Extend),
        )
    })
    .inner
}

/// Ajoute un bouton dans une zone (w, h) au contenu CENTRE.
/// PIEGE EGUI : Button aligne son texte sur le layout parent (gauche en layout
/// vertical) ; centered_and_justified force le centrage quel que soit le parent.
pub fn add_button_centered(ui: &mut Ui, w: f32, h: f32, bouton: egui::Button<'_>) -> Response {
    ui.allocate_ui_with_layout(
        egui::vec2(w, h),
        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
        |ui| ui.add(bouton),
    )
    .inner
}

/// Bouton pleine largeur en couleur primaire (orange), glyphe Lucide + texte
/// blanc centre (FONT_BUTTON : Demarrer/Arreter, action centrale).
/// Hauteur BTN_H_LG, coins arrondis RADIUS.
/// Peint a la main : dans une galley unique le glyphe Lucide suit ses propres
/// metriques de fonte et flotte trop haut par rapport au texte ; ici il est
/// descendu de `GLYPH_PRIMARY_DY` (compensation OPTIQUE calibree visuellement,
/// meme principe que le tweak de label_slot) pour que son bas s'aligne
/// sur celui des lettres.
const GLYPH_PRIMARY_DY: f32 = 3.0;

/// Couleur de fond du bouton primaire selon son etat d'interaction.
///
/// Fonction pure (testable) : le bouton etant peint a la main, il ne beneficie
/// pas de `style.interact()` et doit choisir sa nuance lui-meme. L'etat
/// enfonce prime sur le survol (un bouton enfonce est toujours survole), et
/// l'etat inerte prime sur tout : pendant l'action lourde le bouton ne doit
/// donner aucun signal d'interactivite.
pub fn couleur_bouton_primaire(actif: bool, survole: bool, enfonce: bool) -> Color32 {
    if !actif {
        PRIMARY_INERTE
    } else if enfonce {
        PRIMARY_ACTIVE
    } else if survole {
        PRIMARY_HOVER
    } else {
        PRIMARY
    }
}

/// `actif = false` : rendu eteint, aucun clic capte (action lourde en cours).
#[allow(dead_code)]
pub fn button_primary_full(ui: &mut Ui, glyph: char, text: &str, actif: bool) -> Response {
    let w = ui.available_width();
    let sense = if actif {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(w, BTN_H_LG), sense);
    // Main au survol : premier signal que la zone est cliquable, avant meme
    // l'appui.
    let response = if actif {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    if ui.is_rect_visible(rect) {
        let fond = couleur_bouton_primaire(
            actif,
            response.hovered(),
            response.is_pointer_button_down_on(),
        );
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(RADIUS), fond);
        let font = egui::FontId::proportional(FONT_BUTTON);
        let couleur_texte = if actif {
            egui::Color32::WHITE
        } else {
            TEXT_SUR_PRIMARY_INERTE
        };
        let g_text = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font.clone(), couleur_texte);
        let g_glyph = ui
            .painter()
            .layout_no_wrap(glyph.to_string(), font, couleur_texte);
        let gap = 8.0;
        let total_w = g_glyph.size().x + gap + g_text.size().x;
        let x = rect.center().x - total_w / 2.0;
        let glyph_pos = egui::pos2(
            x,
            rect.center().y - g_glyph.size().y / 2.0 + GLYPH_PRIMARY_DY,
        );
        let glyph_w = g_glyph.size().x;
        ui.painter().galley(glyph_pos, g_glyph, couleur_texte);
        let text_pos = egui::pos2(x + glyph_w + gap, rect.center().y - g_text.size().y / 2.0);
        ui.painter().galley(text_pos, g_text, couleur_texte);
    }
    response
}

/// Bouton pleine largeur, chrome du theme, texte centre.
/// Hauteur minimale BTN_H_LG, coins arrondis RADIUS.
#[allow(dead_code)]
pub fn button_utility_full(ui: &mut Ui, text: &str) -> Response {
    let w = ui.available_width();
    let bouton = egui::Button::new(text)
        .min_size(egui::vec2(w, BTN_H_LG))
        .rounding(egui::Rounding::same(RADIUS));
    add_button_centered(ui, w, BTN_H_LG, bouton)
}

/// Bouton au fond par defaut du theme, texte centre, taille explicite (w, h).
/// Accepte un WidgetText pour permettre des RichText ou LayoutJob (icone + texte).
/// Coins arrondis RADIUS.
pub fn button_neutral_sized(
    ui: &mut Ui,
    text: impl Into<egui::WidgetText>,
    w: f32,
    h: f32,
) -> Response {
    let bouton = egui::Button::new(text)
        .min_size(egui::vec2(w, h))
        .rounding(egui::Rounding::same(RADIUS));
    add_button_centered(ui, w, h, bouton)
}

/// Bouton neutre a contenu (icone bitmap optionnelle + texte) CENTRE, peint a la
/// main. PIEGE EGUI : `Button::image_and_text` peint toujours son contenu a gauche
/// quel que soit le layout parent ; ce widget centre reellement icone + texte.
/// `glyph` : glyphe Lucide optionnel peint avant le texte dans sa propre couleur
/// (le texte du bouton reste dans la couleur du theme).
/// `enabled = false` : rendu attenue, aucun clic.
pub fn button_icon_text_centered(
    ui: &mut Ui,
    w: f32,
    h: f32,
    icon: Option<egui::load::SizedTexture>,
    glyph: Option<(char, Color32)>,
    text: &str,
    enabled: bool,
) -> Response {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    if ui.is_rect_visible(rect) {
        // Couleurs copiees en locales pour liberer l'emprunt du style.
        let (bg, txt_color) = {
            let style = ui.style();
            if enabled {
                let v = style.interact(&response);
                (v.weak_bg_fill, v.text_color())
            } else {
                (
                    style.visuals.widgets.noninteractive.weak_bg_fill,
                    style.visuals.weak_text_color(),
                )
            }
        };
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(RADIUS), bg);
        let font_id = egui::TextStyle::Button.resolve(ui.style());
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font_id.clone(), txt_color);
        let gap = 6.0;
        // Glyphe colore : galley separee pour garder le texte dans la couleur
        // du theme. Desactive = meme attenuation que le texte.
        let glyph_galley = glyph.map(|(c, color)| {
            let color = if enabled {
                color
            } else {
                ui.style().visuals.weak_text_color()
            };
            ui.painter().layout_no_wrap(c.to_string(), font_id, color)
        });
        // Le gap ne compte que s'il reste du contenu a droite : sans cela un
        // bouton icone seule (texte vide) serait decale de gap/2 a gauche du
        // centre.
        let suite_icon = glyph_galley.is_some() || !text.is_empty();
        let icon_total = icon
            .map(|t| t.size.x + if suite_icon { gap } else { 0.0 })
            .unwrap_or(0.0);
        let glyph_total = glyph_galley
            .as_ref()
            .map(|g| g.size().x + if text.is_empty() { 0.0 } else { gap })
            .unwrap_or(0.0);
        let total_w = icon_total + glyph_total + galley.size().x;
        let mut x = rect.center().x - total_w / 2.0;
        if let Some(t) = icon {
            let img_rect = egui::Rect::from_center_size(
                egui::pos2(x + t.size.x / 2.0, rect.center().y),
                t.size,
            );
            egui::Image::new(t).paint_at(ui, img_rect);
            x += t.size.x + gap;
        }
        if let Some(g) = glyph_galley {
            let g_pos = egui::pos2(x, rect.center().y - g.size().y / 2.0);
            let g_w = g.size().x;
            // La couleur est deja portee par la galley : le parametre couleur
            // du painter ne sert que de secours.
            let couleur = g.job.sections[0].format.color;
            ui.painter().galley(g_pos, g, couleur);
            x += g_w + gap;
        }
        let text_pos = egui::pos2(x, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley, txt_color);
    }
    response
}

/// Bouton carre icone du pied (rayon RADIUS, hover via style egui).
pub fn bouton_icone_pied(ui: &mut Ui, glyphe: char) -> Response {
    let bouton = egui::Button::new(glyphe.to_string())
        .min_size(egui::vec2(PIED_BTN, PIED_BTN))
        .rounding(egui::Rounding::same(RADIUS));
    ui.add(bouton)
}

/// Bascule compact ↔ etendu (double fleche, tooltip cible).
pub fn bouton_basculer_vue_pied(ui: &mut Ui, tip: &str) -> Response {
    bouton_icone_pied(ui, char::from(Icon::ArrowLeftRight)).on_hover_text(tip)
}

/// Engrenage ouvrant Parametres.
pub fn bouton_parametres_pied(ui: &mut Ui, tip: &str) -> Response {
    bouton_icone_pied(ui, char::from(Icon::Settings)).on_hover_text(tip)
}

#[cfg(test)]
mod tests_couleur_bouton_primaire {
    use super::couleur_bouton_primaire;
    use crate::ds::tokens::{PRIMARY, PRIMARY_ACTIVE, PRIMARY_HOVER, PRIMARY_INERTE};

    #[test]
    fn au_repos_couleur_primaire() {
        assert_eq!(couleur_bouton_primaire(true, false, false), PRIMARY);
    }

    #[test]
    fn survol_eclaircit() {
        assert_eq!(couleur_bouton_primaire(true, true, false), PRIMARY_HOVER);
    }

    #[test]
    fn enfonce_assombrit_et_prime_sur_le_survol() {
        // Un bouton enfonce est toujours survole : l'etat enfonce doit gagner,
        // sinon l'appui ne se voit pas.
        assert_eq!(couleur_bouton_primaire(true, true, true), PRIMARY_ACTIVE);
    }

    #[test]
    fn inerte_ignore_survol_et_appui() {
        // Pendant l'action lourde le bouton ne repond plus : il ne doit donner
        // aucun signal d'interactivite, meme sous le curseur.
        assert_eq!(couleur_bouton_primaire(false, false, false), PRIMARY_INERTE);
        assert_eq!(couleur_bouton_primaire(false, true, false), PRIMARY_INERTE);
        assert_eq!(couleur_bouton_primaire(false, true, true), PRIMARY_INERTE);
    }
}

#[cfg(test)]
mod tests {
    use super::{elide_fin_px, elide_start_px};

    // Closure de mesure factice : largeur = nombre de chars * 10.0
    fn mesure(s: &str) -> f32 {
        s.chars().count() as f32 * 10.0
    }

    #[test]
    fn elide_fin_inchange_si_assez_court() {
        assert_eq!(elide_fin_px("abc", 30.0, &mesure), "abc");
    }

    #[test]
    fn elide_fin_garde_le_debut() {
        // mesure = 10 px par char, ellipsis comprise.
        let r = elide_fin_px("abcdefgh", 40.0, &mesure);
        assert_eq!(r, "abc\u{2026}");
    }

    #[test]
    fn elide_fin_multibyte_sans_panic() {
        let s = "फ़ोल्डरों का विश्लेषण हो रहा है";
        let r = elide_fin_px(s, 50.0, &mesure);
        assert!(r.ends_with('\u{2026}'));
        assert!(s.starts_with(r.trim_end_matches('\u{2026}')));
    }

    #[test]
    fn elide_fin_budget_minuscule_retourne_ellipsis_seule() {
        assert_eq!(elide_fin_px("abcdef", 5.0, &mesure), "\u{2026}");
        assert_eq!(elide_fin_px("abcdef", 10.0, &mesure), "\u{2026}");
    }

    #[test]
    fn elide_px_inchange_si_assez_court() {
        // "abc" = 3 chars = 30.0, budget 50.0 -> retourne intact
        assert_eq!(elide_start_px("abc", 50.0, &mesure), "abc");
    }

    #[test]
    fn elide_px_inchange_exactement_la_limite() {
        // "abcde" = 5 chars = 50.0, budget 50.0 -> retourne intact
        assert_eq!(elide_start_px("abcde", 50.0, &mesure), "abcde");
    }

    #[test]
    fn elide_px_tronque_garde_la_fin() {
        // "0123456789ABCDEF" = 16 chars = 160.0, budget 60.0
        // ellipsis = 1 char = 10.0, reste 50.0 -> 5 chars de la fin = "BCDEF"
        // resultat = "\u{2026}BCDEF" = 6 chars = 60.0
        let result = elide_start_px("0123456789ABCDEF", 60.0, &mesure);
        assert_eq!(result, "\u{2026}BCDEF");
    }

    #[test]
    fn elide_px_multibyte_sans_panic() {
        // Chaine avec accents et ideogrammes : "cafe\u{00e9}中文" (7 chars).
        // Chaque char compte pour 10.0. Budget 40.0 : ellipsis (10) + 3 chars = 40.
        // On garde les 3 derniers chars de la fin.
        let s = "cafe\u{00e9}\u{4e2d}\u{6587}"; // "cafézhong wen"
        let result = elide_start_px(s, 40.0, &mesure);
        // 7 chars totaux, budget 40 -> ellipsis + 3 derniers
        // Les 3 derniers chars : '\u{00e9}', '\u{4e2d}', '\u{6587}'
        // Mais d'abord verifions que ca ne panique pas, puis le contenu.
        assert!(result.starts_with('\u{2026}'));
        // La chaine resultat doit mesurer <= 40.0
        assert!(mesure(&result) <= 40.0);
        // Et elle doit etre plus longue que juste l'ellipsis (on a place des chars)
        assert!(result.chars().count() > 1);
    }

    #[test]
    fn elide_px_budget_minuscule_retourne_ellipsis_seule() {
        // Budget trop petit meme pour ellipsis + 1 char : retourne juste l'ellipsis.
        // ellipsis = 1 char = 10.0, budget 5.0 -> retourne "\u{2026}"
        let result = elide_start_px("abcdef", 5.0, &mesure);
        assert_eq!(result, "\u{2026}");
    }

    #[test]
    fn elide_px_budget_exactement_ellipsis() {
        // Budget = 10.0 = exactement l'ellipsis. Retourne l'ellipsis seule.
        let result = elide_start_px("abcdef", 10.0, &mesure);
        assert_eq!(result, "\u{2026}");
    }

    #[test]
    fn pastille_intervalle_valeur_min_38() {
        assert_eq!(super::PASTILLE_INTERVALLE_W, 38.0);
        assert_eq!(super::largeur_valeur_intervalle(0.0), 38.0);
        assert_eq!(super::largeur_valeur_intervalle(20.0), 38.0);
        assert_eq!(super::largeur_valeur_intervalle(40.0), 50.0);
    }

    #[test]
    fn cluster_actions_min_204() {
        assert_eq!(super::ACTIONS_REVUE_MIN_W, 204.0);
        assert_eq!(super::largeur_cluster_actions(100.0), 204.0);
        assert_eq!(super::largeur_cluster_actions(300.0), 300.0);
    }
}
