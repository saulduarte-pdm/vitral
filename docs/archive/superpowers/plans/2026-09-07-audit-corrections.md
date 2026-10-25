# Audit corrections Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Exécuter les corrections de l’audit du 2026-09-07, dans l’ordre quick wins → moyen terme → refonte, sans toucher au chantier « backlog cinq entrées » en parallèle.

**Architecture:** Hygiène d’abord (scripts/docs/mutex), puis CI verte (plafond 800), puis dette visible (code dormant + SAFETY), puis durcissement (pipe mpv + éclat `InterfaceState`). Les lots P3 (tests OS, bump crates, distribution) sont optionnels et demandent validation utilisateur.

**Tech Stack:** Rust 1.96.0, eframe/egui 0.29, crate `windows` 0.58, `cargo test --lib`, Windows 11.

**Spec:** `docs/specs/2026-09-07-audit-qualite.md`

**Ne pas toucher :** `docs/PLAN.md` (destylisation, autre chantier). Ne pas merger sur `main` tant que Task 4 (plafond 800) n’est pas verte.

**Décision 2026-09-07 (utilisateur) :** P1.2 → P1.3 → P1.4 faits (hygiène, zéro risque). **P1.1 = option A : découper.** Le plafond **800** reste la règle ; ne pas le relever.

**Numérotation P1 (spec / utilisateur) :**
| Lot | Plan | Statut |
|---|---|---|
| P1.1 | Task 4 — plafond 800, découpe | fait `bf8c92d` |
| P1.2 | Task 1 — `rebuild.ps1 --locked` | fait `462911c` |
| P1.3 | Task 2 — version crate + CONTRIBUTING | fait `4e88987` |
| P1.4 | Task 3 — mutex poison tray | fait `eedea0a` |

**Numérotation P2 :**
| Lot | Plan | Statut |
|---|---|---|
| P2.1 | Task 5 — code dormant | fait `4f20da0` |
| P2.2 | Task 6 — commentaires SAFETY | fait `263ea73` |
| P2.3 | Task 7 — pipe IPC mpv | fait `c2cc775` |
| P2.4 | Task 8 — éclat InterfaceState | fait |


---

## Fichiers (vue d’ensemble)

| Fichier | Phase | Rôle |
|---|---|---|
| `rebuild.ps1` | P1 | Ajouter `--locked` |
| `Cargo.toml` | P1 | Aligner version crate ↔ tags |
| `CONTRIBUTING.md` | P1 | Identifiants : le code est en français |
| `src/tray/evenements.rs`, `src/tray/menus.rs` | P1 | Poison mutex |
| `src/ui_bas/compact.rs`, `etendu.rs`, `src/main.rs` | P1 | Plafond 800 |
| `src/ui_central.rs`, `src/ui_bas/pied.rs`, `src/ui_bas/mod.rs` | P2 | Code dormant |
| `src/workerw.rs`, `wallpaper.rs`, `window.rs` | P2 | Commentaires SAFETY |
| `src/video.rs` | P2 | Pipe IPC mpv |
| `src/video_ipc.rs` | P2 | DACL SID + pipe duplex hérité |
| `src/app_interface.rs` | P2 | Éclat `InterfaceState` |

---

## Phase 1 — Quick wins

### Task 1: `--locked` dans rebuild.ps1

**Files:**
- Modify: `rebuild.ps1`

- [x] **Step 1:** Remplacer `cargo build --release` par `cargo build --release --locked` (même endroit que l’appel cargo existant).
- [x] **Step 2:** Lancer `rebuild.ps1` ou au minimum `cargo build --release --locked` pour confirmer que le lockfile passe.
- [x] **Step 3:** Commit `chore: passer rebuild.ps1 en --locked`

---

### Task 2: Aligner versions et CONTRIBUTING

**Files:**
- Modify: `Cargo.toml` (champ `version`)
- Modify: `CONTRIBUTING.md:21`
- Optionnel : déplacer `MEMO-DECISIONS-A1.md`, `PLAN-A1.md`, `DOC-RECETTE-A1.md`, `claudedesign.md`, `SYNTHÈSE-DESIGN.md` vers `docs/` **seulement si l’utilisateur le demande** (fichiers racine historiques). Fait le 2026-10-25 : ces fichiers sont dans [`docs/interne/`](../../../interne/).

- [x] **Step 1:** Décider avec l’utilisateur (sinon défaut) : bumper `Cargo.toml` à `0.19.0-alpha1` pour coller au tag, **ou** laisser 0.18.0 et noter l’écart dans CHANGELOG. Ne pas inventer un numéro.
- [x] **Step 2:** Remplacer la phrase « Code (identifiants, types) en anglais » par : identifiants métier en français (`poser`, `lot`, `bande`), couche Win32/OS en anglais, commentaires et rustdoc en français.
- [x] **Step 3:** Commit `docs: aligner CONTRIBUTING et version crate sur la réalité`

---

### Task 3: Poison mutex tray

**Files:**
- Modify: `src/tray/evenements.rs` (unwraps ~L15, L30, L32, L60, L70, L123)
- Modify: `src/tray/menus.rs` (~L61, L116)
- Test: tests existants `src/tray/*` — ne pas casser `cargo test --lib`

- [x] **Step 1:** Grep `lock().unwrap()` / `cv.wait().unwrap()` dans `src/tray/`.
- [x] **Step 2:** Remplacer par `unwrap_or_else(|e| e.into_inner())` (récupération poison) **ou** log + skip d’événement. Pas de nouveau crate (`parking_lot`) sauf demande explicite.
- [x] **Step 3:** `cargo test --lib tray` puis `cargo clippy --all-targets --locked -- -D warnings`
- [x] **Step 4:** Commit `fix: survivre au mutex poison du thread tray`

---

### Task 4: Rendre le plafond 800 vert

**Décision :** option A (découper). Plafond 800 inchangé. Option B écartée.

**Files (option A) :**
- Create: `src/ui_bas/transport.rs` (extrait `bande_transport` depuis `compact.rs` ~L240)
- Create: `src/ui_bas/puits.rs` (puits écran compact)
- Create: `src/ui_bas/table.rs` (extrait `ligne_table` depuis `etendu.rs` ~L706)
- Create: `src/app_bootstrap.rs` (extrait `App::new` + persistance depuis `main.rs` ~L125, L519)
- Modify: `src/ui_bas/mod.rs`, `src/main.rs`
- Verify: `pwsh -File tools/count_lignes_production.ps1` exit 0

- [x] **Step 1:** Relancer `pwsh -File tools/count_lignes_production.ps1` et coller les 3 dépassements dans le commit message (chiffres à jour, pas ceux de l’audit s’ils ont bougé).
- [x] **Step 2:** Extraire **sans changer le comportement**. Déplacer les tests collés avec les fonctions. `pub(crate)` selon le pattern des autres modules `ui_bas`.
- [x] **Step 3:** Après chaque extraction : `pwsh -File tools/count_lignes_production.ps1` + `cargo test --lib` + clippy `-D warnings`.
- [x] **Step 4:** Recette manuelle minimale : ouvrir compact, étendu, changer d’intervalle, un clic tray. Checklist README non entière, mais ces 4 points. (2026-09-07 : pas de régression, utilisateur)
- [x] **Step 5:** Commit `refactor: ramener compact/étendu/main sous le plafond 800`

**Règle :** tout ajout UI va dans un **nouveau module**, pas dans compact.rs / etendu.rs déjà hors plafond.

---

## Phase 2 — Moyen terme (après CI verte)

### Task 5: Code dormant (aligné sur `docs/archive/BACKLOG-CODE-DORMANT.md`)

**Files:**
- Modify: `src/ui_central.rs` (`ui_panneau_central` ~L365, `#[allow(dead_code)]`)
- Modify: `src/ui.rs` (`ui_selecteur_langue` seulement s’il n’a plus d’appelant)
- Modify: `src/ui_bas/mod.rs` (`pied` dead_code, `ensure_stitch_textures` L24)
- Modify: `src/ui_bas/pied.rs` — supprimer le module s’il n’a plus d’appelant live
- Verify: `graft callers` (ou grep) avant chaque suppression

- [x] **Step 1:** Relire `docs/archive/BACKLOG-CODE-DORMANT.md` — il est partiellement stale (intervalle déjà retiré ; `vider` réactivé). Ne supprimer que ce qui est **encore** mort.
- [x] **Step 2:** Pour chaque symbole : `graft callers <sym>` ; 0 callers live → supprimer. Ne pas toucher aux jetons DS (`docs/PLAN.md`).
- [x] **Step 3:** `ensure_stitch_textures` : ne plus appeler chaque frame ; charger seulement si une surface stitch est réellement peinte. Mesure : pas de nouvelle texture au repos en vue compacte native.
- [x] **Step 4:** `cargo test --lib` + clippy. Commit `chore: retirer le code UI dormant encore compilé`

**Gel :** lots stitch/`assets/stitch` du backlog cinq-entrées — ne pas les fusionner ici si ce backlog n’est pas clos.

---

### Task 6: Commentaires SAFETY

**Files:**
- Modify: tous les `unsafe` de `src/workerw.rs`, `src/wallpaper.rs`, `src/window.rs` en priorité, puis le reste (`graft grep unsafe --in src/`)
- Modify: `Cargo.toml` `[lints.clippy]` — ajouter `undocumented_unsafe_blocks = "warn"` (pas `"deny"` au premier commit)

- [x] **Step 1:** Compter les blocs `unsafe` (audit : ~54). Chaque bloc : `// SAFETY:` + invariants (thread, lifetime handle, null-check).
- [x] **Step 2:** Activer le lint en **warn**. Corriger jusqu’à clippy `-D warnings` vert **seulement** si le deny ne bloque pas un crate externe. Sinon rester en warn.
- [x] **Step 3:** Commit `docs: documenter les blocs unsafe Win32`

---

### Task 7: Durcir le pipe IPC mpv

**Files:**
- Modify: `src/video.rs` (`pipe_name`, spawn, écriture IPC)
- Create: `src/video_ipc.rs` (DACL SID + pipe duplex hérité)
- Test: tests existants `build_args` / elapsed — ne pas casser. Recette manuelle seeks ±1/±10.

- [x] **Step 1:** Lire `src/video.rs` spawn + IPC. JSON IPC Windows refuse un pipe anonyme `Stdio::piped` (duplex overlapped). Pipe duplex nommé, DACL SID utilisateur, `--input-ipc-client=fd://0`.
- [x] **Step 2:** Tests unitaires sur la construction du nom de pipe / SDDL / args (pas de spawn mpv). Round-trip write/read sur le pipe.
- [x] **Step 3:** Recette : une vidéo, seek tray, pause. Commit `fix: restreindre le pipe IPC mpv au processus courant` (`c2cc775`, recette OK 2026-09-07)

---

### Task 8: Éclat InterfaceState (après Tasks 4–5)

**Files:**
- Modify: `src/app_interface.rs`
- Modify: call sites (`graft callers InterfaceState --depth 2` avant)

- [x] **Step 1:** Extraire 3 sous-structs `pub(crate)` : `TrayState`, `HotkeyState`, `FenetreState` (noms alignés sur `MediaState` / `RotationState`). `InterfaceState` les compose. Pas de changement de comportement.
- [x] **Step 2:** `cargo test --locked` : 798 passed (5 tests nouveaux sur les sous-états + filet existant). Clippy `-D warnings` vert. Plafond 800 vert.
- [x] **Step 3:** Commit `refactor: scinder InterfaceState en sous-états`
- [x] Domaine tray : `hide_to_tray` / `show_from_tray` extraits de `impl App` vers des fonctions libres (`app_update::fenetre`), opérant sur `FenetreState` (`marquer_masquee` / `marquer_reveillee`) et `TrayState` (flyout). Suite (hotkeys, revue, profils, fenêtre restante) : [`docs/archive/BACKLOG-APP-METHODES-DOMAINES.md`](../../BACKLOG-APP-METHODES-DOMAINES.md) — hors sprint, un domaine par commit.

---

## Phase 3 — Refonte (validation utilisateur obligatoire avant de commencer)

### Task 9: Ports de test OS (optionnel)

Traits `WallpaperPort` / `RegistryPort` / `ShellPort` + impl fake. Fichiers : `src/wallpaper.rs`, `src/startup.rs`, `src/shellops.rs`. Effort L. Ne pas commencer sans go.

### Task 10: Dependabot + bumps (optionnel)

Ajouter `.github/dependabot.yml` (cargo + github-actions). Bumps `windows` 0.58 et egui 0.29 = PRs **séparées**, checklist manuelle README après chacune.

### Task 11: Distribution (optionnel)

Installeur / signature / zip light sans mpv. Hors cœur produit. Ne pas commencer sans go.

---

## Ordre d’exécution (checklist maître)

```
Task 1 → Task 2 → Task 3     # jour 1, zéro risque produit
Task 4                       # prérequis CI — bloquant
Task 5 → Task 6              # dette visible
Task 7 → Task 8              # robustesse + découplage
Task 9–11                    # seulement après validation
```

## Vérifications communes à chaque commit

```powershell
pwsh -File tools/count_lignes_production.ps1
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Cible : `stable-x86_64-pc-windows-msvc` (`rust-toolchain.toml` 1.96.0).

## Prompt de démarrage pour un autre chat

```
Exécute le plan docs/archive/superpowers/plans/2026-09-07-audit-corrections.md
en suivant superpowers:executing-plans (ou subagent-driven-development).
Spec : docs/specs/2026-09-07-audit-qualite.md
Commence à la première case `- [ ]` non cochée. Ne saute pas Task 4.
Ne touche pas docs/PLAN.md ni le backlog cinq-entrées en parallèle.
```
