# Contrôle et nettoyage des fonds — Plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ajouter la revue/nettoyage des fonds par écran (Corbeille, bannissement), des raccourcis globaux personnalisables, et un fonctionnement d'arrière-plan piloté depuis l'icône de la zone de notification.

**Architecture:** On conserve l'app egui + COM existante. On ajoute des modules focalisés (`shellops`, `hotkeys`, `tray`), on étend `config` (banned + hotkeys) et `scanner` (`Playlist::remove`). Aucune image décodée côté app : on ne stocke que des chemins ; les aperçus passent par la visionneuse Windows. Raccourcis et tray sont event-driven (réveil via `ctx.request_repaint()`).

**Tech Stack:** Rust, eframe/egui 0.29, windows 0.58 (COM/Shell/Registry), global-hotkey, tray-icon.

**Spec de référence:** `docs/archive/superpowers/specs/2026-06-21-controle-fonds-design.md`

**Convention projet:** code en anglais, commentaires/docstrings en français, pas d'emoji. Barrière de fin de phase (PowerShell, `$env:Path` doit inclure `~/.cargo/bin`) :
```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

**Note git:** le dépôt n'est pas encore initialisé. Les étapes « Commit » supposent un `git init` préalable ; si le dépôt reste non versionné, ignorer ces étapes (ne pas bloquer la phase dessus).

**Méthode de vérification Win32:** avant d'utiliser une fonction/constante du crate `windows`, vérifier sa signature réelle avec un grep dans
`~/.cargo/registry/src/index.crates.io-*/windows-0.58.0/src/Windows/Win32/...`
(les signatures 0.58 diffèrent parfois de la doc). Adapter le code à ce qui est résolu, jamais l'inverse.

---

## Fichiers touchés

- `src/config.rs` — modifier : champs `banned`, `hotkeys` (+ struct `Hotkeys`).
- `src/scanner.rs` — modifier : `Playlist::remove` (+ tests).
- `src/shellops.rs` — créer : `recycle`, `open_in_viewer`.
- `src/wallpaper.rs` — modifier : `monitor_rect`.
- `src/main.rs` — modifier : suivi des lots, panneau de revue, intégration hotkeys/tray, gestion fenêtre/arg.
- `src/hotkeys.rs` — créer : enregistrement et drainage des raccourcis globaux.
- `src/tray.rs` — créer : icône, menu, drainage des évènements tray.
- `src/startup.rs` — modifier : écrire `"<exe>" --tray`.
- `Cargo.toml` — modifier : deps `global-hotkey`, `tray-icon` ; features windows.
- `README.md`, `CHANGELOG.md` — modifier : documentation + checklist.

---

# PHASE 1 — Cœur (sans hotkey ni tray)

But : suivi lot courant/précédent, bannissement persistant, suppression Corbeille, `Playlist::remove`, panneau de revue par écran accessible via boutons in-app, remplacement auto par écran.

## Task 1.1 : champ `banned` dans la config

**Files:**
- Modify: `src/config.rs`
- Test: `src/config.rs` (module `tests`)

- [ ] **Step 1 : test d'échec — migration et round-trip de `banned`**

Ajouter dans `mod tests` :
```rust
#[test]
fn banned_round_trip() {
    let path = temp_path("banned_rt");
    let config = Config {
        folders: vec![PathBuf::from("C:/a")],
        interval_secs: 300,
        banned: vec![PathBuf::from("C:/a/bad.jpg")],
    };
    config.save(&path).unwrap();
    let loaded = Config::load(&path);
    assert_eq!(config, loaded);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn config_sans_banned_migre_vers_vide() {
    let path = temp_path("banned_migr");
    std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
    let loaded = Config::load(&path);
    assert!(loaded.banned.is_empty());
    let _ = std::fs::remove_file(&path);
}
```

- [ ] **Step 2 : exécuter, vérifier l'échec de compilation/test**

Run: `cargo test config:: -- --nocapture`
Expected: échec (champ `banned` inexistant).

- [ ] **Step 3 : ajouter le champ avec `#[serde(default)]`**

Dans `struct Config`, après `interval_secs` :
```rust
    /// Images bannies : exclues de la rotation, fichiers non touchés.
    #[serde(default)]
    pub banned: Vec<PathBuf>,
```
Dans `impl Default for Config`, ajouter `banned: Vec::new(),`.

- [ ] **Step 4 : tests au vert**

Run: `cargo test config::`
Expected: PASS (tous les tests config).

- [ ] **Step 5 : commit**

```
git add src/config.rs
git commit -m "feat(config): champ banned avec migration serde"
```

## Task 1.2 : `Playlist::remove`

**Files:**
- Modify: `src/scanner.rs`
- Test: `src/scanner.rs` (module `tests`)

- [ ] **Step 1 : test d'échec**

Ajouter dans `mod tests` :
```rust
#[test]
fn remove_retire_toutes_occurrences_et_garde_le_cycle() {
    let paths: Vec<PathBuf> = (0..5).map(|i| PathBuf::from(i.to_string())).collect();
    let mut pl = Playlist::new(paths);
    // Avance le curseur au milieu.
    let _ = pl.next_batch(2);
    pl.remove(Path::new("2"));
    assert_eq!(pl.len(), 4);
    // Un cycle complet ne contient plus "2" et ne répète pas avant épuisement.
    let mut seen = std::collections::HashSet::new();
    for _ in 0..pl.len() {
        let p = pl.next_batch(1).unwrap().remove(0);
        assert_ne!(p, PathBuf::from("2"));
        seen.insert(p);
    }
    assert_eq!(seen.len(), 4);
}

#[test]
fn remove_absent_ne_change_rien() {
    let mut pl = Playlist::new(vec![PathBuf::from("a"), PathBuf::from("b")]);
    pl.remove(Path::new("zzz"));
    assert_eq!(pl.len(), 2);
}
```

- [ ] **Step 2 : exécuter, vérifier l'échec**

Run: `cargo test scanner::tests::remove`
Expected: échec (méthode `remove` inexistante).

- [ ] **Step 3 : implémenter `remove`**

Dans `impl Playlist`, retirer l'attribut `#[allow(dead_code)]` de `len` (désormais utilisée) si clippy le réclame ensuite, et ajouter :
```rust
    /// Retire toutes les occurrences de `path` de la playlist en préservant la
    /// cohérence du curseur (les éléments déjà passés restent passés).
    pub fn remove(&mut self, path: &Path) {
        let mut i = 0;
        while i < self.order.len() {
            if self.order[i] == path {
                self.order.remove(i);
                if self.cursor > i {
                    self.cursor -= 1;
                }
            } else {
                i += 1;
            }
        }
    }
```

- [ ] **Step 4 : tests au vert**

Run: `cargo test scanner::`
Expected: PASS.

- [ ] **Step 5 : commit**

```
git add src/scanner.rs
git commit -m "feat(scanner): Playlist::remove"
```

## Task 1.3 : module `shellops` (Corbeille + visionneuse)

**Files:**
- Create: `src/shellops.rs`
- Modify: `src/main.rs` (déclarer `mod shellops;`), `Cargo.toml` (feature `Win32_UI_WindowsAndMessaging`)

- [ ] **Step 1 : vérifier les signatures**

Grep dans le crate résolu :
- `SHFILEOPSTRUCTW` (types des champs `wFunc`, `pFrom`, `fFlags`), `SHFileOperationW`, `FO_DELETE`, `FOF_ALLOWUNDO`, `FOF_NOCONFIRMATION`, `FOF_SILENT` dans `.../Win32/UI/Shell/mod.rs`.
- `ShellExecuteW` et `SW_SHOWNORMAL` (`.../Win32/UI/Shell/mod.rs` et `.../Win32/UI/WindowsAndMessaging/mod.rs`).
Adapter les conversions de type (`as u32`/`as u16`) au réel.

- [ ] **Step 2 : ajouter la feature windows**

Dans `Cargo.toml`, section `[dependencies.windows] features`, ajouter `"Win32_UI_WindowsAndMessaging"` (et garder `"Win32_UI_Shell"`).

- [ ] **Step 3 : écrire `src/shellops.rs`**

```rust
//! Opérations shell Windows : envoi à la Corbeille et ouverture dans la
//! visionneuse par défaut. Aucune image n'est décodée côté application ;
//! le shell s'en charge.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows::core::{w, PCWSTR};
use windows::Win32::UI::Shell::{
    SHFileOperationW, ShellExecuteW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT, FO_DELETE,
    SHFILEOPSTRUCTW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Envoie `path` à la Corbeille (réversible). `pFrom` doit être terminé par un
/// double caractère nul.
pub fn recycle(path: &Path) -> windows::core::Result<()> {
    let mut from: Vec<u16> = path.as_os_str().encode_wide().collect();
    from.push(0);
    from.push(0);
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE as u32,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT) as u16,
        ..Default::default()
    };
    let rc = unsafe { SHFileOperationW(&mut op) };
    if rc == 0 {
        Ok(())
    } else {
        Err(windows::core::Error::from_hresult(windows::core::HRESULT(rc)))
    }
}

/// Ouvre `path` dans l'application associée (visionneuse d'images par défaut).
pub fn open_in_viewer(path: &Path) {
    let file: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}
```
Note : si les types de `wFunc`/`fFlags` diffèrent (ex. wrappers nouveaux types), adapter selon le grep de l'étape 1.

Déclarer `mod shellops;` dans `src/main.rs` (avec les autres `mod`).

- [ ] **Step 4 : vérification contrôlée de la Corbeille**

Ajouter temporairement dans `shellops.rs` un `#[cfg(test)] mod tmp_tests` :
```rust
#[cfg(test)]
mod tmp_tests {
    use super::*;
    #[test]
    fn recycle_envoie_a_la_corbeille() {
        let p = std::env::temp_dir().join(format!("wr_recycle_{}.png", std::process::id()));
        std::fs::write(&p, b"x").unwrap();
        recycle(&p).unwrap();
        assert!(!p.exists());
    }
}
```
Run: `cargo test shellops`
Expected: PASS, le fichier n'existe plus.
Puis RETIRER ce `tmp_tests` (ne pas livrer un test qui dépend de la Corbeille).

- [ ] **Step 5 : commit**

```
git add src/shellops.rs src/main.rs Cargo.toml
git commit -m "feat(shellops): Corbeille (FOF_ALLOWUNDO) et ouverture visionneuse"
```

## Task 1.4 : `monitor_rect` dans `wallpaper.rs`

**Files:**
- Modify: `src/wallpaper.rs`

- [ ] **Step 1 : vérifier `GetMonitorRECT` et `RECT`**

Grep `fn GetMonitorRECT` dans `.../Win32/UI/Shell/mod.rs` ; confirmer le retour `Result<RECT>` et le type d'argument `PCWSTR`.

- [ ] **Step 2 : ajouter la fonction**

Dans `src/wallpaper.rs`, importer `RECT` :
```rust
use windows::Win32::Foundation::RECT;
```
et ajouter :
```rust
/// Rectangle (coordonnées virtuelles) du moniteur d'index `index`.
///
/// Sert à afficher la résolution de chaque écran dans le panneau de revue.
pub fn monitor_rect(dw: &IDesktopWallpaper, index: u32) -> windows::core::Result<RECT> {
    unsafe {
        let id = dw.GetMonitorDevicePathAt(index)?;
        dw.GetMonitorRECT(PCWSTR(id.as_ptr()))
    }
}
```

- [ ] **Step 3 : compiler**

Run: `cargo build`
Expected: succès (warning d'inutilisation acceptable jusqu'à la Task 1.5).

- [ ] **Step 4 : commit**

```
git add src/wallpaper.rs
git commit -m "feat(wallpaper): monitor_rect via GetMonitorRECT"
```

## Task 1.5 : suivi des lots + panneau de revue (main.rs)

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1 : état**

Ajouter en haut (après les `use`) :
```rust
/// Quel lot le panneau de revue affiche.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReviewKind {
    Current,
    Previous,
}
```
Ajouter aux champs de `App` :
```rust
    current_batch: Vec<PathBuf>,
    previous_batch: Vec<PathBuf>,
    review: Option<ReviewKind>,
```
Les initialiser dans `App::new` (`Vec::new()`, `Vec::new()`, `None`).

- [ ] **Step 2 : filtrer les bannies à la construction de la playlist**

Dans `refresh` :
```rust
    fn refresh(&mut self) {
        let banned = &self.config.banned;
        let paths: Vec<PathBuf> = scan_folders(&self.config.folders)
            .into_iter()
            .filter(|p| !banned.contains(p))
            .collect();
        let count = paths.len();
        self.playlist = Some(Playlist::new(paths));
        self.status = format!("{count} image(s) trouvée(s)");
    }
```

- [ ] **Step 3 : mémoriser courant/précédent dans `apply_next`**

Au début de `apply_next`, juste avant d'appliquer le nouveau lot (après le `if let Some(batch) = ...`), remplacer la boucle d'application par :
```rust
        if let Some(batch) = pl.next_batch(self.monitor_count as usize) {
            self.previous_batch = std::mem::take(&mut self.current_batch);
            for (i, path) in batch.iter().enumerate() {
                if let Err(e) = wallpaper::set_wallpaper(&self.dw, i as u32, path) {
                    self.status = format!("Erreur: {e}");
                    return;
                }
            }
            self.current_batch = batch;
            self.status = "Fond(s) appliqué(s)".into();
        }
```

- [ ] **Step 4 : helpers d'action**

Ajouter à `impl App` :
```rust
    /// Tire une nouvelle image pour l'écran `i` et l'applique immédiatement.
    fn replace_on_screen(&mut self, i: usize) {
        if let Some(pl) = self.playlist.as_mut() {
            if let Some(mut batch) = pl.next_batch(1) {
                let path = batch.remove(0);
                if wallpaper::set_wallpaper(&self.dw, i as u32, &path).is_ok() {
                    if i < self.current_batch.len() {
                        self.current_batch[i] = path;
                    }
                }
            }
        }
    }

    /// Bannit `path` (exclu durablement, fichier intact).
    fn ban(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
        if !self.config.banned.contains(&path) {
            self.config.banned.push(path.clone());
            let _ = self.config.save(&self.config_path);
        }
        if let Some(pl) = self.playlist.as_mut() {
            pl.remove(&path);
        }
        if kind == ReviewKind::Current {
            self.replace_on_screen(screen);
        }
        self.status = "Image bannie".into();
    }

    /// Envoie `path` à la Corbeille.
    fn recycle(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
        match shellops::recycle(&path) {
            Ok(()) => {
                if let Some(pl) = self.playlist.as_mut() {
                    pl.remove(&path);
                }
                if kind == ReviewKind::Current {
                    self.replace_on_screen(screen);
                }
                self.status = "Image envoyée à la Corbeille".into();
            }
            Err(e) => self.status = format!("Erreur Corbeille: {e}"),
        }
    }
```

- [ ] **Step 5 : UI — boutons d'ouverture de la revue + panneau**

Dans le `CentralPanel`, après le bouton Démarrer/Arrêter, ajouter :
```rust
            ui.horizontal(|ui| {
                if ui.button("Revoir en cours").clicked() {
                    self.review = Some(ReviewKind::Current);
                }
                if ui.button("Revoir précédentes").clicked() {
                    self.review = Some(ReviewKind::Previous);
                }
            });

            if let Some(kind) = self.review {
                let batch = match kind {
                    ReviewKind::Current => self.current_batch.clone(),
                    ReviewKind::Previous => self.previous_batch.clone(),
                };
                ui.separator();
                ui.label(match kind {
                    ReviewKind::Current => "Images en cours :",
                    ReviewKind::Previous => "Images précédentes :",
                });
                for (i, path) in batch.iter().enumerate() {
                    let dims = wallpaper::monitor_rect(&self.dw, i as u32)
                        .map(|r| format!("{}x{}", r.right - r.left, r.bottom - r.top))
                        .unwrap_or_default();
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    ui.horizontal(|ui| {
                        ui.label(format!("Écran {} ({dims}) — {name}", i + 1));
                        if ui.small_button("Ouvrir").clicked() {
                            shellops::open_in_viewer(path);
                        }
                        if ui.small_button("Bannir").clicked() {
                            self.ban(path.clone(), i, kind);
                        }
                        if ui.small_button("Corbeille").clicked() {
                            self.recycle(path.clone(), i, kind);
                        }
                    });
                }
                if ui.button("Fermer la revue").clicked() {
                    self.review = None;
                }
            }
```

- [ ] **Step 6 : barrière de phase**

Run (chaque commande, attendre le succès) :
```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```
Expected: tout au vert.

- [ ] **Step 7 : commit**

```
git add src/main.rs
git commit -m "feat: revue par écran, bannissement, Corbeille, remplacement auto"
```

**Vérification manuelle Phase 1 (Opus / utilisateur) :** lancer l'app, Démarrer, « Revoir en cours », tester Ouvrir/Bannir/Corbeille, vérifier le remplacement sur l'écran concerné et que l'image bannie ne réapparaît pas après Rafraîchir.

---

# PHASE 2 — Raccourcis globaux personnalisables

But : 4 actions (revue en cours, revue précédentes, suivant, pause) déclenchées par des raccourcis globaux, configurables dans l'UI, persistés, avec détection de conflit. Réveil de l'UI fenêtre masquée.

> **STATUT : LIVRÉ (2026-06-21), barrière complète verte (24 tests).**
> Commits : `07cbcba` (config), `f717ee1` (hotkeys + dispatch), `3049a61` (UI + conflit).
> Version résolue : `global-hotkey 0.6.4`.
>
> Déviations imposées par l'API réelle (vs code de référence du plan) :
> 1. `GlobalHotKeyEvent::set_event_handler` (OnceCell) invalide `receiver()` : on ne peut pas
>    utiliser les deux. Solution retenue : `Arc<SharedState>` (map id->action + file `pending`) ;
>    le handler remplit la file et appelle `request_repaint()`, `poll()` draine la file.
>    (Le `poll()` du plan via `GlobalHotKeyEvent::receiver().try_recv()` est donc abandonné.)
> 2. `GlobalHotKeyManager::new()` renvoie `Result`, pas `Option` -> `.ok()?`.
> 3. egui ne remonte pas la touche Windows (interceptée OS) et `egui::Modifiers` n'a pas de
>    champ `super`. La case « Win » est un booléen manuel (`capture_win`, défaut true), pas une
>    détection d'event. Champ `capture_mods: egui::Modifiers` du plan remplacé par 4 bool.
> 4. Modificateurs : un seul bloc de cases en haut de section (au lieu de 4 cases par ligne
>    d'action). Pas de perte fonctionnelle : on coche avant chaque « Définir la touche », donc
>    chaque action peut avoir des modificateurs distincts ; seule l'ergonomie diffère.
> 5. Fenêtre élargie 540 -> 640 px pour loger la section « Raccourcis ».
> 6. `apply()` désenregistre réellement via `manager.unregister_all(&registered)` (le plan
>    laissait l'option ouverte).

## Task 2.1 : dépendance et struct `Hotkeys`

**Files:**
- Modify: `Cargo.toml`, `src/config.rs`
- Test: `src/config.rs`

- [x] **Step 1 : ajouter la dépendance**

Dans `Cargo.toml [dependencies]` : `global-hotkey = "0.6"` (vérifier la version résolue ; ajuster si besoin).

- [x] **Step 2 : test d'échec — défauts et round-trip**

Dans `config::tests` :
```rust
#[test]
fn hotkeys_defaut_non_vides() {
    let h = Hotkeys::default();
    assert!(!h.review_current.is_empty());
    assert!(!h.next.is_empty());
}

#[test]
fn config_sans_hotkeys_migre_vers_defaut() {
    let path = temp_path("hk_migr");
    std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
    let loaded = Config::load(&path);
    assert_eq!(loaded.hotkeys, Hotkeys::default());
    let _ = std::fs::remove_file(&path);
}
```

- [x] **Step 3 : implémenter `Hotkeys`**

Dans `src/config.rs` :
```rust
/// Combinaisons de raccourcis (format texte parsable par global-hotkey).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Hotkeys {
    pub review_current: String,
    pub review_previous: String,
    pub next: String,
    pub pause: String,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            review_current: "super+shift+KeyV".into(),
            review_previous: "super+shift+KeyB".into(),
            next: "super+shift+KeyN".into(),
            pause: "super+shift+Space".into(),
        }
    }
}
```
Dans `struct Config`, ajouter `#[serde(default)] pub hotkeys: Hotkeys,` et dans `Default` `hotkeys: Hotkeys::default(),`. Adapter les constructions de `Config` dans les tests existants (ajouter `hotkeys: Hotkeys::default()`, `banned: Vec::new()` là où un littéral complet est utilisé) — ou utiliser `..Default::default()`.

- [x] **Step 4 : vérifier le format de chaîne global-hotkey**

Écrire un test prouvant que les défauts se parsent :
```rust
#[test]
fn hotkeys_defaut_parsent() {
    use std::str::FromStr;
    let h = Hotkeys::default();
    for s in [&h.review_current, &h.review_previous, &h.next, &h.pause] {
        global_hotkey::hotkey::HotKey::from_str(s).expect("combo parsable");
    }
}
```
Si le parsing échoue, corriger le format des défauts selon ce que `HotKey::from_str` accepte (vérifier la doc/source de global-hotkey résolu : modificateurs `super`/`shift`/`control`/`alt` + `Code` type `KeyV`, `Space`).

- [x] **Step 5 : tests au vert + commit**

Run: `cargo test config::`
```
git add Cargo.toml src/config.rs
git commit -m "feat(config): hotkeys configurables + defauts"
```

## Task 2.2 : module `hotkeys`

**Files:**
- Create: `src/hotkeys.rs`
- Modify: `src/main.rs` (`mod hotkeys;`)

- [x] **Step 1 : définir l'action et le manager**

```rust
//! Raccourcis clavier globaux (global-hotkey). Event-driven : aucun polling.
//! L'UI est réveillée fenêtre masquée via le gestionnaire d'évènements.

use crate::config::Hotkeys;
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyManager, GlobalHotKeyEvent};
use std::collections::HashMap;
use std::str::FromStr;

/// Action déclenchée par un raccourci.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    ReviewCurrent,
    ReviewPrevious,
    Next,
    Pause,
}

/// Gère l'enregistrement des raccourcis et le mapping id -> action.
pub struct HotkeyManager {
    manager: GlobalHotKeyManager,
    map: HashMap<u32, HotkeyAction>,
}

impl HotkeyManager {
    pub fn new() -> Option<Self> {
        let manager = GlobalHotKeyManager::new().ok()?;
        Some(Self { manager, map: HashMap::new() })
    }

    /// Réenregistre tous les raccourcis depuis la config. Renvoie la liste des
    /// actions dont l'enregistrement a échoué (conflit / combo invalide).
    pub fn apply(&mut self, hk: &Hotkeys) -> Vec<HotkeyAction> {
        // Désenregistre l'existant.
        for (_, _) in self.map.drain() {}
        // (global-hotkey : réenregistrer un manager neuf est le plus simple ;
        //  sinon utiliser unregister_all si disponible dans la version résolue.)
        let mut failed = Vec::new();
        for (action, combo) in [
            (HotkeyAction::ReviewCurrent, &hk.review_current),
            (HotkeyAction::ReviewPrevious, &hk.review_previous),
            (HotkeyAction::Next, &hk.next),
            (HotkeyAction::Pause, &hk.pause),
        ] {
            match HotKey::from_str(combo) {
                Ok(key) => {
                    if self.manager.register(key).is_ok() {
                        self.map.insert(key.id(), action);
                    } else {
                        failed.push(action);
                    }
                }
                Err(_) => failed.push(action),
            }
        }
        failed
    }

    /// Draine les évènements en attente et renvoie les actions à exécuter.
    pub fn poll(&self) -> Vec<HotkeyAction> {
        let mut out = Vec::new();
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if ev.state == global_hotkey::HotKeyState::Pressed {
                if let Some(a) = self.map.get(&ev.id).copied() {
                    out.push(a);
                }
            }
        }
        out
    }
}
```
Note : vérifier dans la version résolue de global-hotkey : `register`, `unregister_all`, `HotKey::id()`, `GlobalHotKeyEvent { id, state }`, `HotKeyState::Pressed`, `GlobalHotKeyEvent::receiver()`/`set_event_handler`. Adapter `apply` pour réellement désenregistrer (probablement `self.manager.unregister_all(&keys)` ou recréer le manager).

- [x] **Step 2 : intégration dans `main.rs`**

Champs `App` :
```rust
    hotkeys: Option<hotkeys::HotkeyManager>,
    hotkey_conflicts: Vec<hotkeys::HotkeyAction>,
    hotkey_handler_set: bool,
```
Dans `App::new` :
```rust
        let mut hk = hotkeys::HotkeyManager::new();
        let mut hotkey_conflicts = Vec::new();
        if let Some(mgr) = hk.as_mut() {
            hotkey_conflicts = mgr.apply(&config.hotkeys);
        }
```
Initialiser `hotkeys: hk, hotkey_conflicts, hotkey_handler_set: false`.

Au début de `update` :
```rust
        if !self.hotkey_handler_set {
            let ctx2 = ctx.clone();
            global_hotkey::GlobalHotKeyEvent::set_event_handler(Some(move |_event| {
                ctx2.request_repaint();
            }));
            self.hotkey_handler_set = true;
        }
        if let Some(mgr) = self.hotkeys.as_ref() {
            for action in mgr.poll() {
                self.handle_hotkey(action);
            }
        }
```
Ajouter `handle_hotkey` :
```rust
    fn handle_hotkey(&mut self, action: hotkeys::HotkeyAction) {
        use hotkeys::HotkeyAction::*;
        match action {
            ReviewCurrent => {
                self.review = Some(ReviewKind::Current);
                ctx_show(/* voir Phase 3 pour show/focus */);
            }
            ReviewPrevious => self.review = Some(ReviewKind::Previous),
            Next => self.apply_next(),
            Pause => self.running = !self.running,
        }
    }
```
En Phase 2, pour la mise au premier plan, utiliser directement dans `update` (où `ctx` est dispo) `ctx.send_viewport_cmd(egui::ViewportCommand::Focus);` après le drainage si `self.review` vient d'être activé. Simplifier : stocker l'action et appliquer Focus dans `update`. (La gestion fine show/hide arrive en Phase 3.)

- [x] **Step 3 : barrière + commit**

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test && cargo build --release
git add src/hotkeys.rs src/main.rs
git commit -m "feat(hotkeys): raccourcis globaux + dispatch"
```

## Task 2.3 : UI de personnalisation des raccourcis

**Files:**
- Modify: `src/main.rs`

- [x] **Step 1 : état de capture**

Champs `App` :
```rust
    capturing: Option<hotkeys::HotkeyAction>,
    capture_mods: egui::Modifiers,
```
(Approche capture par cases de modificateurs + touche principale, robuste y compris pour la touche Windows que egui ne rapporte pas toujours.)

- [x] **Step 2 : section UI**

Ajouter une section repliable « Raccourcis » : pour chaque action, afficher la combinaison courante (depuis `self.config.hotkeys`), 4 cases à cocher `Ctrl / Alt / Maj / Win`, et un bouton « Définir la touche » qui passe en capture. En capture, lire `ctx.input(|i| i.events)` pour la première `egui::Event::Key { key, pressed: true, .. }`, convertir `key` en `Code` global-hotkey via une fonction `egui_key_to_code(key) -> Option<&str>` (table : `Key::A..Key::Z` -> `"KeyA".."KeyZ"`, `Key::Num0..9` -> `"Digit0".."Digit9"`, `Key::Space` -> `"Space"`, flèches, etc.), construire la chaîne `"<mods>+<Code>"` selon les cases, l'écrire dans `self.config.hotkeys`, sauvegarder, et appeler `self.reapply_hotkeys()`.
Bouton « Réinitialiser » : `self.config.hotkeys = Hotkeys::default(); save; reapply`.

```rust
    fn reapply_hotkeys(&mut self) {
        if let Some(mgr) = self.hotkeys.as_mut() {
            self.hotkey_conflicts = mgr.apply(&self.config.hotkeys);
        }
        let _ = self.config.save(&self.config_path);
    }
```
Afficher en rouge les actions présentes dans `self.hotkey_conflicts` avec le texte « déjà utilisé, choisis-en une autre ».

- [x] **Step 3 : test de la conversion de touche**

Rendre `egui_key_to_code` pure et testable :
```rust
#[cfg(test)]
mod hotkey_ui_tests {
    use super::egui_key_to_code;
    #[test]
    fn mappe_lettres_et_espace() {
        assert_eq!(egui_key_to_code(egui::Key::V), Some("KeyV"));
        assert_eq!(egui_key_to_code(egui::Key::Space), Some("Space"));
    }
}
```

- [x] **Step 4 : barrière + commit**

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test && cargo build --release
git add src/main.rs
git commit -m "feat(hotkeys): personnalisation UI + detection de conflit"
```

**Vérification manuelle Phase 2 :** tester chaque raccourci par défaut (fenêtre au premier plan ou non), changer un raccourci, tenter un combo déjà pris (ex. `Win+V` seul est pris par Windows) -> message de conflit.

---

# PHASE 3 — Tray + arrière-plan

But : icône zone de notification avec menu ; X et minimize -> masquer dans le tray ; quitter via le menu ; lancement masqué au démarrage (`--tray`).

> **STATUT : LIVRÉ (2026-06-21), barrière complète verte (24 tests).**
> Commits : `fda9c1c` (tray + arrière-plan + arg `--tray`, Tasks 3.1 et 3.2 fusionnées),
> `969f9a5` (docs, Task 3.3). Version résolue : `tray-icon 0.19.3` (muda 0.15.3).
>
> Déviations imposées par l'API réelle (vs code de référence du plan) :
> 1. `MenuEvent::set_event_handler` désactive `MenuEvent::receiver()` (mutuellement
>    exclusifs, doc muda). Même solution que les hotkeys : `Arc<SharedState>` rempli
>    par le handler (qui appelle `request_repaint()`) et drainé par `poll()`. Le
>    `poll()` du plan via `MenuEvent::receiver().try_recv()` est donc abandonné.
> 2. `MenuItem::id()` renvoie `&MenuId` et les items sont consommés par `append_items` :
>    on clone les 5 `MenuId` AVANT l'append, et `Tray` les stocke (au lieu des `MenuItem`).
> 3. Handlers tray installés dans le bloc `if !self.hotkey_handler_set` existant, via
>    `Tray::install_handler(ctx)` (parallèle à `HotkeyManager::install_handler`).

## Task 3.1 : dépendance + module `tray`

**Files:**
- Modify: `Cargo.toml`
- Create: `src/tray.rs`
- Modify: `src/main.rs` (`mod tray;`)

- [ ] **Step 1 : dépendance**

`Cargo.toml [dependencies]` : `tray-icon = "0.19"` (ajuster à la version résolue).

- [ ] **Step 2 : écrire `src/tray.rs`**

```rust
//! Icône de zone de notification et son menu. Event-driven : réveille l'UI.

use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Action issue du menu tray.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Next,
    Pause,
    ReviewCurrent,
    Show,
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    next: MenuItem,
    pause: MenuItem,
    review: MenuItem,
    show: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn new() -> Option<Self> {
        let menu = Menu::new();
        let next = MenuItem::new("Image suivante", true, None);
        let pause = MenuItem::new("Pause / Reprise", true, None);
        let review = MenuItem::new("Revoir en cours", true, None);
        let show = MenuItem::new("Afficher la fenêtre", true, None);
        let quit = MenuItem::new("Quitter", true, None);
        menu.append_items(&[&next, &pause, &review,
            &tray_icon::menu::PredefinedMenuItem::separator(), &show, &quit]).ok()?;
        let icon = make_icon();
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Wallpaper Rotator")
            .with_icon(icon)
            .build()
            .ok()?;
        Some(Self { _icon: tray, next, pause, review, show, quit })
    }

    /// Draine les évènements de menu et renvoie les actions.
    pub fn poll(&self) -> Vec<TrayAction> {
        let mut out = Vec::new();
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            let a = if ev.id == self.next.id() { Some(TrayAction::Next) }
                else if ev.id == self.pause.id() { Some(TrayAction::Pause) }
                else if ev.id == self.review.id() { Some(TrayAction::ReviewCurrent) }
                else if ev.id == self.show.id() { Some(TrayAction::Show) }
                else if ev.id == self.quit.id() { Some(TrayAction::Quit) }
                else { None };
            if let Some(a) = a { out.push(a); }
        }
        out
    }
}

/// Icône 32x32 générée en mémoire (aucun fichier asset).
fn make_icon() -> Icon {
    const N: u32 = 32;
    let mut rgba = vec![0u8; (N * N * 4) as usize];
    for px in rgba.chunks_exact_mut(4) {
        px[0] = 40; px[1] = 90; px[2] = 200; px[3] = 255; // bleu plein
    }
    Icon::from_rgba(rgba, N, N).expect("icone valide")
}
```
Note : vérifier l'API de la version résolue de tray-icon (`MenuItem::id()` renvoie `MenuId`, comparaison `ev.id == item.id()`, `MenuEvent::receiver()`, `Icon::from_rgba`). Adapter au réel.

- [ ] **Step 3 : réveil UI**

Dans `App::new` ou au premier `update`, installer les handlers :
```rust
        let ctx_m = ctx.clone();
        tray_icon::menu::MenuEvent::set_event_handler(Some(move |_| ctx_m.request_repaint()));
        let ctx_t = ctx.clone();
        tray_icon::TrayIconEvent::set_event_handler(Some(move |_| ctx_t.request_repaint()));
```
(au même endroit que le handler global-hotkey, gardé par `hotkey_handler_set`).

- [ ] **Step 4 : barrière + commit**

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test && cargo build --release
git add Cargo.toml src/tray.rs src/main.rs
git commit -m "feat(tray): icone zone de notification + menu"
```

## Task 3.2 : fenêtre arrière-plan + arg `--tray` + dispatch menu

**Files:**
- Modify: `src/main.rs`, `src/startup.rs`

- [ ] **Step 1 : arg et visibilité initiale**

Dans `main()` :
```rust
    let start_hidden = std::env::args().any(|a| a == "--tray");
```
Dans `NativeOptions.viewport`, ajouter `.with_visible(!start_hidden)`.

- [ ] **Step 2 : créer le tray dans l'App**

Champ `App` : `tray: Option<tray::Tray>, quitting: bool`. Init `tray: tray::Tray::new(), quitting: false`.

- [ ] **Step 3 : drainage + fermeture vers le tray**

Dans `update`, après le drainage hotkeys :
```rust
        if let Some(tray) = self.tray.as_ref() {
            for action in tray.poll() {
                match action {
                    tray::TrayAction::Next => self.apply_next(),
                    tray::TrayAction::Pause => self.running = !self.running,
                    tray::TrayAction::ReviewCurrent => {
                        self.review = Some(ReviewKind::Current);
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                    tray::TrayAction::Show => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                    tray::TrayAction::Quit => {
                        self.quitting = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        }

        // Fermeture (X) / minimize -> masquer dans le tray (sauf si on quitte).
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
```
Vérifier les noms exacts dans egui 0.29 : `ViewportInfo::close_requested()`, `minimized`, `ViewportCommand::{CancelClose, Visible, Focus, Close}`.

- [ ] **Step 4 : démarrage masqué écrit `--tray`**

Dans `src/startup.rs`, `set_enabled`, remplacer la construction de la commande :
```rust
        let command = format!("\"{}\" --tray", exe.display());
```

- [ ] **Step 5 : barrière + commit**

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test && cargo build --release
git add src/main.rs src/startup.rs
git commit -m "feat(tray): fermeture/minimize vers le tray, arg --tray, dispatch menu"
```

## Task 3.3 : documentation

**Files:**
- Modify: `README.md`, `CHANGELOG.md`

- [ ] **Step 1 : README**

Ajouter : section « Revue et nettoyage » (Ouvrir/Bannir/Corbeille par écran, remplacement auto), « Raccourcis » (défauts + personnalisation + conflit), « Arrière-plan et tray » (X/minimize -> tray, menu, Quitter, `--tray` au démarrage). Compléter la checklist de test manuel avec les points de la spec.

- [ ] **Step 2 : CHANGELOG**

Sous `## [Non publié]`, section `### Ajouté` : revue par écran, bannissement, suppression Corbeille, raccourcis globaux personnalisables, icône tray + arrière-plan.

- [ ] **Step 3 : commit**

```
git add README.md CHANGELOG.md
git commit -m "docs: revue, raccourcis, tray"
```

**Vérification manuelle Phase 3 :** X et minimize -> l'app reste active dans le tray (rotation continue) ; menu tray Suivant/Pause/Revoir/Afficher/Quitter ; lancement au démarrage -> démarre masqué.

---

## Self-review (couverture spec)

- Revue par écran (courant/précédent, Ouvrir/Bannir/Corbeille) : Task 1.5. OK
- Bannissement persistant + migration : Task 1.1, 1.5. OK
- Corbeille réversible : Task 1.3, 1.5. OK
- Remplacement auto par écran : Task 1.5 (`replace_on_screen`). OK
- Résolution par écran affichée : Task 1.4 + 1.5. OK
- Raccourcis globaux + dispatch : Task 2.1, 2.2. OK
- Personnalisation UI + conflit : Task 2.3. OK
- Réveil fenêtre masquée : Task 2.2 (handler), 3.1 (tray handler). OK
- Tray + menu + réveil : Task 3.1. OK
- X/minimize -> tray, Quitter, `--tray` : Task 3.2. OK
- Démarrage masqué : Task 3.2 step 4. OK
- Contrainte « pas d'image en RAM » : aucune décodage introduit (chemins seulement, visionneuse externe). OK
- Tests : `Playlist::remove` (1.2), migration config (1.1, 2.1), parsing hotkeys (2.1), conversion touche (2.3), Corbeille contrôlée (1.3). OK

Zones exploratoires signalées (vérification de signatures obligatoire) : API global-hotkey 0.6, tray-icon 0.19, commandes viewport egui 0.29, `SHFILEOPSTRUCTW`. Aucune n'est un placeholder : code complet fourni, à ajuster à la version résolue.
```
