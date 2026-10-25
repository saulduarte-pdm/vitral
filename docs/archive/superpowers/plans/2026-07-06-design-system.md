# Design System Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
>
> **Worktree:** Create an isolated git worktree via the `superpowers:using-git-worktrees` skill before starting any task.

**Goal:** Extract scattered UI tokens and patterns from `main.rs` into a `src/ds/` module (Design System) so all present and future UI code passes through `ds::tokens`, `ds::widgets`, and `ds::layouts`.

**Architecture:** Three-layer module `src/ds/` — `tokens.rs` holds pure constants (colors, sizes, spacing), `widgets.rs` holds stateless widget helper functions, `layouts.rs` holds wrappers around recurring egui containers. `main.rs` is refactored to import only `ds::*`; no hardcoded `Color32::from_rgb`, `add_space(4.0)`, or raw `ScrollArea::vertical()` blocks remain.

**Tech Stack:** Rust stable, egui 0.29, eframe 0.29, Windows only. No new crates.

**Note on `list_row`:** After analysis, the three list-row patterns (review, bans, folders) are structurally different enough that a shared `list_row` helper would be forced. The plan uses `path_label` + `status_label` composable helpers inside the existing `ui.horizontal` closures instead. This is a deliberate YAGNI deviation from the spec's section 5.2.

---

## File Map

| Action | Path | Responsibility |
|---|---|---|
| Create | `src/ds/mod.rs` | Re-exports: `pub use tokens::*; pub use widgets::*; pub use layouts::*` |
| Create | `src/ds/tokens.rs` | All color/size/spacing/truncation constants |
| Create | `src/ds/widgets.rs` | `elide_start`, `StatusKind`, `status_label`, `path_label`, `toggle_button`, `setting_checkbox` |
| Create | `src/ds/layouts.rs` | `bounded_scroll`, `collapsing_section` |
| Modify | `src/main.rs` | Add `mod ds`; import `ds::*`; remove local constants; replace all occurrences |

---

## Task 1: Create `src/ds/` module with tokens and tests

**Files:**
- Create: `src/ds/mod.rs`
- Create: `src/ds/tokens.rs`
- Modify: `src/main.rs` (add `mod ds;`)

- [ ] **Step 1: Create `src/ds/mod.rs`**

```rust
//! Design System — règles d'utilisation :
//!
//! 1. Toute nouvelle couleur est déclarée dans `tokens.rs`. Jamais `Color32::from_rgb(...)` inline.
//! 2. Tout pattern widget répété 2+ fois devient une fonction dans `widgets.rs` ou `layouts.rs`.
//! 3. Les helpers sont stateless : pas de `persist()`, pas d'accès à `self`. Ils retournent `Response` ou `bool`.
//! 4. L'import `use crate::ds::*` est réservé aux modules UI. Les modules non-UI n'importent pas `ds`.
//! 5. Les constantes de taille (`WINDOW_MIN_W`, `SCROLL_REVIEW_H`…) sont les seules sources de vérité.

pub mod layouts;
pub mod tokens;
pub mod widgets;

pub use layouts::*;
pub use tokens::*;
pub use widgets::*;
```

- [ ] **Step 2: Create `src/ds/tokens.rs`**

```rust
use egui::Color32;

// Semantic color palette
pub const COLOR_ERROR: Color32   = Color32::from_rgb(255, 0, 0);
pub const COLOR_WARNING: Color32 = Color32::from_rgb(180, 140, 0);
pub const COLOR_EMPTY: Color32   = Color32::from_rgb(200, 80, 0);

// Window sizing
pub const WINDOW_MIN_W: f32 = 520.0;
pub const WINDOW_MIN_H: f32 = 260.0;
pub const TRAY_MARGIN: f32  = 8.0;

// Vertical spacing
pub const SPACING_XS: f32 = 4.0;
pub const SPACING_SM: f32 = 6.0;

// Scroll area heights
pub const SCROLL_REVIEW_H: f32 = 160.0;
pub const SCROLL_BAN_H: f32    = 130.0;

// Path truncation widths (char count)
pub const ELIDE_REVIEW: usize = 52;
pub const ELIDE_BAN: usize    = 42;
pub const ELIDE_FOLDER: usize = 40;

// Widget dimensions
pub const FILTER_INPUT_W: f32 = 130.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_warning_values() {
        assert_eq!(COLOR_WARNING.r(), 180);
        assert_eq!(COLOR_WARNING.g(), 140);
        assert_eq!(COLOR_WARNING.b(), 0);
        assert_eq!(COLOR_WARNING.a(), 255);
    }

    #[test]
    fn color_empty_values() {
        assert_eq!(COLOR_EMPTY.r(), 200);
        assert_eq!(COLOR_EMPTY.g(), 80);
        assert_eq!(COLOR_EMPTY.b(), 0);
    }

    #[test]
    fn color_error_is_red() {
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
    }
}
```

- [ ] **Step 3: Add `mod ds;` to `src/main.rs`**

In `src/main.rs`, after the existing `mod wallpaper;` line (line 17), add:

```rust
mod ds;
```

The block becomes:
```rust
mod config;
mod ds;
mod hotkeys;
mod instance;
mod scanner;
mod shellops;
mod startup;
mod state;
mod tray;
mod wallpaper;
```

- [ ] **Step 4: Create placeholder files for `widgets` and `layouts` so the module compiles**

Create `src/ds/widgets.rs` with empty content:
```rust
// populated in Task 2
```

Create `src/ds/layouts.rs` with empty content:
```rust
// populated in Task 3
```

- [ ] **Step 5: Run tests to verify Task 1 passes**

```
cargo test
```

Expected: all existing tests pass (49+). The ds::tokens tests appear and pass.
Expected output ends with: `test result: ok. N passed; 0 failed; 0 ignored`

- [ ] **Step 6: Commit**

```
git add src/ds/mod.rs src/ds/tokens.rs src/ds/widgets.rs src/ds/layouts.rs src/main.rs
git commit -m "feat(ds): scaffold ds module + tokens constants + tests"
```

---

## Task 2: Create `src/ds/widgets.rs`

**Files:**
- Modify: `src/ds/widgets.rs`
- Modify: `src/ds/mod.rs` (already re-exports `widgets::*`)

The `elide_start` function currently at `src/main.rs:1229` will be moved here and made `pub`. It will be deleted from `main.rs` in Task 5.

- [ ] **Step 1: Write the widgets module**

Replace the placeholder `src/ds/widgets.rs` with:

```rust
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
/// Prepends "…" if truncated. Identical logic to the former `elide_start` in main.rs.
pub fn elide_start(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        return s.to_string();
    }
    let keep = max.saturating_sub(1);
    let tail: String = chars[chars.len() - keep..].iter().collect();
    format!("…{tail}")
}

/// Label showing a truncated path with the full path as hover tooltip.
/// Use when display text == hover text (most folder/ban rows).
pub fn path_label(ui: &mut Ui, path: &str, max_chars: usize) -> Response {
    ui.label(elide_start(path, max_chars)).on_hover_text(path)
}

/// Button whose label flips between `label_on` (when `active`) and `label_off`.
/// Returns `true` when clicked. The caller is responsible for toggling state.
pub fn toggle_button(ui: &mut Ui, active: bool, label_on: &str, label_off: &str) -> bool {
    let label = if active { label_on } else { label_off };
    ui.button(label).clicked()
}

/// Checkbox that signals whether the value changed (caller handles side effects).
pub fn setting_checkbox(ui: &mut Ui, value: &mut bool, label: &str) -> bool {
    ui.checkbox(value, label).changed()
}
```

- [ ] **Step 2: Verify it compiles**

```
cargo build
```

Expected: no errors, no warnings related to `src/ds/widgets.rs`.

- [ ] **Step 3: Commit**

```
git add src/ds/widgets.rs
git commit -m "feat(ds): add widgets helpers (status_label, path_label, toggle_button, setting_checkbox)"
```

---

## Task 3: Create `src/ds/layouts.rs`

**Files:**
- Modify: `src/ds/layouts.rs`

- [ ] **Step 1: Write the layouts module**

Replace the placeholder `src/ds/layouts.rs` with:

```rust
use egui::Ui;

/// Vertical scroll area bounded to `max_h` pixels with a stable egui ID.
/// Returns the value produced by `content`.
///
/// Replaces the recurring pattern:
///   `ScrollArea::vertical().id_salt(id).max_height(max_h).show(ui, content).inner`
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

/// Collapsible section header.
///
/// - `title`: displayed header label.
/// - `id_salt`: optional stable ID override (needed when `title` is dynamic).
/// - Returns `Some(R)` when the section is open, `None` when collapsed.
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
```

- [ ] **Step 2: Verify it compiles**

```
cargo build
```

Expected: no errors.

- [ ] **Step 3: Commit**

```
git add src/ds/layouts.rs
git commit -m "feat(ds): add layouts helpers (bounded_scroll, collapsing_section)"
```

---

## Task 4: Refactor `src/main.rs` — token substitution

**Files:**
- Modify: `src/main.rs`

This task replaces all hardcoded numeric and color literals with token constants. No behavior changes.

- [ ] **Step 1: Add ds import at the top of `main.rs`**

After the existing `use` block (around line 19–26), add:

```rust
use crate::ds::tokens::*;
```

- [ ] **Step 2: Remove the three local constants now duplicated in `ds::tokens`**

Remove these three lines (currently lines 124–126):

```rust
const MIN_WIDTH: f32 = 520.0;
const MIN_HEIGHT: f32 = 260.0;
const TRAY_MARGIN: f32 = 8.0;
```

- [ ] **Step 3: Fix the `tray_anchor_pos` fallback (was using `MIN_WIDTH`/`MIN_HEIGHT`)**

Find (around line 155–158):

```rust
    let win_size = ctx
        .input(|i| i.viewport().outer_rect.map(|r| r.size()))
        .unwrap_or(egui::vec2(MIN_WIDTH, MIN_HEIGHT));
```

Replace with:

```rust
    let win_size = ctx
        .input(|i| i.viewport().outer_rect.map(|r| r.size()))
        .unwrap_or(egui::vec2(WINDOW_MIN_W, WINDOW_MIN_H));
```

- [ ] **Step 4: Replace remaining `MIN_WIDTH`/`MIN_HEIGHT` usages in `update()`**

Find (around line 1115–1119):

```rust
            let max_h = (work_h - title_bar_h - TRAY_MARGIN * 2.0).max(MIN_HEIGHT);
            let desired = egui::vec2(
                MIN_WIDTH,
                (self.central_used_h + self.bottom_used_h).clamp(MIN_HEIGHT, max_h),
            );
```

Replace with:

```rust
            let max_h = (work_h - title_bar_h - TRAY_MARGIN * 2.0).max(WINDOW_MIN_H);
            let desired = egui::vec2(
                WINDOW_MIN_W,
                (self.central_used_h + self.bottom_used_h).clamp(WINDOW_MIN_H, max_h),
            );
```

- [ ] **Step 5: Replace hardcoded `add_space` values**

There are four `add_space(4.0)` and one `add_space(6.0)`. Replace all:

`ui.add_space(6.0);` (line ~679) → `ui.add_space(SPACING_SM);`

`ui.add_space(4.0);` (lines ~697, ~761, ~799, ~921) → `ui.add_space(SPACING_XS);` (×4)

- [ ] **Step 6: Replace the review scroll `160.0` height literal**

Find (around line 719):

```rust
                    .max_height(160.0)
```

Replace with:

```rust
                    .max_height(SCROLL_REVIEW_H)
```

- [ ] **Step 7: Replace the ban scroll `130.0` height literal**

Find (around line 830):

```rust
                        .max_height(130.0)
```

Replace with:

```rust
                        .max_height(SCROLL_BAN_H)
```

- [ ] **Step 8: Replace the filter input `130.0` width literal**

Find (around line 1012):

```rust
                ui.add(egui::TextEdit::singleline(&mut self.filter_input).desired_width(130.0));
```

Replace with:

```rust
                ui.add(egui::TextEdit::singleline(&mut self.filter_input).desired_width(FILTER_INPUT_W));
```

- [ ] **Step 9: Replace `list_max_h` TRAY_MARGIN reference** (already covered by removing local constant; token now in scope)

The expression at line ~1027:
```rust
        (work_h - title_bar_h - self.bottom_used_h - above_list_h - TRAY_MARGIN * 2.0)
```

No change needed — `TRAY_MARGIN` is now the ds token (imported via `use crate::ds::tokens::*`).

- [ ] **Step 10: Build and verify**

```
cargo build
```

Expected: no errors. No warnings about unused imports or undefined names.

- [ ] **Step 11: Commit**

```
git add src/main.rs
git commit -m "refactor(main): replace hardcoded token literals with ds::tokens constants"
```

---

## Task 5: Refactor `src/main.rs` — widget substitution

**Files:**
- Modify: `src/main.rs`

This task replaces repeated widget patterns with ds helpers. It also deletes the now-duplicated `elide_start` from `main.rs`.

- [ ] **Step 1: Add widgets import to `main.rs`**

After the `use crate::ds::tokens::*;` line added in Task 4, add:

```rust
use crate::ds::widgets::*;
```

- [ ] **Step 2: Delete `elide_start` from `main.rs`**

Remove the function definition (around lines 1229–1237):

```rust
fn elide_start(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        return s.to_string();
    }
    let keep = max.saturating_sub(1);
    let tail: String = chars[chars.len() - keep..].iter().collect();
    format!("…{tail}")
}
```

The function is now provided by `ds::widgets::elide_start` via the glob import.

- [ ] **Step 3: Replace the review `elide_start` call (display ≠ hover text — keep explicit)**

The review row (around line 731) displays a formatted line but hovers the raw path. This case is intentionally NOT using `path_label` because display and hover are different strings.

Find:
```rust
                                let line = format!("Ecran {} ({dims}) — {name}", i + 1);
                                ui.label(elide_start(&line, 52))
                                    .on_hover_text(path.display().to_string());
```

Replace with (using token instead of literal):
```rust
                                let line = format!("Ecran {} ({dims}) — {name}", i + 1);
                                ui.label(elide_start(&line, ELIDE_REVIEW))
                                    .on_hover_text(path.display().to_string());
```

- [ ] **Step 4: Replace ban row path label**

Find (around line 834–835):
```rust
                                    ui.label(elide_start(&path.display().to_string(), 42))
                                        .on_hover_text(path.display().to_string());
```

Replace with:
```rust
                                    path_label(ui, &path.display().to_string(), ELIDE_BAN);
```

- [ ] **Step 5: Replace folder row path label**

Find (around line 1054):
```rust
                            ui.label(elide_start(&full, 40)).on_hover_text(&full);
```

Replace with:
```rust
                            path_label(ui, &full, ELIDE_FOLDER);
```

- [ ] **Step 6: Replace `COLOR_WARNING` colored labels (×2)**

Find (around line 967–970):
```rust
                    ui.colored_label(
                        egui::Color32::from_rgb(180, 140, 0),
                        format!("{n_epuises} epuises"),
                    );
```

Replace with:
```rust
                    status_label(ui, &format!("{n_epuises} epuises"), StatusKind::Warning);
```

Find (around line 1062–1065):
```rust
                                ui.colored_label(
                                    egui::Color32::from_rgb(180, 140, 0),
                                    format!("epuise {seen}/{total}"),
                                );
```

Replace with:
```rust
                                status_label(ui, &format!("epuise {seen}/{total}"), StatusKind::Warning);
```

- [ ] **Step 7: Replace `COLOR_EMPTY` colored label (×1)**

Find (around line 1057–1060):
```rust
                            if scanned && total == 0 {
                                ui.colored_label(
                                    egui::Color32::from_rgb(200, 80, 0),
                                    "aucune image",
                                );
```

Replace with:
```rust
                            if scanned && total == 0 {
                                status_label(ui, "aucune image", StatusKind::Empty);
```

- [ ] **Step 8: Replace `COLOR_ERROR` colored label (×1)**

Find (around line 783–787):
```rust
                        if is_conflict {
                            ui.colored_label(
                                egui::Color32::RED,
                                format!("{} (deja utilise)", display_combo(combo)),
                            );
```

Replace with:
```rust
                        if is_conflict {
                            status_label(
                                ui,
                                &format!("{} (deja utilise)", display_combo(combo)),
                                StatusKind::Error,
                            );
```

- [ ] **Step 9: Replace Start/Stop toggle button pattern**

Find (around lines 680–695):
```rust
            ui.add_space(SPACING_SM);
            let label = if self.running {
                "Arrêter"
            } else {
                "Démarrer"
            };
            if ui.button(label).clicked() {
                self.running = !self.running;
                if self.running {
                    if self.playlist.is_none() {
                        self.refresh();
                    }
                    self.apply_next();
                    self.next_tick =
                        Instant::now() + Duration::from_secs(self.config.interval_secs);
                }
            }
```

Replace with:
```rust
            ui.add_space(SPACING_SM);
            if toggle_button(ui, self.running, "Arrêter", "Démarrer") {
                self.running = !self.running;
                if self.running {
                    if self.playlist.is_none() {
                        self.refresh();
                    }
                    self.apply_next();
                    self.next_tick =
                        Instant::now() + Duration::from_secs(self.config.interval_secs);
                }
            }
```

- [ ] **Step 10: Replace startup checkbox**

Find (around lines 851–872):
```rust
            if ui
                .checkbox(
                    &mut self.launch_at_startup,
                    "Lancer au démarrage de Windows",
                )
                .changed()
            {
```

Replace with:
```rust
            if setting_checkbox(ui, &mut self.launch_at_startup, "Lancer au démarrage de Windows") {
```

(The body of the `if` block is unchanged.)

- [ ] **Step 11: Replace recursive checkbox**

Find (around lines 922–930):
```rust
            let mut recursive = self.config.recursive;
            if ui
                .checkbox(&mut recursive, "Inclure les sous-dossiers")
                .changed()
            {
                self.config.recursive = recursive;
                self.persist();
                self.refresh();
            }
```

Replace with:
```rust
            let mut recursive = self.config.recursive;
            if setting_checkbox(ui, &mut recursive, "Inclure les sous-dossiers") {
                self.config.recursive = recursive;
                self.persist();
                self.refresh();
            }
```

- [ ] **Step 12: Build and verify no `Color32::from_rgb` remains in main.rs**

```
cargo build
```

Expected: no errors.

Then verify:
```
grep -n "Color32::from_rgb" src/main.rs
```

Expected: no output (zero matches).

Also verify `elide_start` is gone from main.rs:
```
grep -n "^fn elide_start" src/main.rs
```

Expected: no output.

- [ ] **Step 13: Commit**

```
git add src/main.rs
git commit -m "refactor(main): replace widget patterns with ds::widgets helpers"
```

---

## Task 6: Refactor `src/main.rs` — layout substitution

**Files:**
- Modify: `src/main.rs`

This task replaces the two bounded ScrollArea blocks and the two CollapsingHeader blocks with ds helpers.

- [ ] **Step 1: Add layouts import to `main.rs`**

After the `use crate::ds::widgets::*;` line, add:

```rust
use crate::ds::layouts::*;
```

- [ ] **Step 2: Replace review ScrollArea**

Find (around lines 717–744):
```rust
                egui::ScrollArea::vertical()
                    .id_salt("revue_scroll")
                    .max_height(SCROLL_REVIEW_H)
                    .show(ui, |ui| {
                        for (i, path) in batch.iter().enumerate() {
                            ...
                        }
                    });
```

Replace with:
```rust
                bounded_scroll(ui, "revue_scroll", SCROLL_REVIEW_H, |ui| {
                    for (i, path) in batch.iter().enumerate() {
                        ...
                    }
                });
```

(Keep the body of the closure identical.)

- [ ] **Step 3: Replace ban ScrollArea**

Find (around lines 828–842):
```rust
                        egui::ScrollArea::vertical()
                            .id_salt("ban_scroll")
                            .max_height(SCROLL_BAN_H)
                            .show(ui, |ui| {
                                for (i, path) in self.config.banned.iter().enumerate() {
                                    ...
                                }
                            });
```

Replace with:
```rust
                        bounded_scroll(ui, "ban_scroll", SCROLL_BAN_H, |ui| {
                            for (i, path) in self.config.banned.iter().enumerate() {
                                ...
                            }
                        });
```

- [ ] **Step 4: Replace "Raccourcis" CollapsingHeader**

Find (around line 752):
```rust
            egui::CollapsingHeader::new("Raccourcis").show(ui, |ui| {
                ...
            });
```

Replace with:
```rust
            collapsing_section(ui, "Raccourcis", None, |ui| {
                ...
            });
```

(Keep the body identical.)

- [ ] **Step 5: Replace "Bannissements" CollapsingHeader**

Find (around lines 822–843):
```rust
            egui::CollapsingHeader::new(ban_header)
                .id_salt("bannissements")
                .show(ui, |ui| {
                    ...
                });
```

Replace with:
```rust
            collapsing_section(ui, &ban_header, Some("bannissements"), |ui| {
                ...
            });
```

- [ ] **Step 6: Build and verify no raw `ScrollArea::vertical` remains in main.rs**

```
cargo build
```

Expected: no errors.

Verify:
```
grep -n "ScrollArea::vertical" src/main.rs
```

Expected: exactly one match — the folder list scroll (which has `.auto_shrink([false, true])` and a dynamic `list_max_h`, intentionally not replaced by `bounded_scroll`).

Verify CollapsingHeader is gone:
```
grep -n "CollapsingHeader" src/main.rs
```

Expected: no output.

- [ ] **Step 7: Run full test suite**

```
cargo test
```

Expected: `test result: ok. N passed; 0 failed; 0 ignored` (N >= 49).

- [ ] **Step 8: Commit**

```
git add src/main.rs
git commit -m "refactor(main): replace layout patterns with ds::layouts helpers"
```

---

## Task 7: Final validation

**Files:** none (read-only verification)

- [ ] **Step 1: Full build without warnings**

```
cargo build 2>&1
```

Expected: `Finished` line, zero `warning:` lines related to dead code or unused imports.

- [ ] **Step 2: Full test suite**

```
cargo test
```

Expected: all tests pass (at least 49 + the 7 new ds::tokens tests = 56+).

- [ ] **Step 3: Token leak check — no `Color32::from_rgb` in `main.rs`**

```
grep -n "Color32::from_rgb" src/main.rs
```

Expected: no output.

- [ ] **Step 4: Layout leak check — one `ScrollArea::vertical` remains (folder list)**

```
grep -c "ScrollArea::vertical" src/main.rs
```

Expected: `1` (the folder list scroll with `auto_shrink`, intentionally not replaced).

- [ ] **Step 5: Spacing leak check — no bare `add_space` literals in `main.rs`**

```
grep -n "add_space([0-9]" src/main.rs
```

Expected: no output.

- [ ] **Step 6: Verify `ds::tokens` constants are the sole sources of truth**

```
grep -n "MIN_WIDTH\|MIN_HEIGHT\|TRAY_MARGIN" src/main.rs
```

Expected: no output (local constants removed; ds tokens used via glob import).

- [ ] **Step 7: Launch the application and verify UI is visually identical**

```
cargo run
```

Check:
- Window opens at correct size and position
- Start/Stop button label toggles correctly
- Folder list rows display path truncation and hover tooltips
- Status labels (orange/red) appear when applicable
- Raccourcis and Bannissements collapsing sections open/close
- Review scroll and ban scroll work with correct heights
- Theme selector, recursive checkbox, startup checkbox all function normally

- [ ] **Step 8: Final commit with summary**

```
git add -A
git commit -m "chore: ds refactoring complete — all UI tokens/widgets/layouts via ds::"
```

---

## Verification Checklist (post-merge)

- [ ] `cargo build` — zero warnings
- [ ] `cargo test` — all green (tokens tests included)
- [ ] `grep "Color32::from_rgb" src/main.rs` → 0 results
- [ ] `grep "ScrollArea::vertical" src/main.rs` → 1 result (folder list, intentional)
- [ ] `grep "CollapsingHeader" src/main.rs` → 0 results
- [ ] `grep "add_space([0-9]" src/main.rs` → 0 results
- [ ] App launches and UI is visually identical to pre-refactoring
