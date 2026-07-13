use egui::Ui;

use crate::ds::tokens::SPACING_XS;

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

/// Collapsible section header.
///
/// - `title`: displayed header label.
/// - `id_salt`: optional stable ID override (needed when `title` is dynamic).
/// - Returns `Some(R)` when open, `None` when collapsed.
pub fn collapsing_section<R>(
    ui: &mut Ui,
    title: &str,
    id_salt: Option<&str>,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let mut header = egui::CollapsingHeader::new(title);
    if let Some(salt) = id_salt {
        header = header.id_salt(salt);
    }
    header.show(ui, content).body_returned
}
