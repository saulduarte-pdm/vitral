# Durcissement v0.1.1 — Plan d'implementation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Durcir l'application publiee : garde mono-instance avec reveil de la fenetre existante, integration continue (qualite + audit deps), et remontee des erreurs de sauvegarde.

**Architecture:** Trois chantiers independants en trois phases. A1 ajoute un module `instance` (mutex + event nommes Win32, thread waker cross-thread calque sur `tray.rs`). A2 ajoute un workflow GitHub Actions. A3 centralise la sauvegarde de config dans une methode qui surface les erreurs.

**Tech Stack:** Rust, eframe/egui 0.29, windows 0.58 (Win32 Threading/Foundation), GitHub Actions, cargo-audit.

**Spec de reference:** `docs/archive/superpowers/specs/2026-06-22-durcissement-v0.1.1-design.md`

**Convention projet:** code en anglais, commentaires/docstrings en francais, pas d'emoji (code et doc). Barriere de fin de phase (PowerShell, `$env:Path` doit inclure `~/.cargo/bin`) :
```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

**Verification Win32 (deja faite, signatures resolues windows 0.58) :**
- `CreateMutexW(None, false, name) -> Result<HANDLE>` (Win32_System_Threading)
- `CreateEventW(None, false, false, name) -> Result<HANDLE>` (auto-reset, non signale)
- `OpenEventW(EVENT_MODIFY_STATE, false, name) -> Result<HANDLE>`
- `SetEvent(HANDLE) -> Result<()>`, `CloseHandle(HANDLE) -> Result<()>`
- `WaitForSingleObject(HANDLE, u32) -> WAIT_EVENT`
- `GetLastError() -> WIN32_ERROR` (unsafe), `ERROR_ALREADY_EXISTS`, `WAIT_OBJECT_0`, `INFINITE: u32` (4294967295), `EVENT_MODIFY_STATE`
- **`HANDLE` n'implemente PAS `Send`** : pour le passer au thread waker, transporter `handle.0 as isize` et reconstruire `HANDLE(raw as *mut c_void)` dans le thread.

---

## Fichiers touches

- `src/instance.rs` — creer : garde mono-instance + reveil (module isole).
- `src/main.rs` — modifier : `mod instance;`, sortie anticipee dans `main()`, champ `App::instance`, install waker, drainage du flag, methode `persist`, remplacement des `let _ = save`.
- `src/config.rs` — modifier (tests) : test d'echec de `save` sur chemin invalide.
- `Cargo.toml` — modifier : feature `Win32_System_Threading` (+ `Win32_Security` si requis).
- `.github/workflows/ci.yml` — creer : CI (check + audit).

---

# PHASE A1 — Garde mono-instance + reveil

But : empecher deux instances ; au second lancement, reveiller la fenetre de la premiere et sortir.

## Task A1.1 : feature windows + module `instance` (compile a vide)

**Files:**
- Modify: `Cargo.toml`
- Create: `src/instance.rs`
- Modify: `src/main.rs` (declarer `mod instance;`)

- [ ] **Step 1 : ajouter la feature windows**

Dans `Cargo.toml`, section `[dependencies.windows] features = [ ... ]`, ajouter la ligne (apres `"Win32_UI_WindowsAndMessaging",`) :
```toml
    "Win32_System_Threading",
```

- [ ] **Step 2 : creer `src/instance.rs`**

```rust
//! Garde mono-instance et reveil de l'instance existante.
//!
//! Empeche deux instances simultanees, qui dupliqueraient l'icone tray et
//! entreraient en conflit sur les raccourcis globaux. Au second lancement, on
//! signale a la premiere instance d'afficher sa fenetre, puis on sort.
//!
//! Mecanique : un mutex nomme detecte la coexistence ; un event nomme auto-reset
//! sert de signal. Comme pour le menu tray, le reveil de la boucle eframe passe
//! par un thread tiers qui appelle `ctx.request_repaint()` (un appel depuis le
//! fil principal en attente ne reveillerait pas winit).

use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
    INFINITE,
};

/// Mutex nomme : portee `Local\` = session/utilisateur (app HKCU, sans privilege).
const MUTEX_NAME: PCWSTR = w!("Local\\WallpaperRotator_SingleInstance");
/// Event nomme de reveil (auto-reset).
const EVENT_NAME: PCWSTR = w!("Local\\WallpaperRotator_Show");

/// Resultat de la tentative d'acquisition de l'unicite.
pub enum InstanceState {
    /// Premiere instance : detient le mutex (et l'event si disponible).
    Primary(Primary),
    /// Une instance tourne deja (signalee) : l'appelant doit sortir.
    AlreadyRunning,
}

/// Drapeau partage entre le thread waker et le fil egui.
struct Shared {
    show_requested: Mutex<bool>,
}

/// Premiere instance : conserve les handles vivants tout le process et expose le
/// reveil de la fenetre.
pub struct Primary {
    mutex: HANDLE,
    /// `None` si la creation de l'event a echoue (reveil indisponible, mais
    /// l'unicite reste assuree).
    event: Option<HANDLE>,
    shared: Arc<Shared>,
}

impl Primary {
    /// Lance le thread waker : dort sur l'event, reveille la boucle eframe en
    /// cross-thread quand une seconde instance le signale. Sans effet si l'event
    /// n'a pas pu etre cree.
    pub fn install_waker(&self, ctx: egui::Context) {
        // HANDLE n'est pas Send : on transporte la valeur brute (isize) et on
        // reconstruit le handle dans le thread. Il reste valide tout le process.
        let Some(event) = self.event else {
            return;
        };
        let event_raw = event.0 as isize;
        let shared = Arc::clone(&self.shared);
        std::thread::spawn(move || {
            let event = HANDLE(event_raw as *mut c_void);
            loop {
                // SAFETY: `event` reste valide tant que la Primary vit.
                let r = unsafe { WaitForSingleObject(event, INFINITE) };
                if r != WAIT_OBJECT_0 {
                    break; // event ferme (arret du process) ou erreur.
                }
                if let Ok(mut g) = shared.show_requested.lock() {
                    *g = true;
                }
                ctx.request_repaint();
            }
        });
    }

    /// Renvoie true si un affichage a ete demande depuis le dernier appel, et
    /// remet le drapeau a zero.
    pub fn take_show_request(&self) -> bool {
        match self.shared.show_requested.lock() {
            Ok(mut g) => std::mem::replace(&mut *g, false),
            Err(_) => false,
        }
    }
}

impl Drop for Primary {
    fn drop(&mut self) {
        // SAFETY: handles crees par Create*W, fermes une seule fois ici.
        unsafe {
            if let Some(ev) = self.event {
                let _ = CloseHandle(ev);
            }
            let _ = CloseHandle(self.mutex);
        }
    }
}

/// Tente d'etre l'instance unique. Si une instance tourne deja, la signale
/// (affichage de sa fenetre) et renvoie `AlreadyRunning` ; l'appelant doit alors
/// sortir sans rien initialiser d'autre.
pub fn acquire() -> InstanceState {
    // SAFETY: appels Win32 sur des noms valides ; handles geres par Primary/Drop.
    unsafe {
        // CreateMutexW renvoie un handle meme si le mutex existe deja ; c'est
        // GetLastError qui distingue le cas "deja cree".
        let mutex = match CreateMutexW(None, false, MUTEX_NAME) {
            Ok(h) => h,
            // Par prudence, un echec de creation est traite comme "deja la" :
            // on n'ouvre pas une seconde interface.
            Err(_) => return InstanceState::AlreadyRunning,
        };

        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Une instance tourne deja : la reveiller puis sortir.
            if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, EVENT_NAME) {
                let _ = SetEvent(ev);
                let _ = CloseHandle(ev);
            }
            let _ = CloseHandle(mutex);
            return InstanceState::AlreadyRunning;
        }

        // Premiere instance : creer l'event auto-reset (manual_reset=false,
        // initial_state=false). En cas d'echec, on reste l'instance unique mais
        // sans reveil (event = None).
        let event = CreateEventW(None, false, false, EVENT_NAME).ok();

        InstanceState::Primary(Primary {
            mutex,
            event,
            shared: Arc::new(Shared {
                show_requested: Mutex::new(false),
            }),
        })
    }
}
```

- [ ] **Step 3 : declarer le module**

Dans `src/main.rs`, dans le bloc des `mod`, ajouter (ordre alphabetique, apre `mod hotkeys;`) :
```rust
mod instance;
```

- [ ] **Step 4 : compiler**

Run: `cargo build`
Expected: succes. Warnings d'inutilisation (`acquire`, `Primary`, etc.) acceptables a ce stade.
Si erreur de type `SECURITY_ATTRIBUTES` introuvable : ajouter `"Win32_Security",` aux features windows de `Cargo.toml` et recompiler.

- [ ] **Step 5 : commit**

```
git add Cargo.toml src/instance.rs src/main.rs
git commit -m "feat(instance): module garde mono-instance + reveil (non cable)"
```

## Task A1.2 : cabler dans `main()` et `App`

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1 : champ `instance` dans `App`**

Dans `struct App { ... }`, ajouter en fin de struct (apres `shown_pos`) :
```rust
    /// Garde mono-instance : conserve les handles vivants et reveille la fenetre
    /// quand une seconde instance est lancee.
    instance: instance::Primary,
```

- [ ] **Step 2 : parametre de `App::new`**

Changer la signature :
```rust
    fn new(start_hidden: bool, instance: instance::Primary) -> Self {
```
et, dans le `Self { ... }` final, ajouter le champ (apres `shown_pos: None,`) :
```rust
            instance,
```

- [ ] **Step 3 : sortie anticipee dans `main()`**

Au TOUT DEBUT de `fn main()`, AVANT le bloc `unsafe { CoInitializeEx ... }`, inserer :
```rust
    // Unicite : si une instance tourne deja, on la reveille et on sort sans rien
    // initialiser (ni COM, ni fenetre, ni tray).
    let primary = match instance::acquire() {
        instance::InstanceState::AlreadyRunning => return Ok(()),
        instance::InstanceState::Primary(p) => p,
    };
```

- [ ] **Step 4 : passer `primary` a l'App**

Dans `main()`, le creator devient :
```rust
    let result = eframe::run_native(
        "Wallpaper Rotator",
        options,
        Box::new(move |_cc| Ok(Box::new(App::new(start_hidden, primary)))),
    );
```

- [ ] **Step 5 : installer le waker (handlers one-shot)**

Dans `update()`, dans le bloc `if !self.hotkey_handler_set { ... }`, apres l'installation du handler tray, ajouter :
```rust
            self.instance.install_waker(ctx.clone());
```

- [ ] **Step 6 : drainer la demande d'affichage**

Dans `update()`, juste apres la boucle qui traite `tray_actions` (avant le bloc « Memorise la position courante »), ajouter :
```rust
        // Reveil demande par une seconde instance : ramener la fenetre.
        if self.instance.take_show_request() {
            self.show_from_tray(ctx);
        }
```

- [ ] **Step 7 : barriere de phase**

Run (chaque commande, attendre le succes) :
```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```
Expected: tout au vert.

- [ ] **Step 8 : commit**

```
git add src/main.rs
git commit -m "feat(instance): cablage mono-instance dans main et App"
```

**Verification manuelle A1 (Opus / utilisateur) :** lancer l'exe release, puis le relancer (double-clic) -> la fenetre de la premiere instance revient au premier plan, une SEULE icone tray, AUCUN conflit de raccourcis affiche. Masquer (X), relancer -> la fenetre reapparait. Quitter via le tray, relancer -> repart proprement en premiere instance.

---

# PHASE A2 — Integration continue

But : verifier qualite et audit des dependances a chaque push/PR, sans publication de binaire.

## Task A2.1 : workflow CI

**Files:**
- Create: `.github/workflows/ci.yml`

- [ ] **Step 1 : ecrire le workflow**

Creer `.github/workflows/ci.yml` :
```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:

jobs:
  check:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - name: Format
        run: cargo fmt --all --check
      - name: Clippy
        run: cargo clippy --all-targets -- -D warnings
      - name: Test
        run: cargo test
      - name: Build release
        run: cargo build --release

  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: rustsec/audit-check@v2
        with:
          token: ${{ secrets.GITHUB_TOKEN }}
```

- [ ] **Step 2 : validation locale de la syntaxe**

Run: `cargo fmt --all --check`
Expected: PASS (rien a reformater) — confirme que la commande du job `check` passera.
Note : le workflow lui-meme ne se teste qu'apres push sur GitHub (les deux jobs doivent virer au vert).

- [ ] **Step 3 : commit**

```
git add .github/workflows/ci.yml
git commit -m "ci: build, clippy, test (windows) + cargo audit"
```

---

# PHASE A3 — Remontee des erreurs de persistance

But : ne plus avaler silencieusement un echec de sauvegarde de config ; l'afficher dans la barre de statut.

## Task A3.1 : test d'echec de `Config::save`

**Files:**
- Modify: `src/config.rs` (module `tests`)

- [ ] **Step 1 : ecrire le test d'echec**

Dans `src/config.rs`, dans `mod tests`, ajouter :
```rust
    #[test]
    fn save_echoue_sur_chemin_invalide() {
        // Parent inexistant -> l'ecriture doit echouer (Err remontable a l'UI).
        let bad = std::env::temp_dir()
            .join("wr_dossier_inexistant_xyz")
            .join("sub")
            .join("config.json");
        let _ = std::fs::remove_dir_all(bad.parent().unwrap().parent().unwrap());
        let cfg = Config::default();
        assert!(cfg.save(&bad).is_err());
    }
```

- [ ] **Step 2 : verifier que le test passe**

Run: `cargo test config::tests::save_echoue_sur_chemin_invalide`
Expected: PASS (`Config::save` renvoie deja `io::Result` ; le test verifie le contrat sur lequel s'appuie `persist`).

- [ ] **Step 3 : commit**

```
git add src/config.rs
git commit -m "test(config): save renvoie Err sur chemin invalide"
```

## Task A3.2 : methode `persist` et remplacement des sauvegardes muettes

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1 : ajouter `persist` a `impl App`**

Dans `impl App`, ajouter (par exemple juste apres `fn refresh`) :
```rust
    /// Sauvegarde la config et signale tout echec dans la barre de statut.
    fn persist(&mut self) {
        if let Err(e) = self.config.save(&self.config_path) {
            self.status = format!("Erreur sauvegarde config: {e}");
        }
    }
```

- [ ] **Step 2 : remplacer dans `pick_folder`**

Remplacer :
```rust
                self.config.folders.push(folder);
                let _ = self.config.save(&self.config_path);
```
par :
```rust
                self.config.folders.push(folder);
                self.persist();
```

- [ ] **Step 3 : remplacer dans `ban`**

Remplacer :
```rust
            self.config.banned.push(path.clone());
            let _ = self.config.save(&self.config_path);
```
par :
```rust
            self.config.banned.push(path.clone());
            self.persist();
```

- [ ] **Step 4 : remplacer dans `reapply_hotkeys`**

Remplacer la derniere ligne de `reapply_hotkeys` :
```rust
        let _ = self.config.save(&self.config_path);
```
par :
```rust
        self.persist();
```

- [ ] **Step 5 : remplacer dans la suppression de dossier (UI)**

Dans le `CentralPanel`, remplacer :
```rust
                self.config.folders.remove(i);
                let _ = self.config.save(&self.config_path);
```
par :
```rust
                self.config.folders.remove(i);
                self.persist();
```

- [ ] **Step 6 : remplacer dans la validation d'intervalle (UI)**

Dans le bloc `if resp.lost_focus() { ... }`, remplacer :
```rust
                    self.interval_input = self.config.interval_secs.to_string();
                    let _ = self.config.save(&self.config_path);
```
par :
```rust
                    self.interval_input = self.config.interval_secs.to_string();
                    self.persist();
```

- [ ] **Step 7 : verifier qu'il ne reste aucune sauvegarde muette**

Run: `git grep -n "let _ = self.config.save" src/`
Expected: aucune occurrence.

- [ ] **Step 8 : barriere de phase**

Run (chaque commande, attendre le succes) :
```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```
Expected: tout au vert.

- [ ] **Step 9 : commit**

```
git add src/main.rs
git commit -m "feat(ui): remonte les erreurs de sauvegarde config dans le statut"
```

---

## Self-review (couverture spec)

- A1 mono-instance + reveil : Task A1.1 (module), A1.2 (cablage). Verif manuelle (double lancement). OK
- A1 contrainte `HANDLE` non Send : transport `isize` dans `install_waker`. OK
- A1 event auto-reset (pas de reveil perdu) : `CreateEventW(None, false, false, ...)`. OK
- A2 CI check (windows) + audit : Task A2.1. OK
- A3 `persist` + remplacement des `let _ = save` : Task A3.2 (6 points : pick_folder, ban, reapply_hotkeys, suppression dossier, intervalle ; grep de controle). OK
- A3 test du contrat `save` -> Err : Task A3.1. OK
- Aucune nouvelle dependance runtime ; API COM/scanner inchangees. OK

Zone confirmee a la compilation : feature `Win32_Security` a ajouter seulement si `SECURITY_ATTRIBUTES` est requis (Task A1.1 step 4).
