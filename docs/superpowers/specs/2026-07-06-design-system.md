# Design System — iwallpaper / wallpaper-rotator

**Date :** 2026-07-06
**Scope :** refactoring complet du code UI de `main.rs` vers une bibliothèque `ds` réutilisable
**Version egui :** 0.29 (glow, Windows uniquement)

---

## 1. Contexte et motivation

Tout le code UI du projet réside dans `main.rs` (62 Ko). Les couleurs, tailles, espacements et patterns de widgets y sont hardcodés en ligne, sans abstraction. Huit patterns sont répétés trois fois ou plus. Ce refactoring extrait ces éléments dans un module `ds` (Design System) qui devient l'unique point d'entrée pour tout code UI présent et futur.

---

## 2. Architecture cible

```
src/
  ds/
    mod.rs        — re-exports: pub use tokens::*, widgets::*, layouts::*
    tokens.rs     — constantes pures (couleurs, tailles, espacements)
    widgets.rs    — helpers widgets stateless
    layouts.rs    — wrappers containers récurrents
  main.rs         — refactorisé : importe uniquement ds::*
```

Aucun sous-dossier UI supplémentaire n'est prévu. Si le projet évolue vers plusieurs fenêtres, chaque nouveau module importe `ds` mais ne le duplique pas.

---

## 3. Tokens (`src/ds/tokens.rs`)

### 3.1 Couleurs

| Constante | Valeur RGB | Usage actuel |
|---|---|---|
| `COLOR_ERROR` | `(255, 0, 0)` | Conflit hotkey (`main.rs:785`) |
| `COLOR_WARNING` | `(180, 140, 0)` | Dossier épuisé (`main.rs:968, 1063`) |
| `COLOR_EMPTY` | `(200, 80, 0)` | Dossier sans images (`main.rs:1058`) |

### 3.2 Fenêtre

| Constante | Valeur | Usage actuel |
|---|---|---|
| `WINDOW_MIN_W` | `520.0` | `main.rs:124` |
| `WINDOW_MIN_H` | `260.0` | `main.rs:125` |
| `TRAY_MARGIN` | `8.0` | `main.rs:126` |

### 3.3 Espacement vertical

| Constante | Valeur | Usage actuel |
|---|---|---|
| `SPACING_XS` | `4.0` | `main.rs:697, 761, 799, 921` |
| `SPACING_SM` | `6.0` | `main.rs:679` |

### 3.4 Hauteurs de scroll

| Constante | Valeur | Usage actuel |
|---|---|---|
| `SCROLL_REVIEW_H` | `160.0` | `main.rs:719` |
| `SCROLL_BAN_H` | `130.0` | `main.rs:830` |

### 3.5 Troncature chemins

| Constante | Valeur | Usage actuel |
|---|---|---|
| `ELIDE_REVIEW` | `52` | `main.rs:731` |
| `ELIDE_BAN` | `42` | `main.rs:834` |
| `ELIDE_FOLDER` | `40` | `main.rs:1054` |

### 3.6 Dimensions widgets

| Constante | Valeur | Usage actuel |
|---|---|---|
| `FILTER_INPUT_W` | `130.0` | `main.rs:1012` |

---

## 4. Widgets (`src/ds/widgets.rs`)

Toutes les fonctions sont stateless. Elles recoivent `ui: &mut egui::Ui` et retournent `egui::Response` ou `bool`. Aucun effet de bord (pas de `persist()`, pas d'accès à `self`).

### 4.1 `status_label`

```rust
pub enum StatusKind { Error, Warning, Empty }

pub fn status_label(ui: &mut Ui, text: &str, kind: StatusKind) -> Response
```

Mappe `StatusKind` sur la constante couleur correspondante et appelle `ui.colored_label(color, text)`.

**Remplace :** toutes les occurrences de `ui.colored_label(Color32::from_rgb(...), ...)`.

### 4.2 `path_label`

```rust
pub fn path_label(ui: &mut Ui, path: &str, max_chars: usize) -> Response
```

Implémente la troncature par le début (équivalent de `elide_start`) directement dans le helper, et ajoute `.on_hover_text(path)`. La fonction `elide_start` de `main.rs` sera supprimée ou rendue inaccessible — `path_label` est le seul point d'appel.

**Note d'implémentation :** `elide_start` doit être déplacée dans `ds/widgets.rs` (ou réimplémentée inline) avant d'être supprimée de `main.rs`.

**Remplace :** `ui.label(elide_start(&path, N)).on_hover_text(&path)` (×3).

### 4.3 `toggle_button`

```rust
pub fn toggle_button(ui: &mut Ui, active: bool, label_on: &str, label_off: &str) -> bool
```

Affiche `label_on` si `active`, sinon `label_off`. Retourne `true` si cliqué. L'appelant gère le changement d'état.

**Remplace :** le pattern `if ui.button(if cond { "A" } else { "B" }).clicked()` (×2).

### 4.4 `setting_checkbox`

```rust
pub fn setting_checkbox(ui: &mut Ui, value: &mut bool, label: &str) -> bool
```

Appelle `ui.checkbox(value, label)` et retourne `.changed()`. L'appelant appelle `self.persist()` si nécessaire.

**Remplace :** le pattern `if ui.checkbox(...).changed() { self.persist(); }` (×3+).

---

## 5. Layouts (`src/ds/layouts.rs`)

### 5.1 `bounded_scroll`

```rust
pub fn bounded_scroll<R>(
    ui: &mut Ui,
    id: &str,
    max_h: f32,
    content: impl FnOnce(&mut Ui) -> R,
) -> R
```

Construit un `ScrollArea::vertical().id_salt(id).max_height(max_h)` et appelle `content`. Retourne la valeur produite par `content`.

**Remplace :** les trois blocs `ScrollArea::vertical().id_salt(...).max_height(...).show(ui, |ui| {...})`.

### 5.2 `list_row`

```rust
pub fn list_row(
    ui: &mut Ui,
    path: &str,
    max_chars: usize,
    actions: &[(&str, &mut bool)],
)
```

Ouvre un `ui.horizontal(|ui| { ... })`, affiche `path_label(ui, path, max_chars)`, puis pour chaque `(label, clicked)` dans `actions` : `*clicked = ui.small_button(label).clicked()`.

**Remplace :** les trois lignes de liste horizontales (review, bans, dossiers).

### 5.3 `collapsing_section`

```rust
pub fn collapsing_section<R>(
    ui: &mut Ui,
    title: &str,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R>
```

Wrapping de `egui::CollapsingHeader::new(title).show(ui, content)`. Retourne `Some(R)` si déplié, `None` si replié.

**Remplace :** les deux `CollapsingHeader::new(...).show(ui, |ui| {...})`.

---

## 6. Refactoring de `main.rs`

### 6.1 Import unique

```rust
use crate::ds::{tokens::*, widgets::*, layouts::*};
```

Aucun autre import lié au style UI dans `main.rs`.

### 6.2 Tableau des substitutions

| Pattern actuel | Substitution ds |
|---|---|
| `Color32::from_rgb(180, 140, 0)` | `COLOR_WARNING` |
| `Color32::from_rgb(200, 80, 0)` | `COLOR_EMPTY` |
| `Color32::RED` | `COLOR_ERROR` |
| `ScrollArea::vertical().id_salt("revue_scroll").max_height(160.0)` | `bounded_scroll(ui, "revue_scroll", SCROLL_REVIEW_H, \|ui\| …)` |
| `ScrollArea::vertical().id_salt("ban_scroll").max_height(130.0)` | `bounded_scroll(ui, "ban_scroll", SCROLL_BAN_H, \|ui\| …)` |
| `ui.label(elide_start(&p, 52)).on_hover_text(&p)` | `path_label(ui, &p, ELIDE_REVIEW)` |
| `ui.label(elide_start(&p, 42)).on_hover_text(&p)` | `path_label(ui, &p, ELIDE_BAN)` |
| `ui.label(elide_start(&p, 40)).on_hover_text(&p)` | `path_label(ui, &p, ELIDE_FOLDER)` |
| `ui.colored_label(Color32::from_rgb(180,140,0), text)` | `status_label(ui, text, StatusKind::Warning)` |
| `ui.colored_label(Color32::from_rgb(200,80,0), text)` | `status_label(ui, text, StatusKind::Empty)` |
| `ui.colored_label(Color32::RED, text)` | `status_label(ui, text, StatusKind::Error)` |
| `if ui.button(if r {"Arrêter"} else {"Démarrer"}).clicked()` | `toggle_button(ui, r, "Arrêter", "Démarrer")` |
| `if ui.checkbox(&mut v, label).changed() { persist(); }` | `if setting_checkbox(ui, &mut v, label) { persist(); }` |
| `CollapsingHeader::new("Raccourcis").show(ui, \|ui\| …)` | `collapsing_section(ui, "Raccourcis", \|ui\| …)` |
| `ui.add_space(4.0)` | `ui.add_space(SPACING_XS)` |
| `ui.add_space(6.0)` | `ui.add_space(SPACING_SM)` |
| `520.0` (window min W) | `WINDOW_MIN_W` |
| `260.0` (window min H) | `WINDOW_MIN_H` |
| `8.0` (tray margin) | `TRAY_MARGIN` |

---

## 7. Tests

### 7.1 Smoke test de compilation

Un test `#[test]` vide dans `ds/mod.rs` forcera le compilateur à traverser tous les helpers. C'est le test principal — egui headless est trop lourd à mettre en place pour ce projet.

### 7.2 Tests des tokens

```rust
#[test]
fn color_warning_values() {
    let c = COLOR_WARNING;
    assert_eq!(c.r(), 180);
    assert_eq!(c.g(), 140);
    assert_eq!(c.b(), 0);
}
```

Un test similaire pour `COLOR_EMPTY` et `COLOR_ERROR`. Ces tests servent de regression guard si les valeurs sont modifiées accidentellement.

### 7.3 Critere de validation finale

- `cargo build` passe sans warning
- `cargo test` est vert
- Grep de `Color32::from_rgb` dans `main.rs` retourne zéro résultat
- Grep de `ScrollArea::vertical` dans `main.rs` retourne zéro résultat
- L'application se lance, l'UI est visuellement identique à avant le refactoring

---

## 8. Contrat du Design System (règles durables)

Ces règles s'appliquent à tout code ajouté après ce refactoring :

1. **Toute nouvelle couleur** est d'abord déclarée dans `ds/tokens.rs`. Jamais `Color32::from_rgb(...)` inline dans `main.rs`.
2. **Tout pattern widget répété 2+ fois** devient une fonction dans `ds/widgets.rs` ou `ds/layouts.rs`.
3. **Les helpers ne font jamais d'effet de bord** : pas de `persist()`, pas d'accès à `self`, pas de mutation globale. Ils retournent `Response` ou `bool`.
4. **L'import `use crate::ds::*`** est réservé à `main.rs` et aux futurs modules UI. Les modules non-UI (`config.rs`, `scanner.rs`, etc.) n'importent pas `ds`.
5. **Les constantes de taille** (`WINDOW_MIN_W`, `SCROLL_REVIEW_H`, etc.) sont les seules sources de vérité. Toute modification passe par `tokens.rs`.

---

## 9. Hors scope

- Aucune modification de l'API publique de l'application (comportement, config, state)
- Aucun changement visuel : l'UI doit avoir un rendu pixel-perfect identique
- Aucune introduction de crate supplémentaire
- La tray (`tray.rs`) n'est pas touchée : elle n'a pas de code egui
