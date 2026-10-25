# Window auto-size + ancrage tray Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** La fenetre s'adapte a la hauteur de son contenu et s'ancre au-dessus de l'icone tray quand elle revient du bac systeme.

**Architecture:** Trois changements dans `src/main.rs` : (1) ScrollArea cappee pour ne pas gaspiller d'espace vertical, (2) auto-sizing de la fenetre base sur `ctx.used_size()` envoye uniquement sur changement, (3) `show_from_tray` calcule la position depuis `SPI_GETWORKAREA` au lieu de restaurer `shown_pos`.

**Tech Stack:** Rust, egui 0.29, eframe 0.29, crate `windows` 0.58 (`Win32_UI_WindowsAndMessaging` deja active dans Cargo.toml).

---

## Fichiers touches

- Modifier : `src/main.rs` (seul fichier, toutes les modifications)

---

## Task 1 : Constantes + fonction pure testable `tray_anchor_pos_from_rect`

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1 : Ecrire le test qui echoue**

Dans le module de tests en bas de `src/main.rs`, ajouter un nouveau module `tray_tests` apres le module `hotkey_ui_tests` existant :

```rust
#[cfg(test)]
mod tray_tests {
    use super::{tray_anchor_pos_from_rect, TRAY_MARGIN};

    #[test]
    fn tray_anchor_pos_coin_bas_droit() {
        // Zone de travail 1920 x 1040 (barre des taches 40px en bas)
        // Fenetre 520 x 300
        // x attendu = 1920 - 520 - 8 = 1392
        // y attendu = 1040 - 300 - 8 = 732
        let pos = tray_anchor_pos_from_rect(1920, 1040, egui::vec2(520.0, 300.0));
        assert_eq!(pos, egui::pos2(1392.0, 732.0));
    }

    #[test]
    fn tray_anchor_pos_barre_gauche() {
        // Barre a gauche : zone de travail commence a x=60, finit a x=1920
        // right = 1920, bottom = 1080
        // Fenetre 520 x 300
        // x = 1920 - 520 - 8 = 1392
        // y = 1080 - 300 - 8 = 772
        let pos = tray_anchor_pos_from_rect(1920, 1080, egui::vec2(520.0, 300.0));
        assert_eq!(pos, egui::pos2(1392.0, 772.0));
    }
}
```

- [ ] **Step 2 : Verifier que le test echoue**

```
cargo test tray_tests
```

Resultat attendu : erreur de compilation `tray_anchor_pos_from_rect` not found et `TRAY_MARGIN` not found.

- [ ] **Step 3 : Ajouter les constantes et la fonction pure**

Juste apres la constante `OFFSCREEN_POS` (ligne 120 de `src/main.rs`) inserer :

```rust
const MAX_FOLDER_LIST_PX: f32 = 220.0;
const MIN_WIDTH: f32 = 520.0;
const MIN_HEIGHT: f32 = 260.0;
const TRAY_MARGIN: f32 = 8.0;

/// Calcule la position d'ancrage tray (coin bas-droit de la zone de travail)
/// a partir des coordonnees de droite et du bas de la zone de travail Windows
/// et de la taille courante de la fenetre. Fonction pure, testable sans appel systeme.
fn tray_anchor_pos_from_rect(work_right: i32, work_bottom: i32, win_size: egui::Vec2) -> egui::Pos2 {
    egui::pos2(
        work_right as f32 - win_size.x - TRAY_MARGIN,
        work_bottom as f32 - win_size.y - TRAY_MARGIN,
    )
}
```

- [ ] **Step 4 : Verifier que le test passe**

```
cargo test tray_tests
```

Resultat attendu : `2 passed`.

- [ ] **Step 5 : Verifier que la suite complete est verte**

```
cargo test
```

Resultat attendu : tous les tests passent, 0 failed.

- [ ] **Step 6 : Commit**

```
git add src/main.rs
git commit -m "feat(ui): constantes layout + tray_anchor_pos_from_rect (pur, teste)"
```

---

## Task 2 : `work_area_rect` + `tray_anchor_pos` + refactor `show_from_tray`

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1 : Ajouter `work_area_rect` et `tray_anchor_pos`**

Juste apres la fonction `tray_anchor_pos_from_rect` ajoutee en Task 1, inserer :

```rust
/// Renvoie le rectangle de la zone de travail Windows (excluant la barre des
/// taches, quelle que soit sa position). Retourne RECT::default() en cas d'echec.
fn work_area_rect() -> windows::Win32::Foundation::RECT {
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut rect = windows::Win32::Foundation::RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    rect
}

/// Position d'ancrage tray calculee en direct depuis la zone de travail
/// et la taille courante de la fenetre.
fn tray_anchor_pos(ctx: &egui::Context) -> egui::Pos2 {
    let work = work_area_rect();
    let win_size = ctx
        .input(|i| i.viewport().inner_size)
        .unwrap_or(egui::vec2(MIN_WIDTH, MIN_HEIGHT));
    tray_anchor_pos_from_rect(work.right, work.bottom, win_size)
}
```

- [ ] **Step 2 : Supprimer `shown_pos` du struct `App` et de `App::new`**

Dans la declaration de `struct App`, supprimer la ligne :

```rust
    /// Derniere position a l'ecran, restauree a l'affichage depuis le tray.
    shown_pos: Option<egui::Pos2>,
```

Dans `App::new` (le bloc `Self { ... }`), supprimer la ligne :

```rust
            shown_pos: None,
```

- [ ] **Step 3 : Supprimer la memorisation de position dans `update()`**

Dans `update()`, supprimer le bloc suivant (environ lignes 511-515) :

```rust
        // Memorise la position courante tant que la fenetre est a l'ecran.
        if !self.hidden {
            if let Some(rect) = ctx.input(|i| i.viewport().outer_rect) {
                self.shown_pos = Some(rect.min);
            }
        }
```

- [ ] **Step 4 : Simplifier `hide_to_tray`**

Remplacer la methode `hide_to_tray` :

```rust
    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        if let Some(rect) = ctx.input(|i| i.viewport().outer_rect) {
            self.shown_pos = Some(rect.min);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(OFFSCREEN_POS));
        self.hidden = true;
    }
```

par :

```rust
    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(OFFSCREEN_POS));
        self.hidden = true;
    }
```

- [ ] **Step 5 : Modifier `show_from_tray` pour ancrer au-dessus du tray**

Remplacer la methode `show_from_tray` :

```rust
    fn show_from_tray(&mut self, ctx: &egui::Context) {
        let pos = self.shown_pos.unwrap_or(egui::pos2(300.0, 200.0));
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.hidden = false;
    }
```

par :

```rust
    fn show_from_tray(&mut self, ctx: &egui::Context) {
        let pos = tray_anchor_pos(ctx);
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.hidden = false;
    }
```

- [ ] **Step 6 : Verifier la compilation et les tests**

```
cargo test
```

Resultat attendu : compilation OK, tous les tests passent.

- [ ] **Step 7 : Commit**

```
git add src/main.rs
git commit -m "feat(ui): ancrage tray au-dessus de l'icone bac systeme (SPI_GETWORKAREA)"
```

---

## Task 3 : ScrollArea cappee + champ `last_auto_size` + auto-sizing de la fenetre

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1 : Ajouter `last_auto_size` au struct `App`**

Dans la declaration de `struct App`, apres le champ `hidden: bool`, ajouter :

```rust
    /// Derniere taille envoyee via InnerSize ; evite d'envoyer la commande
    /// a chaque frame quand le contenu est stable (ce qui empeche le resize manuel).
    last_auto_size: Option<egui::Vec2>,
```

Dans `App::new` (bloc `Self { ... }`), apres `hidden: start_hidden,`, ajouter :

```rust
            last_auto_size: None,
```

- [ ] **Step 2 : Modifier la ScrollArea pour limiter sa hauteur**

Dans `update()`, dans le `CentralPanel`, trouver :

```rust
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
```

Remplacer par :

```rust
            egui::ScrollArea::vertical()
                .auto_shrink([false, true])
                .max_height(MAX_FOLDER_LIST_PX)
                .show(ui, |ui| {
```

- [ ] **Step 3 : Ajouter la logique d'auto-sizing a la fin d'`update()`**

A la fin de la methode `update()`, apres la fermeture du `CentralPanel` (`});`) et avant la fermeture de `update` (`}`), ajouter :

```rust
        // Auto-sizing : adapte la hauteur de la fenetre au contenu. InnerSize
        // n'est envoye que lorsque la taille voulue change, pour ne pas bloquer
        // le redimensionnement manuel de l'utilisateur.
        if !self.hidden {
            let work = work_area_rect();
            let max_h = (work.bottom - work.top) as f32;
            let used = ctx.used_size();
            let desired = egui::vec2(
                used.x.max(MIN_WIDTH),
                used.y.clamp(MIN_HEIGHT, max_h),
            );
            if Some(desired) != self.last_auto_size {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(desired));
                self.last_auto_size = Some(desired);
            }
        }
```

- [ ] **Step 4 : Reduire la taille initiale dans `main`**

Dans la fonction `main()`, trouver :

```rust
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([520.0, 640.0])
```

Remplacer par :

```rust
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([520.0, 260.0])
```

- [ ] **Step 5 : Verifier la compilation et les tests**

```
cargo test
```

Resultat attendu : compilation OK, tous les tests passent (y compris `tray_tests`).

- [ ] **Step 6 : Compiler en release et lancer manuellement**

```
cargo build --release
```

Verifications manuelles apres lancement de `target\release\wallpaper-rotator.exe` :

- Fenetre s'ouvre compacte (pas de grande zone vide en bas).
- Avec peu de dossiers : fenetre courte, pas d'espace vide.
- Avec de nombreux dossiers : liste scrolle, fenetre ne depasse pas l'ecran.
- Clic sur l'icone tray : fenetre apparait au-dessus de l'icone, coin bas-droit.
- La fenetre reste redimensionnable manuellement.

- [ ] **Step 7 : Commit**

```
git add src/main.rs
git commit -m "feat(ui): auto-sizing fenetre + ScrollArea cappee (plus d'espace vide en bas)"
```
