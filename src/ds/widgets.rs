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
        StatusKind::Error   => COLOR_ERROR,
        StatusKind::Warning => COLOR_WARNING,
        StatusKind::Empty   => COLOR_EMPTY,
    };
    ui.colored_label(color, text)
}

/// Truncates `s` from the start, keeping at most `max` chars.
/// Prepends "…" if truncated.
pub fn elide_start(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let keep = max.saturating_sub(1);
    let tail: String = chars[chars.len() - keep..].iter().collect();
    format!("\u{2026}{tail}")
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
