# rotation.set_stop Implementation Plan

> **Rename 2026-09-14 :** le bouton UI s'appelle STOP. Capability `rotation.set_stop` (plus `rotation.set_noir`). Cas d'usage `App::set_stop` / `action_stop`. Flag interne `ecran_noir` inchangé (couverture COM).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Exposer `rotation.set_stop` avec le même effet que le bouton STOP, via `App::set_stop` unique, sans I/O dans `src/acp/`.

**Architecture:** Décision pure `decider_set_noir` (trois issues : `Appliquer`, `DejaDansLEtat`, `RotationArretee` ; pas d’`Occupe`). `set_noir` garde pause + COM (`couvrir_ecrans_noir_reversible` / `restaurer_apres_noir`) sur le thread UI. `action_noir` devient un toggle `set_noir(!ecran_noir)`. `executer_job` mappe succès vers `encoder_pause` et `RotationArretee` vers `precondition_failed`. Timeouts POC inchangés.

**Tech Stack:** Rust, named pipe ACP (`src/acp/`), thread UI egui + COM IDesktopWallpaper, pas de nouvelle crate.

**Spec:** `docs/superpowers/specs/2026-09-14-rotation-set-noir-design.md`

**Branche:** `feat/acp-rotation-set-noir` depuis `origin/main` **après** merge de la PR #18 (`profile.set_active`). Pas de commit sur `main`. Ne pas empiler sur `feat/acp-profile-set-active`.

**Tests:** `cargo test --locked <filtre>` uniquement. **Interdit :** `cargo test --lib` (crate binaire, pas de `[lib]`).

---

## Prérequis (avant Task 1)

- [ ] PR #18 mergée dans `origin/main`.
- [ ] `git fetch origin main && git switch -c feat/acp-rotation-set-noir origin/main`
- [ ] Spec + ce plan présents sur la branche (les copier depuis le worktree local s’ils n’étaient pas commités : `docs/superpowers/specs/2026-09-14-rotation-set-noir-design.md`, `docs/superpowers/plans/2026-09-14-rotation-set-noir.md`). Premier commit de branche autorisé : `docs: spec et plan rotation.set_noir`.
- [ ] Graft avant grep. Plafond 800 CI : ne pas « réparer ». Recette concurrence : plus tard. Ne pas ajouter `ecran_noir` à `RotationProj`.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| Create `src/acp/noir.rs` | Décision pure + tests |
| Modify `src/acp/mod.rs` | `mod noir`, export, `executer_job` |
| Modify `src/acp/contract.rs` | Cap, `Commande`, parse, tests |
| Modify `src/acp/pipe.rs` | Nom de cap pour l’audit |
| Modify `src/app_update/mod.rs` | `App::set_noir`, wrapper `action_noir`, tests fixture |
| Modify `docs/specs/2026-09-10-acp-poc-invariants.md` | Cap MVP admise au contrat |

Ne pas toucher : UI compact (`action_noir` inchangé comme appel), `couvrir_ecrans_noir_reversible` / `restaurer_apres_noir` (appelés seulement depuis `set_noir`), DACL, timeouts, projection, plafond 800 CI, `rotation.advance` / précédent.

---

### Task 1: Décision pure

**Files:**
- Create: `src/acp/noir.rs`
- Modify: `src/acp/mod.rs` (`mod noir;` + `pub(crate) use`)

- [ ] **Step 1: Créer `src/acp/noir.rs` avec tests + `todo!()`**

```rust
//! Decision de `rotation.set_noir` : cas d'usage unique, pas d'I/O ACP.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionNoir {
    Appliquer { enabled: bool },
    DejaDansLEtat,
    RotationArretee,
}

pub(crate) fn decider_set_noir(
    running: bool,
    ecran_noir: bool,
    enabled: bool,
) -> DecisionNoir {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arretee_si_pas_running_true_ou_false() {
        assert_eq!(
            decider_set_noir(false, false, true),
            DecisionNoir::RotationArretee
        );
        assert_eq!(
            decider_set_noir(false, false, false),
            DecisionNoir::RotationArretee
        );
    }

    #[test]
    fn deja_si_meme_etat() {
        assert_eq!(
            decider_set_noir(true, true, true),
            DecisionNoir::DejaDansLEtat
        );
        assert_eq!(
            decider_set_noir(true, false, false),
            DecisionNoir::DejaDansLEtat
        );
    }

    #[test]
    fn appliquer_si_oppose() {
        assert_eq!(
            decider_set_noir(true, false, true),
            DecisionNoir::Appliquer { enabled: true }
        );
        assert_eq!(
            decider_set_noir(true, true, false),
            DecisionNoir::Appliquer { enabled: false }
        );
    }
}
```

Dans `src/acp/mod.rs`, après `mod profile;` :

```rust
mod noir;
```

Après `pub(crate) use profile::{decider_set_active, DecisionProfil};` :

```rust
pub(crate) use noir::{decider_set_noir, DecisionNoir};
```

- [ ] **Step 2: Lancer les tests, constater l’échec**

Run: `cargo test --locked acp::noir::tests -- --nocapture`

Expected: FAIL (`todo!` panic).

- [ ] **Step 3: Implémenter**

Remplacer `todo!()` par :

```rust
pub(crate) fn decider_set_noir(
    running: bool,
    ecran_noir: bool,
    enabled: bool,
) -> DecisionNoir {
    if !running {
        return DecisionNoir::RotationArretee;
    }
    if ecran_noir == enabled {
        DecisionNoir::DejaDansLEtat
    } else {
        DecisionNoir::Appliquer { enabled }
    }
}
```

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked acp::noir::tests`

Expected: PASS (3 tests).

- [ ] **Step 5: Commit**

```bash
git add src/acp/noir.rs src/acp/mod.rs
git commit -m "feat(acp): décider rotation.set_noir (no-op et arrêtée)"
```

---

### Task 2: Contrat JSON

**Files:**
- Modify: `src/acp/contract.rs`
- Modify: `src/acp/pipe.rs` (match exhaustif)
- Modify: `src/acp/mod.rs` (`executer_job` bras temporaire)

- [ ] **Step 1: Ajouter les tests de parse** dans `mod tests` de `src/acp/contract.rs` (après `set_active_cle_extra_est_invalide`) :

```rust
    #[test]
    fn set_noir_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"n1","capability":"rotation.set_noir","params":{"enabled":true}}"#;
        let q = parser_requete(ligne).expect("noir");
        assert_eq!(q.commande, Commande::SetNoir { enabled: true });
    }

    #[test]
    fn set_noir_enabled_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.set_noir","params":{"enabled":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn set_noir_cle_extra_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.set_noir","params":{"enabled":true,"x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }
```

- [ ] **Step 2: Compiler / tester — échec**

Run: `cargo test --locked acp::contract::tests::set_noir_true_est_accepte`

Expected: FAIL (variant `SetNoir` inexistant).

- [ ] **Step 3: Implémenter le parse**

Ajouter sous `CAP_SET_ACTIVE` :

```rust
pub(crate) const CAP_SET_NOIR: &str = "rotation.set_noir";
```

Étendre l’enum (garder les variants existants, ajouter `SetNoir`) :

```rust
    SetNoir { enabled: bool },
```

Dans `parser_objet`, bras `match capability` après `CAP_SET_ACTIVE` :

```rust
        CAP_SET_NOIR => Commande::SetNoir {
            enabled: extraire_bool(params, "enabled")?,
        },
```

`pipe.rs` et `mod.rs` ne compilent plus (match non exhaustif). Bras **temporaires** :

Dans `src/acp/pipe.rs` (match `cap`) :

```rust
        Commande::SetNoir { .. } => "rotation.set_noir",
```

Dans `src/acp/mod.rs` `executer_job`, **temporairement** (remplacé Task 4) :

```rust
        Commande::SetNoir { .. } => encoder_erreur(
            &job.request_id,
            Some(&app.acp.instance_id),
            Some(app.acp.state_revision),
            CodeErreur::InternalError,
        ),
```

- [ ] **Step 4: Tests contrat**

Run: `cargo test --locked acp::contract::tests`

Expected: PASS. `capacite_inconnue` (`rotation.advance`) reste `unknown_capability`.

- [ ] **Step 5: Commit**

```bash
git add src/acp/contract.rs src/acp/pipe.rs src/acp/mod.rs
git commit -m "feat(acp): parser rotation.set_noir"
```

---

### Task 3: `App::set_noir` + wrapper `action_noir`

**Files:**
- Modify: `src/app_update/mod.rs`

Les appels UI `crate::app_update::action_noir(app)` restent valides. Ne pas modifier `compact.rs`.

Si le match tray refuse un type de retour, ignorer `DecisionNoir` avec un bloc `{ app.set_noir(...); }` — uniquement si la compile l’exige, comme le lot profil.

- [ ] **Step 1: Ajouter les tests** après `mod tests_noir` dans `src/app_update/mod.rs` :

```rust
#[cfg(test)]
mod tests_noir_acp {
    use crate::acp::DecisionNoir;
    use crate::app_update::tests_support;

    #[test]
    fn arretee_ne_mute_pas() {
        let mut app = tests_support::fixture_test();
        assert!(!app.rotation.running);
        assert_eq!(app.set_noir(true), DecisionNoir::RotationArretee);
        assert_eq!(app.set_noir(false), DecisionNoir::RotationArretee);
        assert!(!app.rotation.ecran_noir);
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn deja_si_meme_etat() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        assert_eq!(app.set_noir(false), DecisionNoir::DejaDansLEtat);
        assert!(!app.rotation.ecran_noir);
    }

    #[test]
    fn appliquer_allume_et_no_op_ensuite() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        let dw = app.media.dw.clone();
        let fonds_avant: Vec<(u32, String)> = (0..app.media.monitor_count)
            .filter_map(|i| {
                crate::wallpaper::get_wallpaper(&app.media.dw, i)
                    .ok()
                    .map(|p| (i, p))
            })
            .collect();
        struct RestaureFonds {
            dw: windows::Win32::UI::Shell::IDesktopWallpaper,
            fonds: Vec<(u32, String)>,
        }
        impl Drop for RestaureFonds {
            fn drop(&mut self) {
                for (i, chemin) in &self.fonds {
                    let _ =
                        crate::wallpaper::set_wallpaper(&self.dw, *i, std::path::Path::new(chemin));
                }
            }
        }
        let _restaure = RestaureFonds {
            dw,
            fonds: fonds_avant,
        };

        assert_eq!(
            app.set_noir(true),
            DecisionNoir::Appliquer { enabled: true }
        );
        assert!(app.rotation.ecran_noir);
        assert!(app.rotation.pause_reste.is_some());
        assert_eq!(app.set_noir(true), DecisionNoir::DejaDansLEtat);
        assert_eq!(
            app.set_noir(false),
            DecisionNoir::Appliquer { enabled: false }
        );
        assert!(!app.rotation.ecran_noir);
        assert!(app.rotation.pause_reste.is_none());
    }
}
```

- [ ] **Step 2: Compiler — échec**

Run: `cargo test --locked tests_noir_acp -- --nocapture`

Expected: FAIL (`set_noir` inexistant).

- [ ] **Step 3: Implémenter**

Ajouter `impl App` **avant** `fn action_noir` (garder le doc-comment actuel de `action_noir` sur le wrapper) :

```rust
impl App {
    pub(crate) fn set_noir(&mut self, enabled: bool) -> crate::acp::DecisionNoir {
        use crate::acp::DecisionNoir;
        match crate::acp::decider_set_noir(
            self.rotation.running,
            self.rotation.ecran_noir,
            enabled,
        ) {
            DecisionNoir::RotationArretee => DecisionNoir::RotationArretee,
            DecisionNoir::DejaDansLEtat => DecisionNoir::DejaDansLEtat,
            DecisionNoir::Appliquer { enabled: true } => {
                self.rotation.ecran_noir = true;
                if self.rotation.pause_reste.is_none() {
                    self.basculer_pause();
                }
                self.couvrir_ecrans_noir_reversible();
                crate::diag::log("noir=true");
                DecisionNoir::Appliquer { enabled: true }
            }
            DecisionNoir::Appliquer { enabled: false } => {
                self.rotation.ecran_noir = false;
                self.restaurer_apres_noir();
                if self.rotation.pause_reste.is_some() {
                    self.basculer_pause();
                }
                crate::diag::log("noir=false");
                DecisionNoir::Appliquer { enabled: false }
            }
        }
    }
}
```

Remplacer le corps de `action_noir` par :

```rust
pub(crate) fn action_noir(app: &mut App) {
    let _ = app.set_noir(!app.rotation.ecran_noir);
}
```

Ne pas appeler COM depuis `acp/`. Ne pas remplacer `basculer_pause` par un autre chemin. `tests_noir` existants restent sur `action_noir`.

- [ ] **Step 4: Tests**

Run: `cargo test --locked tests_noir`

Expected: PASS (`tests_noir` + `tests_noir_acp`). `fixture_test` utilise COM IDesktopWallpaper — voulu.

- [ ] **Step 5: Commit**

```bash
git add src/app_update/mod.rs
git commit -m "feat(app): extraire set_noir depuis action_noir"
```

---

### Task 4: Dispatcher `executer_job`

**Files:**
- Modify: `src/acp/mod.rs`

- [ ] **Step 1: Remplacer le bras temporaire** `SetNoir` dans `executer_job` par :

```rust
        Commande::SetNoir { enabled } => match app.set_noir(enabled) {
            DecisionNoir::RotationArretee => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::PreconditionFailed,
            ),
            DecisionNoir::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionNoir::Appliquer { .. } => {
                synchroniser_revision(app);
                encoder_pause(
                    &job.request_id,
                    &app.acp.instance_id,
                    app.acp.state_revision,
                    false,
                )
            }
        },
```

`DecisionNoir` est déjà réexporté depuis ce module. Pas de bras `Occupe`. Pas d’appel COM / `basculer_pause` dans `acp/`. `PreconditionFailed` n’est pas `retryable`.

- [ ] **Step 2: Filet ciblé**

Run: `cargo test --locked acp::`

Expected: PASS (noir + contract + profile + favorites + enabled + pause).

- [ ] **Step 3: Commit**

```bash
git add src/acp/mod.rs
git commit -m "feat(acp): dispatcher rotation.set_noir sur le thread UI"
```

---

### Task 5: Invariants + filet

**Files:**
- Modify: `docs/specs/2026-09-10-acp-poc-invariants.md`

- [ ] **Step 1: Doc**

Section 4.1 : ajouter une ligne après `profile.set_active` :

| Capability | Rôle | Notes |
|---|---|---|
| `rotation.set_noir` | `enabled: true \| false` | Même effet que le bouton NOIR : `App::set_noir` ; `!running` → `precondition_failed` ; no-op `already_in_desired_state` ; COM/pause dans le cas d’usage, jamais depuis `acp/` |

Section 4.3 : retirer « NOIR ». Le texte devient :

`rotation.advance` / précédent, favoris membership (chemins), ban, seek mpv, shell (`shellops`), dossiers, config brute, startup Run, update, foreground fenêtre (focus DAW).

Section 7 : `capability` inclut `rotation.set_noir` ; `params` : `set_noir` : `{ "enabled": bool }` (même forme que `set_enabled` / `set_favorites_mode`). Ligne succès : pause / enabled / favorites / set_active / set_noir = `{ "status": "applied" \| "already_in_desired_state" }`.

Section 12 MVP : noter `rotation.set_noir` comme livré (cas d’usage unique `set_noir`, gate `!running` = `precondition_failed`, I/O hors `acp/`).

Section 14 : ajouter une ligne `rotation.set_noir` — rouvert 2026-09-14 : `!running` = `precondition_failed` (true et false) ; no-op = déjà `ecran_noir` ; pas de `busy` métier ; COM/pause dans `set_noir`. Recette concurrence close 2026-09-21. Ne pas exposer `ecran_noir` dans la projection.

- [ ] **Step 2: Filet**

Run:

```
cargo fmt
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Expected: clippy clean, tests verts. **Pas** `cargo test --lib`. Si rustfmt touche des fichiers de ce lot, les inclure au commit.

- [ ] **Step 3: Commit**

```bash
git add docs/specs/2026-09-10-acp-poc-invariants.md
git commit -m "docs: admettre rotation.set_noir au contrat ACP MVP"
```

Ne pas committer d’autres fichiers dirty (prompts, règles) s’ils n’appartiennent pas à ce lot.

---

## Recette pipe (après Task 5) — agent, pas clics

Relancer **cette** branche : tuer `vitral.exe`, `unset CARGO_TARGET_DIR`, `cargo build --release --locked` → uniquement `<session>\target\release\vitral.exe`. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`.

Départ : rotation arrêtée.

```json
{"protocol_version":1,"request_id":"n0","capability":"rotation.set_noir","params":{"enabled":true}}
```

Attendu : `precondition_failed`. Même cap `enabled: false` → `precondition_failed`. Puis `rotation.set_enabled` `{enabled: true}` → `applied`. Puis `set_noir` `true` → `applied`, `state.get` `paused` vrai. Second `true` → `already_in_desired_state`. Puis `false` → `applied`, `paused` faux. Remettre `set_enabled` `false`.

Pas de checklist clics. Recette concurrence humain+IA : plus tard.
