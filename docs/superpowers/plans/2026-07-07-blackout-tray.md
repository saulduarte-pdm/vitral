# Blackout Tray Item Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ajouter un item "Ecran noir / Quitter" dans le menu tray qui applique un fond noir sur tous les ecrans puis quitte l'application.

**Architecture:** Ajout d'un variant `Blackout` dans `TrayAction`, d'un item menu dans `tray.rs`, et d'un handler dans `main.rs` qui appelle `wallpaper::show_solid_black` avant de quitter. La fonction `show_solid_black` existe deja dans `wallpaper.rs`.

**Tech Stack:** Rust, tray-icon 0.19, windows-rs 0.58, IDesktopWallpaper COM

---

### Task 1: Ajouter `TrayAction::Blackout` et l'item menu dans `tray.rs`

**Files:**
- Modify: `src/tray.rs`

- [ ] **Step 1: Ajouter le variant dans l'enum `TrayAction`**

Dans `src/tray.rs`, l'enum `TrayAction` (lignes 22-30) devient :

```rust
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    StartStop,
    Next,
    Pause,
    ReviewCurrent,
    Blackout,
    Show,
    Quit,
}
```

- [ ] **Step 2: Ajouter le champ `blackout_id` dans la struct `Tray`**

La struct `Tray` (lignes 47-57) devient :

```rust
pub struct Tray {
    _icon: TrayIcon,
    startstop_id: MenuId,
    next_id: MenuId,
    pause_id: MenuId,
    review_id: MenuId,
    blackout_id: MenuId,
    show_id: MenuId,
    quit_id: MenuId,
    shared: Arc<SharedState>,
}
```

- [ ] **Step 3: Creer l'item menu et l'ajouter dans `Tray::new()`**

Dans `Tray::new()`, apres la creation de `review` (ligne 66) et avant `show`, ajouter :

```rust
let blackout = MenuItem::new("Ecran noir / Quitter", true, None);
```

Copier l'id :
```rust
let blackout_id = blackout.id().clone();
```

Modifier `menu.append_items` pour inserer l'item entre `review` et le separateur :

```rust
menu.append_items(&[
    &startstop,
    &next,
    &pause,
    &review,
    &blackout,
    &PredefinedMenuItem::separator(),
    &show,
    &quit,
])
.ok()?;
```

Mettre a jour la construction de `Self` pour inclure `blackout_id` :

```rust
Some(Self {
    _icon: tray,
    startstop_id,
    next_id,
    pause_id,
    review_id,
    blackout_id,
    show_id,
    quit_id,
    shared: Arc::new(SharedState {
        inner: Mutex::new(Inner {
            pending: Vec::new(),
            wake: false,
        }),
        cv: Condvar::new(),
    }),
})
```

- [ ] **Step 4: Cloner `blackout_id` dans `install_handler` et l'ajouter au dispatch**

Dans `install_handler`, apres `let quit_id = self.quit_id.clone();` ajouter :

```rust
let blackout_id = self.blackout_id.clone();
```

Dans le closure `MenuEvent::set_event_handler`, ajouter le cas `blackout_id` dans la chaine if/else, entre `review_id` et `show_id` :

```rust
} else if ev.id == review_id {
    Some(TrayAction::ReviewCurrent)
} else if ev.id == blackout_id {
    Some(TrayAction::Blackout)
} else if ev.id == show_id {
```

- [ ] **Step 5: Verifier que ca compile**

```bash
cargo check
```

Expected: 0 errors. Warning possible sur `TrayAction::Blackout` non encore gere dans `main.rs` (match non exhaustif) — c'est normal, sera corrige dans la tache suivante.

---

### Task 2: Handler `TrayAction::Blackout` dans `main.rs`

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Ajouter le cas dans le match des actions tray**

Dans `src/main.rs`, le match sur `TrayAction` (autour de la ligne 588) contient deja `TrayAction::Quit`. Ajouter le cas `Blackout` juste avant `Quit` :

```rust
tray::TrayAction::Blackout => {
    let _ = wallpaper::show_solid_black(&self.dw);
    self.quitting = true;
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}
tray::TrayAction::Quit => {
    self.quitting = true;
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}
```

- [ ] **Step 2: Compiler en release et verifier**

```bash
cargo build --release 2>&1 | tail -5
```

Expected: `Finished release [optimized] target(s) in ...` sans erreur.

- [ ] **Step 3: Test manuel**

Lancer l'exe release, faire un clic droit sur l'icone tray, verifier :
- L'item "Ecran noir / Quitter" apparait entre "Revoir en cours" et le separateur.
- Cliquer dessus : les ecrans passent en noir uni, l'app quitte.
- Verifier que les autres items du menu fonctionnent toujours normalement.

- [ ] **Step 4: Commit**

```bash
git add src/tray.rs src/main.rs
git commit -m "feat: ajouter item Ecran noir / Quitter dans le menu tray"
```
