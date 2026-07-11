use egui::{Response, Ui};

use crate::ds::tokens::{COLOR_EMPTY, COLOR_ERROR, COLOR_WARNING};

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

/// Truncates `s` from the start, keeping at most `max` chars.
/// Prepends "..." (U+2026 ELLIPSIS) if truncated.
pub fn elide_start(s: &str, max: usize) -> String {
    let n = s.chars().count();
    if n <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }
    // Nombre de chars a conserver (place le point de suspension en tete).
    let keep = max.saturating_sub(1);
    // Offset en OCTETS du premier char a garder (skip = n - keep chars depuis le debut).
    let skip = n - keep;
    let byte_idx = s
        .char_indices()
        .nth(skip)
        .map(|(b, _)| b)
        .unwrap_or(s.len());
    format!("\u{2026}{}", &s[byte_idx..])
}

/// Label showing a truncated path with the full path as hover tooltip.
/// Use when display text == hover text (ban rows, folder rows).
pub fn path_label(ui: &mut Ui, path: &str, max_chars: usize) -> Response {
    ui.label(elide_start(path, max_chars)).on_hover_text(path)
}

/// Button whose label flips between `label_on` (when `active`) and `label_off`.
/// Returns `true` when clicked. Caller is responsible for toggling state.
pub fn toggle_button(ui: &mut Ui, active: bool, label_on: &str, label_off: &str) -> bool {
    let label = if active { label_on } else { label_off };
    ui.button(label).clicked()
}

/// Checkbox that signals whether the value changed (caller handles side effects).
pub fn setting_checkbox(ui: &mut Ui, value: &mut bool, label: &str) -> bool {
    ui.checkbox(value, label).changed()
}

#[cfg(test)]
mod tests {
    use super::elide_start;

    /// Verifie que l'offset est bien en OCTETS : un caractere multi-octets
    /// (ici l'ellipsis U+2026, 3 octets) en entree ne doit pas provoquer de panic
    /// lors du slicing. Si l'offset etait compte en chars (1) au lieu d'octets (3)
    /// le slice &s[1..] couperait au milieu d'un codepoint et paniquerait.
    #[test]
    fn elide_entree_multibyte_pas_de_panic() {
        // "\u{2026}cafe" : 4 chars, 6 octets (U+2026 = 3 octets, puis 4 ASCII).
        let s = "\u{2026}cafe";
        // max=3 : garde 2 chars de la fin => "...fe", sans panic.
        let result = elide_start(s, 3);
        assert_eq!(result, "\u{2026}fe");
    }
}
