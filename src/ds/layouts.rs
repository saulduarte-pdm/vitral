use egui::{Color32, RichText, Ui};

use crate::ds::palette::{encre_faible, palette_ui};
use crate::ds::tokens::{FONT_MONO_MICRO, MONO_TRACKING, SPACING_XS};

/// Vertical scroll area bounded to `max_h` pixels with a stable egui ID.
/// Returns the value produced by `content`.
pub fn bounded_scroll<R>(
    ui: &mut Ui,
    id: &str,
    max_h: f32,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(max_h)
        .show(ui, content)
        .inner
}

/// Separateur de section avec respiration verticale (~12 px total : XS + 1px + XS).
pub fn section_separator(ui: &mut Ui) {
    ui.add_space(SPACING_XS);
    ui.separator();
    ui.add_space(SPACING_XS);
}

/// Fond d'une ligne de table session : selected (en cours) prime sur hover.
pub fn table_ligne_fill(
    selected: bool,
    hovered: bool,
    hover: Color32,
    selected_fill: Color32,
) -> Color32 {
    if selected {
        selected_fill
    } else if hovered {
        hover
    } else {
        Color32::TRANSPARENT
    }
}

/// Rangée pleine largeur : fond hover / selected, hauteur fixe.
pub fn table_rangee(ui: &mut Ui, h: f32, selected: bool, add: impl FnOnce(&mut Ui)) {
    let pal = palette_ui(ui);
    let w = ui.available_width();
    ui.allocate_ui_with_layout(
        egui::vec2(w, h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            let rect = ui.max_rect();
            let fond = table_ligne_fill(
                selected,
                ui.rect_contains_pointer(rect),
                pal.surface,
                pal.oxide_dim,
            );
            if fond != Color32::TRANSPARENT {
                ui.painter().rect_filled(rect, egui::Rounding::ZERO, fond);
            }
            add(ui);
        },
    );
}

/// Libellé d'en-tête de colonne : mono capitale de la maquette
/// (`FONT_MONO_MICRO`, gras, tracking, encre atténuée).
pub fn table_en_tete_lib(ui: &mut Ui, texte: &str) {
    ui.add(
        egui::Label::new(
            RichText::new(texte)
                .size(FONT_MONO_MICRO)
                .strong()
                .monospace()
                .extra_letter_spacing(MONO_TRACKING)
                .color(encre_faible(ui)),
        )
        .truncate(),
    );
}

#[cfg(test)]
mod tests {
    use super::table_ligne_fill;
    use egui::Color32;

    #[test]
    fn table_ligne_fill_selected_prime_sur_hover() {
        let hover = Color32::from_rgb(1, 2, 3);
        let sel = Color32::from_rgb(4, 5, 6);
        assert_eq!(table_ligne_fill(true, true, hover, sel), sel);
        assert_eq!(table_ligne_fill(false, true, hover, sel), hover);
        assert_eq!(
            table_ligne_fill(false, false, hover, sel),
            Color32::TRANSPARENT
        );
    }
}
