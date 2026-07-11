use egui::Color32;

// Semantic color palette
pub const COLOR_ERROR: Color32 = Color32::from_rgb(255, 0, 0);
pub const COLOR_WARNING: Color32 = Color32::from_rgb(180, 140, 0);
pub const COLOR_EMPTY: Color32 = Color32::from_rgb(200, 80, 0);

// Window sizing
pub const WINDOW_MIN_W: f32 = 520.0;
pub const WINDOW_MIN_H: f32 = 260.0;
pub const TRAY_MARGIN: f32 = 8.0;

// Vertical spacing
pub const SPACING_XS: f32 = 4.0;
pub const SPACING_SM: f32 = 6.0;

// Scroll area heights
pub const SCROLL_REVIEW_H: f32 = 160.0;
pub const SCROLL_BAN_H: f32 = 130.0;

// Path truncation widths (char count)
pub const ELIDE_REVIEW: usize = 52;
// Lignes video de la revue en cours : deux boutons de seek en plus sur la
// ligne, le libelle doit ceder la place (fenetre a largeur fixe WINDOW_MIN_W).
pub const ELIDE_REVIEW_VIDEO: usize = 36;
pub const ELIDE_BAN: usize = 42;
pub const ELIDE_FOLDER: usize = 40;

// Widget dimensions
pub const FILTER_INPUT_W: f32 = 130.0;

#[cfg(test)]
// Les tests d'invariants assertent volontairement sur des constantes.
#[allow(clippy::assertions_on_constants)]
mod tests {
    use super::*;

    #[test]
    fn warning_color_is_yellowish() {
        // rouge dominant sur bleu, vert dominant sur bleu
        assert!(COLOR_WARNING.r() > COLOR_WARNING.b());
        assert!(COLOR_WARNING.g() > COLOR_WARNING.b());
    }

    #[test]
    fn empty_color_is_orange() {
        // rouge dominant, pas de bleu
        assert!(COLOR_EMPTY.r() > COLOR_EMPTY.g());
        assert_eq!(COLOR_EMPTY.b(), 0);
    }

    #[test]
    fn error_color_is_pure_red() {
        assert_eq!(COLOR_ERROR.r(), 255);
        assert_eq!(COLOR_ERROR.g(), 0);
        assert_eq!(COLOR_ERROR.b(), 0);
    }

    #[test]
    fn window_min_size_positive() {
        assert!(WINDOW_MIN_W > 0.0);
        assert!(WINDOW_MIN_H > 0.0);
        assert!(TRAY_MARGIN > 0.0);
    }

    #[test]
    fn spacing_ordered() {
        assert!(SPACING_XS < SPACING_SM);
    }

    #[test]
    fn scroll_heights_positive() {
        assert!(SCROLL_REVIEW_H > 0.0);
        assert!(SCROLL_BAN_H > 0.0);
    }

    #[test]
    fn elide_widths_ordered() {
        assert!(ELIDE_FOLDER < ELIDE_BAN);
        assert!(ELIDE_BAN < ELIDE_REVIEW);
        // Les lignes video portent deux boutons de plus : libelle plus court.
        assert!(ELIDE_REVIEW_VIDEO < ELIDE_REVIEW);
    }
}
