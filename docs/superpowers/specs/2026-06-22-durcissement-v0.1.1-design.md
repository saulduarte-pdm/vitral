# Durcissement v0.1.1 — Design

> Spec de durcissement post-publication : robustesse (mono-instance), qualite
> continue (CI + audit deps), remontee d'erreurs. Trois chantiers independants
> reunis en une release de maintenance, implementes en trois phases.

**Convention projet** : code en anglais, commentaires/docstrings en francais, pas
d'emoji (code et doc). API publique des modules existants preservee sauf mention.
Barriere de fin de phase (PowerShell, `$env:Path` doit inclure `~/.cargo/bin`) :

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

**Methode de verification Win32** : avant d'utiliser une fonction/constante du crate
`windows`, confirmer sa signature reelle par un grep dans
`~/.cargo/registry/src/index.crates.io-*/windows-0.58.0/src/Windows/Win32/...`.
Adapter le code au resolu, jamais l'inverse.

---

## Contexte

Le projet (wallpaper-rotator, eframe/egui 0.29 + COM Win32) est publie en prive sur
`github.com/Sauldu/iwallpaper`. Le coeur fonctionnel (rotation multiecran, revue,
raccourcis globaux, tray/arriere-plan) est livre et la perf est saine (idle 0 % CPU
apres suppression d'un repaint storm). Cette spec ajoute trois durcissements
identifies par audit, sans nouvelle fonctionnalite utilisateur majeure.

---

## Phase A1 — Garde mono-instance + reveil de l'instance existante

### Probleme

Si l'application est lancee une seconde fois (typiquement : lancement manuel alors
que l'instance `--tray` du demarrage automatique tourne deja), deux defauts
apparaissent :

1. La seconde instance echoue a enregistrer les raccourcis globaux (deja pris au
   niveau OS par la premiere) : toutes les actions s'affichent en conflit.
2. Une seconde icone de zone de notification apparait.

### Solution

Empecher la coexistence de deux instances et, au second lancement, **reveiller**
(afficher) la fenetre de l'instance deja active plutot que d'en demarrer une autre.

Nouveau module **`src/instance.rs`**, isole et calque sur le pattern waker
cross-thread deja en place (`src/tray.rs`, handler global-hotkey) : un thread dedie
dort sur un objet noyau et appelle `ctx.request_repaint()` en cross-thread (seul un
appel depuis un thread tiers reveille la boucle winit en attente).

### Primitives Win32 (signatures confirmees, windows 0.58)

Module `Win32_System_Threading` (feature a ajouter ; ajouter aussi `Win32_Security`
si le type `SECURITY_ATTRIBUTES` reference dans les signatures l'exige a la
compilation) :

- `CreateMutexW(lpmutexattributes: Option<*const SECURITY_ATTRIBUTES>, binitialowner, lpname) -> Result<HANDLE>`
- `CreateEventW(lpeventattributes, bmanualreset, binitialstate, lpname) -> Result<HANDLE>`
- `OpenEventW(dwdesiredaccess: SYNCHRONIZATION_ACCESS_RIGHTS, binherithandle, lpname) -> Result<HANDLE>`
- `SetEvent(hevent) -> Result<()>`
- `WaitForSingleObject(hhandle, dwmilliseconds: u32) -> WAIT_EVENT`

Module `Win32_Foundation` (deja active) :

- `GetLastError() -> WIN32_ERROR`
- `ERROR_ALREADY_EXISTS = WIN32_ERROR(183)`
- `WAIT_OBJECT_0 = WAIT_EVENT(0)`
- `CloseHandle`, `INFINITE` (constante `u32::MAX` cote Threading)

Noms d'objets (prefixe `Local\` = portee par session/utilisateur, coherent avec
l'app HKCU sans privilege) :

- Mutex : `Local\WallpaperRotator_SingleInstance`
- Event : `Local\WallpaperRotator_Show` (auto-reset)

### Flux

1. **Tout debut de `main()`**, avant la creation de la fenetre/tray/hotkeys :
   appeler `instance::acquire()`.
2. `acquire()` : `CreateMutexW(None, false, mutex_name)`. Si
   `GetLastError() == ERROR_ALREADY_EXISTS` -> une instance tourne deja :
   - `OpenEventW(EVENT_MODIFY_STATE, false, event_name)` puis `SetEvent` (signale a
     la premiere instance d'afficher sa fenetre) ; ignorer l'echec d'ouverture
     (l'instance peut etre en cours d'arret).
   - Fermer les handles, renvoyer `InstanceState::AlreadyRunning`.
3. Sinon (premiere instance) : creer l'event auto-reset (`CreateEventW(None, false,
   false, event_name)`), renvoyer `InstanceState::Primary(Primary { _mutex, event,
   shared })` ou `_mutex` et `event` sont conserves vivants tout le process (leur
   `Drop` ferme les handles via `CloseHandle`).
4. Dans `main()` : si `AlreadyRunning` -> `return Ok(())` immediatement (aucun
   `eframe::run_native`). Sinon, passer `Primary` a l'`App`.
5. `Primary::install_waker(&self, ctx: egui::Context)` : spawn un thread qui boucle
   `WaitForSingleObject(event, INFINITE)` ; a chaque retour `WAIT_OBJECT_0`, met le
   flag partage `show_requested = true` et appelle `ctx.request_repaint()`.
6. `Primary::take_show_request(&self) -> bool` : lit-et-remet-a-zero le flag.

Event **auto-reset** : si la seconde instance signale avant que le thread waker ne
soit en attente, l'event reste arme et le premier `WaitForSingleObject` retourne
aussitot -> aucun reveil perdu.

### Integration `main.rs`

- `App` gagne un champ `instance: Option<instance::Primary>`.
- `install_waker` est appele dans le bloc existant garde par `hotkey_handler_set`
  (a cote de `HotkeyManager::install_handler` et `Tray::install_handler`).
- Dans `update()`, avec les autres drainages : `if self.instance.as_ref()
  .map_or(false, |p| p.take_show_request()) { self.show_from_tray(ctx); }`.
- Ordre dans `main()` : `instance::acquire()` est appele en TOUT PREMIER, avant
  `CoInitializeEx` et toute autre initialisation, afin que la seconde instance
  sorte immediatement (`return Ok(())`) sans rien initialiser ni laisser de trace.

### Etat partage (calque sur tray.rs)

```
struct Shared { inner: Mutex<bool> }   // show_requested
```

Le thread waker et `update()` se partagent `Arc<Shared>`. Pas de Condvar ici : c'est
l'objet event noyau qui porte l'attente, le `Mutex<bool>` ne fait que transporter le
flag jusqu'au fil egui.

### Limites de test

Les objets noyau nommes (mutex/event) sont difficiles a tester en unitaire de facon
fiable et isolee. Verification **manuelle** :

- Lancer l'app, puis la relancer (double-clic exe) -> la fenetre de la premiere
  revient au premier plan, **une seule** icone tray, **aucun** conflit de raccourcis.
- Quitter via le menu tray -> le mutex est libere (Drop) -> un relancement repart
  proprement en premiere instance.

---

## Phase A2 — Integration continue (sans release)

### Objectif

Verrouiller qualite et securite des dependances a chaque `push`/`pull_request`, sans
workflow de publication de binaire (projet prive, distribution manuelle).

### `.github/workflows/ci.yml`

Declencheurs : `push` sur `main`, `pull_request`.

**Job `check`** sur `windows-latest` (obligatoire : code Windows-only, `winresource`
en build-dep, COM) :

1. `actions/checkout`.
2. Installation toolchain stable avec composants `rustfmt`, `clippy`
   (`dtolnay/rust-toolchain@stable`).
3. Cache cargo (`Swatinem/rust-cache` ou cache manuel de `~/.cargo` + `target`).
4. `cargo fmt --all --check`.
5. `cargo clippy --all-targets -- -D warnings`.
6. `cargo test`.
7. `cargo build --release`.

**Job `audit`** (peut tourner sur `ubuntu-latest`, l'audit ne compile pas le code
Windows) : `cargo audit` sur `Cargo.lock` (deja versionne). Echec en cas d'advisory
RUSTSEC. Via `rustsec/audit-check@v2` (token GitHub fourni) ou installation
`cargo install cargo-audit` + `cargo audit`.

### Verification

Se valide en poussant la branche : les deux jobs doivent passer au vert sur GitHub.

---

## Phase A3 — Remontee des erreurs de persistance

### Probleme

Plusieurs sauvegardes de config utilisent `let _ = self.config.save(...)`, avalant
silencieusement un eventuel echec d'ecriture (disque plein, permission, chemin
invalide). L'utilisateur ne voit rien.

### Solution

Methode unique sur `App` :

```rust
/// Sauvegarde la config et signale tout echec dans la barre de statut.
fn persist(&mut self) {
    if let Err(e) = self.config.save(&self.config_path) {
        self.status = format!("Erreur sauvegarde config: {e}");
    }
}
```

Remplacer les `let _ = self.config.save(&self.config_path);` par `self.persist();`
aux points concernes : `pick_folder`, `ban`, suppression de dossier (boucle UI),
validation d'intervalle, `reapply_hotkeys`, reinitialisation des raccourcis.

Le demarrage automatique (`startup::set_enabled`) surface deja ses erreurs : hors
perimetre. `recycle` ne sauvegarde pas la config : inchange.

### Test

Test unitaire possible sur la logique : forcer un echec de sauvegarde via un
`config_path` invalide (ex. un chemin dont le parent n'existe pas) et verifier que
`persist` positionne un statut d'erreur. Si l'acces a `App` complet est trop lourd a
instancier en test (dependance COM `IDesktopWallpaper`), se rabattre sur la
verification que `Config::save` renvoie bien `Err` sur chemin invalide (test au
niveau `config`), la logique de statut etant triviale et couverte par revue.

---

## Self-review (couverture)

- A1 mono-instance + reveil : module `instance.rs`, integration `main.rs`,
  `Cargo.toml` feature Threading. Verif manuelle (double lancement). OK
- A2 CI : `ci.yml`, jobs check (windows) + audit. OK
- A3 erreurs : `App::persist`, remplacement des `let _ = save`. OK
- Contrainte "pas d'image en RAM", API COM : inchangees. OK
- Aucune nouvelle dependance runtime (A1 = feature windows deja presente ; A2 =
  infra CI ; A3 = pur Rust). OK

Zone a confirmer a la compilation (signalee) : necessite ou non de la feature
`Win32_Security` pour nommer `SECURITY_ATTRIBUTES` dans les signatures Threading.
