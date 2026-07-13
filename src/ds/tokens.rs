use egui::{Color32, Rounding};

/// Configure le style global (coins, couleurs d'accent, padding boutons) pour les
/// deux themes (clair et sombre). A appeler une seule fois au demarrage.
pub fn apply_style(ctx: &egui::Context) {
    let rounding = Rounding::same(RADIUS);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            // Coins arrondis sur tous les etats de widget.
            style.visuals.widgets.noninteractive.rounding = rounding;
            style.visuals.widgets.inactive.rounding = rounding;
            style.visuals.widgets.hovered.rounding = rounding;
            style.visuals.widgets.active.rounding = rounding;
            style.visuals.widgets.open.rounding = rounding;
            style.visuals.window_rounding = rounding;
            style.visuals.menu_rounding = rounding;
            // Couleur d'accent : selection et liens.
            style.visuals.selection.bg_fill = ACCENT;
            style.visuals.hyperlink_color = ACCENT;
            // Padding boutons plus respirants (Windows 11).
            style.spacing.button_padding = egui::vec2(12.0, 6.0);
        });
    }
}


// Semantic color palette
pub const COLOR_ERROR: Color32 = Color32::from_rgb(220, 38, 38);
pub const COLOR_WARNING: Color32 = Color32::from_rgb(234, 88, 12);
pub const COLOR_EMPTY: Color32 = Color32::from_rgb(234, 88, 12);

// Accent (bleu Windows 11)
pub const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);

// Window sizing
pub const WINDOW_MIN_W: f32 = 520.0;
pub const WINDOW_MIN_H: f32 = 260.0;
pub const TRAY_MARGIN: f32 = 8.0;

// Vertical spacing
pub const SPACING_XS: f32 = 4.0;
pub const SPACING_SM: f32 = 6.0;
// Reserve pour les futurs espacement de sections (non utilise dans le binaire pour l'instant).
#[allow(dead_code)]
pub const SPACING_MD: f32 = 12.0;

// Rayon de coins unifies (Windows 11)
pub const RADIUS: f32 = 8.0;

// Scroll area heights
pub const SCROLL_REVIEW_H: f32 = 160.0;
pub const SCROLL_BAN_H: f32 = 130.0;

// Widget dimensions
pub const FILTER_INPUT_W: f32 = 130.0;

// Marges de frame des deux panels (CentralPanel + BottomPanel) en mode compact.
// Valeur empirique couvrant les paddings internes et le separateur entre panels.
pub const COMPACT_PADDING_H: f32 = 24.0;

#[cfg(test)]
// Les tests d'invariants assertent volontairement sur des constantes.
#[allow(clippy::assertions_on_constants)]
mod tests {
    use super::*;

    #[test]
    fn warning_color_is_orange() {
        // rouge dominant sur bleu, bleu faible
        assert!(COLOR_WARNING.r() > COLOR_WARNING.b());
        assert_eq!(COLOR_WARNING, Color32::from_rgb(234, 88, 12));
    }

    #[test]
    fn empty_color_equals_warning() {
        assert_eq!(COLOR_EMPTY, COLOR_WARNING);
    }

    #[test]
    fn error_color_exact() {
        assert_eq!(COLOR_ERROR.r(), 220);
        assert_eq!(COLOR_ERROR.g(), 38);
        assert_eq!(COLOR_ERROR.b(), 38);
    }

    #[test]
    fn accent_is_blue_dominant() {
        assert!(ACCENT.b() > ACCENT.r());
        assert!(ACCENT.b() > ACCENT.g());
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
        assert!(SPACING_SM < SPACING_MD);
    }

    #[test]
    fn scroll_heights_positive() {
        assert!(SCROLL_REVIEW_H > 0.0);
        assert!(SCROLL_BAN_H > 0.0);
    }
}
