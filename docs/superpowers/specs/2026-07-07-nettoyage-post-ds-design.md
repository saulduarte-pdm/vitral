---
titre: Nettoyage post-DS — extraction de helpers hors main.rs
date: 2026-07-07
statut: approuve
---

## Contexte

Suite au merge du design system (ds/), plusieurs fonctions pures restent dans
`main.rs` alors qu'elles appartiennent logiquement a des modules existants ou
meritent un module dedie. Ce chantier les deplace sans changer aucun comportement.

## Perimetre

### 1. Nouveau `src/folders.rs`

Contenu extrait de `main.rs` :

- `pub struct FolderInfo { chemin: String, vues: usize, total: usize }`
- `pub fn ordre_dossiers(infos: &[FolderInfo], tri: FolderSort, filtre: &str) -> Vec<usize>`
- `mod ordre_dossiers_tests` (6 tests)

`main.rs` ajoute `mod folders;` et importe
`use crate::folders::{FolderInfo, ordre_dossiers};`.

### 2. Extensions de `src/hotkeys.rs`

Fonctions ajoutees a la fin du fichier :

- `pub fn egui_key_to_code(key: egui::Key) -> Option<&'static str>`
- `pub fn build_combo_str(ctrl: bool, alt: bool, shift: bool, win: bool, code: &str) -> String`
- `pub fn display_combo(combo: &str) -> String`

Le bloc `mod hotkey_ui_tests` de `main.rs` est migre dans `hotkeys.rs` (tests
`mappe_lettres_et_espace`, `mappe_chiffres`, `mappe_fleches`,
`build_combo_super_shift`, `build_combo_ctrl_alt`). Les tests `rotation_status`
et `elide_*` restent dans `main.rs`.

`main.rs` supprime les trois fonctions et utilise
`hotkeys::egui_key_to_code`, `hotkeys::build_combo_str`, `hotkeys::display_combo`.

### 3. Extension de `src/config.rs`

Fonction ajoutee :

- `pub fn theme_preference(mode: ThemeMode) -> egui::ThemePreference`

`main.rs` supprime la fonction locale et importe `config::theme_preference`.

## Ce qui reste dans `main.rs`

- Struct `App` et impl blocks
- `eframe::App for App` (`update`)
- `fn main`
- Infra : `appdata_dir`, `appdata_path`, `config_path`, `state_path`,
  `work_area_rect`, `tray_anchor_pos`, `tray_anchor_pos_from_rect`
- `enum ReviewKind`, `const OFFSCREEN_POS`
- `enum RotationStatus`, `fn rotation_status` (logique metier locale)
- `mod hotkey_ui_tests` residuel (tests `rotation_status`, `elide_*`)
- `mod tray_tests`

## Contraintes

- Aucun changement de comportement.
- Suite de tests complete verte avant et apres.
- Pas d'emoji dans le code ni la doc.
- Un seul commit par lot (folders / hotkeys / config) ou un commit global.
