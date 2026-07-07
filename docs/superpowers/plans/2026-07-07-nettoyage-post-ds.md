# Nettoyage post-DS Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Extraire de `main.rs` les helpers mal places vers leurs modules naturels, sans changer aucun comportement.

**Architecture:** Trois lots independants et sequentiels. Chaque lot cree ou etend un module, retire le code de `main.rs`, verifie la suite complete, puis commit. Aucun nouveau comportement, aucune nouvelle dependance.

**Tech Stack:** Rust, egui, cargo test

---

## Fichiers touches

| Action | Fichier |
|---|---|
| Creer | `src/folders.rs` |
| Modifier | `src/main.rs` (3 lots successifs) |
| Modifier | `src/hotkeys.rs` |
| Modifier | `src/config.rs` |

---

## Task 1 : Creer `src/folders.rs` et mettre a jour `main.rs`

**Files:**
- Create: `src/folders.rs`
- Modify: `src/main.rs`

- [ ] **Step 1 : Creer `src/folders.rs`**

Contenu complet du fichier a creer :

```rust
use crate::config::FolderSort;

pub struct FolderInfo {
    pub chemin: String,
    pub vues: usize,
    pub total: usize,
}

pub fn ordre_dossiers(infos: &[FolderInfo], tri: FolderSort, filtre: &str) -> Vec<usize> {
    let filtre_lower = filtre.to_lowercase();
    let mut indices: Vec<usize> = (0..infos.len())
        .filter(|&i| {
            filtre_lower.is_empty() || infos[i].chemin.to_lowercase().contains(&filtre_lower)
        })
        .collect();
    match tri {
        FolderSort::Ajout => {}
        FolderSort::Nom => {
            let mut keyed: Vec<(usize, String)> = indices
                .iter()
                .map(|&i| (i, infos[i].chemin.to_lowercase()))
                .collect();
            keyed.sort_by(|(_, a), (_, b)| a.cmp(b));
            indices = keyed.into_iter().map(|(i, _)| i).collect();
        }
        FolderSort::Avancement => {
            indices.sort_by(|&a, &b| {
                let ratio = |info: &FolderInfo| -> (bool, std::cmp::Reverse<u64>) {
                    if info.total == 0 {
                        return (true, std::cmp::Reverse(0));
                    }
                    let r = info.vues as u64 * 1_000_000 / info.total as u64;
                    (false, std::cmp::Reverse(r))
                };
                ratio(&infos[a]).cmp(&ratio(&infos[b]))
            });
        }
    }
    indices
}

#[cfg(test)]
mod tests {
    use super::{FolderInfo, FolderSort, ordre_dossiers};

    fn fi(chemin: &str, vues: usize, total: usize) -> FolderInfo {
        FolderInfo {
            chemin: chemin.into(),
            vues,
            total,
        }
    }

    #[test]
    fn ordre_dossiers_ajout_preserve_ordre() {
        let infos = vec![fi("alpha", 0, 1), fi("beta", 0, 1), fi("gamma", 0, 1)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "");
        assert_eq!(res, vec![0, 1, 2]);
    }

    #[test]
    fn ordre_dossiers_nom_tri_insensible() {
        let infos = vec![fi("Zebra", 0, 0), fi("apple", 0, 0), fi("Mango", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Nom, "");
        assert_eq!(res, vec![1, 2, 0]);
    }

    #[test]
    fn ordre_dossiers_avancement_decroissant() {
        let infos = vec![fi("a", 2, 4), fi("b", 3, 3), fi("c", 0, 5), fi("d", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Avancement, "");
        assert_eq!(res, vec![1, 0, 2, 3]);
    }

    #[test]
    fn ordre_dossiers_filtre_sous_chaine() {
        let infos = vec![fi("Artist", 0, 0), fi("zebra", 0, 0), fi("Martial", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "art");
        assert_eq!(res, vec![0, 2]);
    }

    #[test]
    fn ordre_dossiers_filtre_vide_tout_passe() {
        let infos = vec![fi("a", 0, 0), fi("b", 0, 0), fi("c", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "");
        assert_eq!(res.len(), 3);
    }

    #[test]
    fn ordre_dossiers_indices_originaux_preservation() {
        let infos = vec![fi("Zebra", 0, 0), fi("Apple", 0, 0), fi("Mango", 0, 0)];
        let reference = ["Zebra", "Apple", "Mango"];
        let ordre = ordre_dossiers(&infos, FolderSort::Nom, "");
        let premier_idx = ordre[0];
        assert_eq!(reference[premier_idx], "Apple");
    }
}
```

- [ ] **Step 2 : Ajouter `mod folders;` dans `main.rs`**

Dans le bloc de declarations de modules (apres `mod ds;`), ajouter la ligne `mod folders;` :

Remplacer :
```rust
mod config;
mod ds;
mod hotkeys;
```
Par :
```rust
mod config;
mod ds;
mod folders;
mod hotkeys;
```

- [ ] **Step 3 : Ajouter l'import dans `main.rs`**

Apres la ligne `use crate::ds::*;`, ajouter :
```rust
use crate::folders::{FolderInfo, ordre_dossiers};
```

- [ ] **Step 4 : Supprimer `FolderInfo` et `ordre_dossiers` de `main.rs`**

Supprimer le bloc (environ lignes 1226-1270) :
```rust
/// Informations resumees sur un dossier pour le tri et la synthese de la liste.
pub struct FolderInfo {
    pub chemin: String,
    pub vues: usize,
    pub total: usize,
}

/// Renvoie les indices originaux de `infos` selon le tri et le filtre.
/// Le filtre est une sous-chaine insensible a la casse sur le chemin complet.
/// Un filtre vide laisse passer tous les dossiers.
/// La fonction ne modifie jamais l'ordre de config.folders ni de folder_images.
pub fn ordre_dossiers(infos: &[FolderInfo], tri: FolderSort, filtre: &str) -> Vec<usize> {
    let filtre_lower = filtre.to_lowercase();
    let mut indices: Vec<usize> = (0..infos.len())
        .filter(|&i| {
            filtre_lower.is_empty() || infos[i].chemin.to_lowercase().contains(&filtre_lower)
        })
        .collect();
    match tri {
        FolderSort::Ajout => {}
        FolderSort::Nom => {
            let mut keyed: Vec<(usize, String)> = indices
                .iter()
                .map(|&i| (i, infos[i].chemin.to_lowercase()))
                .collect();
            keyed.sort_by(|(_, a), (_, b)| a.cmp(b));
            indices = keyed.into_iter().map(|(i, _)| i).collect();
        }
        FolderSort::Avancement => {
            indices.sort_by(|&a, &b| {
                let ratio = |info: &FolderInfo| -> (bool, std::cmp::Reverse<u64>) {
                    if info.total == 0 {
                        return (true, std::cmp::Reverse(0));
                    }
                    let r = info.vues as u64 * 1_000_000 / info.total as u64;
                    (false, std::cmp::Reverse(r))
                };
                ratio(&infos[a]).cmp(&ratio(&infos[b]))
            });
        }
    }
    indices
}
```

- [ ] **Step 5 : Supprimer `mod ordre_dossiers_tests` de `main.rs`**

Supprimer le bloc complet (environ lignes 1347-1410) :
```rust
#[cfg(test)]
mod ordre_dossiers_tests {
    use super::{ordre_dossiers, FolderInfo, FolderSort};
    // ... (6 tests)
}
```

- [ ] **Step 6 : Verifier que la suite de tests passe**

```
cargo test
```

Attendu : `test result: ok. 56 passed` (le nombre reste identique car les tests ont migre).

- [ ] **Step 7 : Commit**

```
git add src/folders.rs src/main.rs
git commit -m "refactor: extraire FolderInfo + ordre_dossiers vers folders.rs"
```

---

## Task 2 : Etendre `src/hotkeys.rs` avec les helpers egui

**Files:**
- Modify: `src/hotkeys.rs`
- Modify: `src/main.rs`

- [ ] **Step 1 : Ajouter les trois fonctions a la fin de `src/hotkeys.rs`**

Ajouter apres la fermeture du `impl HotkeyManager` (ligne 129), avant la fin du fichier :

```rust
/// Convertit une touche egui en code physique global-hotkey ("KeyV", "Space", etc.).
/// Renvoie None pour les touches non prises en charge (modificateurs, touches systeme, etc.).
pub fn egui_key_to_code(key: egui::Key) -> Option<&'static str> {
    use egui::Key::*;
    match key {
        A => Some("KeyA"),
        B => Some("KeyB"),
        C => Some("KeyC"),
        D => Some("KeyD"),
        E => Some("KeyE"),
        F => Some("KeyF"),
        G => Some("KeyG"),
        H => Some("KeyH"),
        I => Some("KeyI"),
        J => Some("KeyJ"),
        K => Some("KeyK"),
        L => Some("KeyL"),
        M => Some("KeyM"),
        N => Some("KeyN"),
        O => Some("KeyO"),
        P => Some("KeyP"),
        Q => Some("KeyQ"),
        R => Some("KeyR"),
        S => Some("KeyS"),
        T => Some("KeyT"),
        U => Some("KeyU"),
        V => Some("KeyV"),
        W => Some("KeyW"),
        X => Some("KeyX"),
        Y => Some("KeyY"),
        Z => Some("KeyZ"),
        Num0 => Some("Digit0"),
        Num1 => Some("Digit1"),
        Num2 => Some("Digit2"),
        Num3 => Some("Digit3"),
        Num4 => Some("Digit4"),
        Num5 => Some("Digit5"),
        Num6 => Some("Digit6"),
        Num7 => Some("Digit7"),
        Num8 => Some("Digit8"),
        Num9 => Some("Digit9"),
        Space => Some("Space"),
        ArrowDown => Some("ArrowDown"),
        ArrowLeft => Some("ArrowLeft"),
        ArrowRight => Some("ArrowRight"),
        ArrowUp => Some("ArrowUp"),
        _ => None,
    }
}

/// Formate un combo de raccourci pour l'affichage (notation technique -> lisible).
/// "super+shift+KeyV" -> "Win+Maj+V", "super+shift+Space" -> "Win+Maj+Espace".
pub fn display_combo(combo: &str) -> String {
    combo
        .split('+')
        .map(|p| match p {
            "super" => "Win".to_string(),
            "shift" => "Maj".to_string(),
            "ctrl" => "Ctrl".to_string(),
            "alt" => "Alt".to_string(),
            "Space" => "Espace".to_string(),
            "Enter" => "Entree".to_string(),
            "Escape" => "Echap".to_string(),
            "Backspace" => "Retarr".to_string(),
            "Delete" => "Suppr".to_string(),
            "Tab" => "Tab".to_string(),
            "ArrowUp" => "Haut".to_string(),
            "ArrowDown" => "Bas".to_string(),
            "ArrowLeft" => "Gauche".to_string(),
            "ArrowRight" => "Droite".to_string(),
            other => other
                .strip_prefix("Key")
                .or_else(|| other.strip_prefix("Digit"))
                .unwrap_or(other)
                .to_string(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Construit la chaine combo global-hotkey a partir des modificateurs et du code.
/// Ordre des modificateurs : super (Win), shift, control, alt.
pub fn build_combo_str(ctrl: bool, alt: bool, shift: bool, win: bool, code: &str) -> String {
    let mut s = String::new();
    if win {
        s.push_str("super+");
    }
    if shift {
        s.push_str("shift+");
    }
    if ctrl {
        s.push_str("control+");
    }
    if alt {
        s.push_str("alt+");
    }
    s.push_str(code);
    s
}

#[cfg(test)]
mod hotkey_ui_tests {
    use super::{build_combo_str, display_combo, egui_key_to_code};

    #[test]
    fn mappe_lettres_et_espace() {
        assert_eq!(egui_key_to_code(egui::Key::V), Some("KeyV"));
        assert_eq!(egui_key_to_code(egui::Key::Space), Some("Space"));
    }

    #[test]
    fn mappe_chiffres() {
        assert_eq!(egui_key_to_code(egui::Key::Num0), Some("Digit0"));
        assert_eq!(egui_key_to_code(egui::Key::Num9), Some("Digit9"));
    }

    #[test]
    fn mappe_fleches() {
        assert_eq!(egui_key_to_code(egui::Key::ArrowUp), Some("ArrowUp"));
        assert_eq!(egui_key_to_code(egui::Key::ArrowDown), Some("ArrowDown"));
    }

    #[test]
    fn build_combo_super_shift() {
        assert_eq!(
            build_combo_str(false, false, true, true, "KeyV"),
            "super+shift+KeyV"
        );
    }

    #[test]
    fn build_combo_ctrl_alt() {
        assert_eq!(
            build_combo_str(true, true, false, false, "KeyN"),
            "control+alt+KeyN"
        );
    }

    #[test]
    fn display_combo_super_shift_key() {
        assert_eq!(display_combo("super+shift+KeyV"), "Win+Maj+V");
    }

    #[test]
    fn display_combo_espace() {
        assert_eq!(display_combo("super+shift+Space"), "Win+Maj+Espace");
    }
}
```

- [ ] **Step 2 : Mettre a jour les appels dans `main.rs` (update)**

Dans la fonction `update`, trois endroits a qualifier :

Remplacer (dans le bloc capture, environ ligne 610) :
```rust
let combo = build_combo_str(
    self.capture_ctrl,
    self.capture_alt,
    self.capture_shift,
    self.capture_win,
    code,
);
```
Par :
```rust
let combo = hotkeys::build_combo_str(
    self.capture_ctrl,
    self.capture_alt,
    self.capture_shift,
    self.capture_win,
    code,
);
```

Remplacer (dans le bloc capture, environ ligne 605) :
```rust
} => egui_key_to_code(*key),
```
Par :
```rust
} => hotkeys::egui_key_to_code(*key),
```

Remplacer (dans la section raccourcis de l'UI, environ ligne 777) :
```rust
&format!("{} (deja utilise)", display_combo(combo)),
```
Par :
```rust
&format!("{} (deja utilise)", hotkeys::display_combo(combo)),
```

Et (quelques lignes plus bas) :
```rust
ui.label(display_combo(combo));
```
Par :
```rust
ui.label(hotkeys::display_combo(combo));
```

- [ ] **Step 3 : Supprimer les trois fonctions de `main.rs`**

Supprimer le bloc `egui_key_to_code` (environ lignes 1143-1193) :
```rust
/// Convertit une touche egui en code physique global-hotkey (`"KeyV"`, `"Space"`, etc.).
///
/// Renvoie `None` pour les touches non prises en charge (modificateurs, touches
/// système, etc.). Fonction pure pour faciliter les tests unitaires.
fn egui_key_to_code(key: egui::Key) -> Option<&'static str> {
    // ... (tout le match)
}
```

Supprimer le bloc `display_combo` (environ lignes 1196-1224) :
```rust

/// Formate un combo de raccourci pour l'affichage (notation technique -> lisible).
/// "super+shift+KeyV" -> "Win+Maj+V", "super+shift+Space" -> "Win+Maj+Espace".
fn display_combo(combo: &str) -> String {
    // ... (tout le corps)
}
```

Supprimer le bloc `build_combo_str` (environ lignes 1272-1292) :
```rust
/// Construit la chaîne combo global-hotkey à partir des modificateurs et du code.
///
/// Ordre des modificateurs : super (Win), shift, control, alt — conformément
/// à la convention de `HotKey::into_string` de la crate.
fn build_combo_str(ctrl: bool, alt: bool, shift: bool, win: bool, code: &str) -> String {
    // ... (tout le corps)
}
```

- [ ] **Step 4 : Reduire `mod hotkey_ui_tests` dans `main.rs`**

Le bloc `hotkey_ui_tests` actuel contient 10 tests. Retirer les 5 qui ont migre vers `hotkeys.rs` (`mappe_*`, `build_combo_*`) et ne garder que les 5 qui testent `rotation_status` et `elide_start` :

```rust
#[cfg(test)]
mod hotkey_ui_tests {
    use super::{rotation_status, RotationStatus};

    #[test]
    fn statut_aucune_image_quand_total_nul() {
        assert_eq!(rotation_status(0, 0), RotationStatus::NoImages);
    }

    #[test]
    fn statut_toutes_vues_quand_aucune_restante() {
        assert_eq!(rotation_status(10, 0), RotationStatus::AllSeen);
    }

    #[test]
    fn statut_restantes_sinon() {
        assert_eq!(rotation_status(10, 3), RotationStatus::Remaining(3));
    }

    #[test]
    fn elide_court_inchange() {
        assert_eq!(super::elide_start("abc", 10), "abc");
    }

    #[test]
    fn elide_long_garde_la_fin() {
        assert_eq!(super::elide_start("0123456789ABCDEF", 10), "\u{2026}789ABCDEF");
    }
}
```

- [ ] **Step 5 : Verifier que la suite de tests passe**

```
cargo test
```

Attendu : `test result: ok. 56 passed` (2 tests en plus dans hotkeys, 7 de moins dans main — net 0 sur les fonctions restantes, mais le nombre total augmente de 2 grace aux nouveaux tests `display_combo_*`). Verifier qu'il n'y a pas d'erreur de compilation.

Note : si le total devient 58, c'est normal (2 nouveaux tests `display_combo_*` ajoutes dans hotkeys).

- [ ] **Step 6 : Commit**

```
git add src/hotkeys.rs src/main.rs
git commit -m "refactor: extraire egui_key_to_code + build_combo_str + display_combo vers hotkeys.rs"
```

---

## Task 3 : Ajouter `theme_preference` a `src/config.rs`

**Files:**
- Modify: `src/config.rs`
- Modify: `src/main.rs`

- [ ] **Step 1 : Ajouter `theme_preference` a la fin de `src/config.rs`**

Ajouter juste avant le bloc `#[cfg(test)]` de `config.rs` :

```rust
/// Convertit la preference de theme persistee en preference egui.
pub fn theme_preference(mode: ThemeMode) -> egui::ThemePreference {
    match mode {
        ThemeMode::Light => egui::ThemePreference::Light,
        ThemeMode::Dark => egui::ThemePreference::Dark,
        ThemeMode::Auto => egui::ThemePreference::System,
    }
}
```

- [ ] **Step 2 : Mettre a jour l'appel dans `main.rs`**

Dans `update()`, environ ligne 530, remplacer :
```rust
ctx.set_theme(theme_preference(self.config.theme));
```
Par :
```rust
ctx.set_theme(config::theme_preference(self.config.theme));
```

- [ ] **Step 3 : Supprimer `theme_preference` de `main.rs`**

Supprimer le bloc (environ lignes 518-525) :
```rust
/// Convertit la préférence de thème persistée en préférence egui.
fn theme_preference(mode: ThemeMode) -> egui::ThemePreference {
    match mode {
        ThemeMode::Light => egui::ThemePreference::Light,
        ThemeMode::Dark => egui::ThemePreference::Dark,
        ThemeMode::Auto => egui::ThemePreference::System,
    }
}
```

- [ ] **Step 4 : Verifier que la suite de tests passe**

```
cargo test
```

Attendu : `test result: ok. NN passed` sans echec.

- [ ] **Step 5 : Commit**

```
git add src/config.rs src/main.rs
git commit -m "refactor: extraire theme_preference vers config.rs"
```

---

## Verification finale

Apres les 3 commits :

```
cargo test
cargo clippy -- -D warnings
```

Les deux commandes doivent passer sans erreur ni avertissement.
