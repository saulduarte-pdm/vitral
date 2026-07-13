use egui::{Response, RichText, Ui};

use crate::ds::tokens::{ACCENT, COLOR_EMPTY, COLOR_ERROR, COLOR_WARNING};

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

/// Semantic status kind for colored labels.
pub enum StatusKind {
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
    ui.colored_label(color, text)
}

/// Bouton plein en couleur d'accent (bleu), texte blanc. Hierarchie primaire.
pub fn button_primary(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Button::new(RichText::new(text).color(egui::Color32::WHITE)).fill(ACCENT))
}

/// Bouton danger : fond secondaire du theme, texte en COLOR_ERROR. Taille normale.
pub fn button_danger(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Button::new(RichText::new(text).color(COLOR_ERROR)))
}

/// Bouton danger compact : fond secondaire du theme, texte en COLOR_ERROR. Taille small.
pub fn small_button_danger(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Button::new(RichText::new(text).color(COLOR_ERROR)).small())
}

/// Button whose label flips between `label_on` (when `active`) and `label_off`.
/// Returns `true` when clicked. Caller is responsible for toggling state.
/// Rendu en primaire (fond ACCENT, texte blanc) — sert au bouton Demarrer/Arreter.
pub fn toggle_button(ui: &mut Ui, active: bool, label_on: &str, label_off: &str) -> bool {
    let label = if active { label_on } else { label_off };
    button_primary(ui, label).clicked()
}

/// Checkbox that signals whether the value changed (caller handles side effects).
pub fn setting_checkbox(ui: &mut Ui, value: &mut bool, label: &str) -> bool {
    ui.checkbox(value, label).changed()
}

#[cfg(test)]
mod tests {
    use super::elide_start_px;

    // Closure de mesure factice : largeur = nombre de chars * 10.0
    fn mesure(s: &str) -> f32 {
        s.chars().count() as f32 * 10.0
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
}
