# rotation.advance + rotation.previous Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Exposer `rotation.advance` et `rotation.previous` (même spec) via `App::advance` / `App::previous`, même effet que ◀◀ / ▶▶, sans I/O dans `src/acp/`.

**Architecture:** Décision pure `decider_pas(running)` → `Appliquer` | `RotationArretee` (pas d’`Occupe`, pas de `DejaDansLEtat`). Sur `Appliquer`, appeler `action_next` / `action_previous` existants (pause, kill mpv, `apply_*`, minuteur restent sur le thread UI). UI / tray / hotkeys ne changent pas. `executer_job` mappe succès vers `encoder_pause` (`applied`) et `RotationArretee` vers `precondition_failed`. Params `{}`. Timeouts POC inchangés.

**Tech Stack:** Rust, named pipe ACP (`src/acp/`), thread UI egui + COM/mpv existants, pas de nouvelle crate.

**Spec:** `docs/superpowers/specs/2026-09-14-rotation-advance-previous-design.md`

**Branche:** `feat/acp-rotation-advance` depuis `origin/main` **après** merge de la PR #19 (`rotation.set_stop`). Pas de commit sur `main`. Ne pas empiler sur `feat/acp-rotation-set-noir`.

**Tests:** `cargo test --locked <filtre>` uniquement. **Interdit :** `cargo test --lib` (crate binaire, pas de `[lib]`).

---

## Prérequis (avant Task 1)

- [ ] PR #19 mergée dans `origin/main`.
- [ ] `git fetch origin main && git switch -c feat/acp-rotation-advance origin/main`
- [ ] Spec + ce plan présents sur la branche (les copier depuis le worktree local s’ils n’étaient pas commités : `docs/superpowers/specs/2026-09-14-rotation-advance-previous-design.md`, `docs/superpowers/plans/2026-09-14-rotation-advance-previous.md`). Premier commit de branche autorisé : `docs: spec et plan rotation.advance / previous`.
- [ ] Graft avant grep. Plafond 800 CI : ne pas « réparer ». Recette concurrence : plus tard. Ne pas ajouter d’historique / chemins à la projection. Ne pas modifier tray / hotkeys.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| Create `src/acp/pas.rs` | Décision pure partagée + tests |
| Modify `src/acp/mod.rs` | `mod pas`, export, `executer_job` |
| Modify `src/acp/contract.rs` | Caps, `Commande`, parse, tests ; déplacer `capacite_inconnue` |
| Modify `src/acp/pipe.rs` | Noms de cap pour l’audit |
| Modify `src/app_media/actions.rs` | `App::advance` / `App::previous` (appellent `action_*`) |
| Modify `src/app_update/mod.rs` | Tests fixture `tests_pas_acp` |
| Modify `docs/specs/2026-09-10-acp-poc-invariants.md` | Caps admises au contrat |

Ne pas toucher : `compact.rs`, `tray.rs`, `handle_hotkey`, `apply_next` / `apply_previous` (corps), DACL, timeouts, projection, plafond 800 CI.

---

### Task 1: Décision pure

**Files:**
- Create: `src/acp/pas.rs`
- Modify: `src/acp/mod.rs` (`mod pas;` + `pub(crate) use`)

- [ ] **Step 1: Créer `src/acp/pas.rs` avec tests + `todo!()`**

```rust
//! Decision de `rotation.advance` / `rotation.previous` : pas d'I/O ACP.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionPas {
    Appliquer,
    RotationArretee,
}

pub(crate) fn decider_pas(running: bool) -> DecisionPas {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arretee_si_pas_running() {
        assert_eq!(decider_pas(false), DecisionPas::RotationArretee);
    }

    #[test]
    fn appliquer_si_running() {
        assert_eq!(decider_pas(true), DecisionPas::Appliquer);
    }
}
```

Dans `src/acp/mod.rs`, après `mod stop;` :

```rust
mod pas;
```

Après `pub(crate) use stop::{decider_set_stop, DecisionStop};` :

```rust
pub(crate) use pas::{decider_pas, DecisionPas};
```

- [ ] **Step 2: Lancer les tests, constater l’échec**

Run: `cargo test --locked acp::pas::tests -- --nocapture`

Expected: FAIL (`todo!` panic).

- [ ] **Step 3: Implémenter**

Remplacer `todo!()` par :

```rust
pub(crate) fn decider_pas(running: bool) -> DecisionPas {
    if running {
        DecisionPas::Appliquer
    } else {
        DecisionPas::RotationArretee
    }
}
```

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked acp::pas::tests`

Expected: PASS (2 tests).

- [ ] **Step 5: Commit**

```bash
git add src/acp/pas.rs src/acp/mod.rs
git commit -m "feat(acp): décider rotation.advance / previous (arrêtée)"
```

---

### Task 2: Contrat JSON

**Files:**
- Modify: `src/acp/contract.rs`
- Modify: `src/acp/pipe.rs` (match exhaustif)
- Modify: `src/acp/mod.rs` (`executer_job` bras temporaires)

- [ ] **Step 1: Tests de parse + déplacer `capacite_inconnue`**

Dans `mod tests` de `src/acp/contract.rs`, **remplacer** le test `capacite_inconnue` (il utilise encore `rotation.advance`) par :

```rust
    #[test]
    fn capacite_inconnue() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.ban","params":{}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::UnknownCapability));
    }

    #[test]
    fn advance_params_vides_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"a1","capability":"rotation.advance","params":{}}"#;
        let q = parser_requete(ligne).expect("advance");
        assert_eq!(q.commande, Commande::Advance);
    }

    #[test]
    fn previous_params_vides_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"p1","capability":"rotation.previous","params":{}}"#;
        let q = parser_requete(ligne).expect("previous");
        assert_eq!(q.commande, Commande::Previous);
    }

    #[test]
    fn advance_cle_extra_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.advance","params":{"x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn previous_cle_extra_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.previous","params":{"x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }
```

- [ ] **Step 2: Compiler / tester — échec**

Run: `cargo test --locked acp::contract::tests::advance_params_vides_est_accepte`

Expected: FAIL (variant `Advance` inexistant).

- [ ] **Step 3: Implémenter le parse**

Ajouter sous `CAP_SET_STOP` :

```rust
pub(crate) const CAP_ADVANCE: &str = "rotation.advance";
pub(crate) const CAP_PREVIOUS: &str = "rotation.previous";
```

Étendre l’enum (garder les variants existants) :

```rust
    Advance,
    Previous,
```

Dans `parser_objet`, bras `match capability` après `CAP_SET_STOP` :

```rust
        CAP_ADVANCE => {
            verifier_objet_vide(params)?;
            Commande::Advance
        }
        CAP_PREVIOUS => {
            verifier_objet_vide(params)?;
            Commande::Previous
        }
```

`pipe.rs` et `mod.rs` ne compilent plus (match non exhaustif). Bras **temporaires** :

Dans `src/acp/pipe.rs` (match `cap`) :

```rust
        Commande::Advance => "rotation.advance",
        Commande::Previous => "rotation.previous",
```

Dans `src/acp/mod.rs` `executer_job`, **temporairement** (remplacé Task 4) :

```rust
        Commande::Advance | Commande::Previous => encoder_erreur(
            &job.request_id,
            Some(&app.acp.instance_id),
            Some(app.acp.state_revision),
            CodeErreur::InternalError,
        ),
```

- [ ] **Step 4: Tests contrat**

Run: `cargo test --locked acp::contract::tests`

Expected: PASS. `capacite_inconnue` (`rotation.ban`) reste `unknown_capability`.

- [ ] **Step 5: Commit**

```bash
git add src/acp/contract.rs src/acp/pipe.rs src/acp/mod.rs
git commit -m "feat(acp): parser rotation.advance et rotation.previous"
```

---

### Task 3: `App::advance` / `App::previous`

**Files:**
- Modify: `src/app_media/actions.rs`
- Modify: `src/app_update/mod.rs` (tests seulement)
- Ne pas modifier `compact.rs` / `tray.rs` / `main.rs` (`action_next` / `action_previous` inchangés).

- [ ] **Step 1: Ajouter les tests** à la fin de `src/app_update/mod.rs` :

```rust
#[cfg(test)]
mod tests_pas_acp {
    use crate::acp::DecisionPas;
    use crate::app_update::tests_support;

    #[test]
    fn arretee_ne_mute_pas() {
        let mut app = tests_support::fixture_test();
        assert!(!app.rotation.running);
        assert_eq!(app.advance(), DecisionPas::RotationArretee);
        assert_eq!(app.previous(), DecisionPas::RotationArretee);
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn advance_sort_de_pause_et_n_est_pas_idempotent() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        assert_eq!(
            app.set_pause(true),
            crate::acp::DecisionPause::Appliquer { paused: true }
        );
        assert!(app.rotation.pause_reste.is_some());
        assert_eq!(app.advance(), DecisionPas::Appliquer);
        assert!(app.rotation.pause_reste.is_none());
        assert_eq!(app.advance(), DecisionPas::Appliquer);
    }

    #[test]
    fn previous_sort_de_pause() {
        let mut app = tests_support::fixture_test();
        app.rotation.running = true;
        assert_eq!(
            app.set_pause(true),
            crate::acp::DecisionPause::Appliquer { paused: true }
        );
        assert_eq!(app.previous(), DecisionPas::Appliquer);
        assert!(app.rotation.pause_reste.is_none());
    }
}
```

- [ ] **Step 2: Compiler — échec**

Run: `cargo test --locked tests_pas_acp -- --nocapture`

Expected: FAIL (`advance` / `previous` inexistants).

- [ ] **Step 3: Implémenter** dans `src/app_media/actions.rs`, dans le `impl App` **après** `action_previous` :

```rust
    pub(crate) fn advance(&mut self) -> crate::acp::DecisionPas {
        use crate::acp::DecisionPas;
        match crate::acp::decider_pas(self.rotation.running) {
            DecisionPas::RotationArretee => DecisionPas::RotationArretee,
            DecisionPas::Appliquer => {
                self.action_next();
                DecisionPas::Appliquer
            }
        }
    }

    pub(crate) fn previous(&mut self) -> crate::acp::DecisionPas {
        use crate::acp::DecisionPas;
        match crate::acp::decider_pas(self.rotation.running) {
            DecisionPas::RotationArretee => DecisionPas::RotationArretee,
            DecisionPas::Appliquer => {
                self.action_previous();
                DecisionPas::Appliquer
            }
        }
    }
```

- [ ] **Step 4: Tests fixture**

Run: `cargo test --locked tests_pas_acp`

Expected: PASS (3 tests). Les tests existants `action_next` / `apply_previous` restent verts (geste inchangé).

- [ ] **Step 5: Commit**

```bash
git add src/app_media/actions.rs src/app_update/mod.rs
git commit -m "feat(acp): App::advance et App::previous (gate running)"
```

---

### Task 4: Brancher `executer_job`

**Files:**
- Modify: `src/acp/mod.rs`

- [ ] **Step 1: Remplacer les bras temporaires** `Commande::Advance | Commande::Previous` par :

```rust
        Commande::Advance => match app.advance() {
            DecisionPas::RotationArretee => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::PreconditionFailed,
            ),
            DecisionPas::Appliquer => {
                synchroniser_revision(app);
                encoder_pause(
                    &job.request_id,
                    &app.acp.instance_id,
                    app.acp.state_revision,
                    false,
                )
            }
        },
        Commande::Previous => match app.previous() {
            DecisionPas::RotationArretee => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::PreconditionFailed,
            ),
            DecisionPas::Appliquer => {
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

Ajouter `DecisionPas` aux imports déjà présents via `use` du crate (`pub(crate) use pas::…` suffit : `executer_job` est dans le même module que les `use DecisionStop`). Importer `DecisionPas` comme `DecisionStop` : dans le fichier, après les autres `use` de décisions, le `match` utilise `DecisionPas::` — ajouter en tête de `executer_job` n’est pas nécessaire si `DecisionPas` est `pub(crate) use` dans `acp/mod.rs` (même crate module parent). `executer_job` est dans `acp/mod.rs` et utilise déjà `DecisionStop` sans préfixe grâce au `pub(crate) use`. Pareil pour `DecisionPas`.

Ne pas appeler `apply_next` / `kill_all_videos` depuis `executer_job`.

- [ ] **Step 2: Compiler le filet ciblé**

Run: `cargo test --locked acp::pas::tests tests_pas_acp acp::contract::tests -- --nocapture`

Expected: PASS. Clippy du crate : `cargo clippy --all-targets --locked -- -D warnings` (ne pas « réparer » un warning plafond 800 dans `compact.rs` / `etendu.rs` / `main.rs`).

- [ ] **Step 3: Commit**

```bash
git add src/acp/mod.rs
git commit -m "feat(acp): brancher advance / previous sur App::advance"
```

---

### Task 5: Contrat documenté (`invariants.md`)

**Files:**
- Modify: `docs/specs/2026-09-10-acp-poc-invariants.md`

- [ ] **Step 1: Admettre les caps**

Tableau §4.1, après `rotation.set_stop` :

```markdown
| `rotation.advance` | params `{}` | Même effet que ▶▶ : `App::advance` → `action_next` ; `!running` → `precondition_failed` ; pas de no-op ; `apply_*` / mpv dans le cas d’usage, jamais depuis `acp/` |
| `rotation.previous` | params `{}` | Même spec que `advance` via `App::previous` → `action_previous` |
```

§4.3 : retirer « `rotation.advance` / précédent, » (laisser membership, ban, etc.).

§7 `capability` : ajouter `rotation.advance` et `rotation.previous`.

§7 `params` : ajouter `; `advance` / `previous` : `{}``.

§7 succès : le statut `applied` couvre aussi advance / previous (pas de `already_in_desired_state` pour ces deux-là).

Tableau MVP §12 : ajouter `rotation.advance` / `rotation.previous` livrés (cas d’usage unique, gate `!running`, I/O hors `acp/`).

§14 nouvelle ligne :

```markdown
| `rotation.advance` / `previous` | Rouvert 2026-09-14 : `!running` = `precondition_failed` ; pas de `already_in_desired_state` ; pas d’`expected_state_revision` ; pending/grâce = appliquer ; recette concurrence close 2026-09-21 |
```

- [ ] **Step 2: Commit**

```bash
git add docs/specs/2026-09-10-acp-poc-invariants.md
git commit -m "docs(acp): admettre rotation.advance et rotation.previous"
```

---

### Task 6: Filet + recette pipe

- [ ] **Step 1: Filet**

Run: `cargo test --locked`

Expected: PASS (tous les tests).

Run: `cargo clippy --all-targets --locked -- -D warnings`

Expected: PASS **ou** le seul échec héritage plafond 800 dans `compact.rs` / `etendu.rs` / `main.rs` — ne pas réparer.

- [ ] **Step 2: Recette agent** (pas une checklist clics)

Tuer `vitral.exe`. `Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue`. `cargo build --release --locked`. Lancer uniquement `<session>\target\release\vitral.exe`. Pipe `\\.\pipe\vitral-acp-v1`, UTF-8 sans BOM, `TokenImpersonationLevel.Identification`.

Départ : rotation arrêtée.

1. `rotation.advance` `{}` → `precondition_failed`.
2. `rotation.previous` `{}` → `precondition_failed`.
3. `rotation.set_enabled` `{ "enabled": true }` → `applied` (attendre `rotation.enabled` vrai).
4. `rotation.advance` `{}` → `applied` ; `state.get` : `paused` faux.
5. Second `rotation.advance` `{}` → `applied` encore (révision a bougé).
6. `rotation.previous` `{}` → `applied`.
7. `rotation.set_enabled` `{ "enabled": false }`.

- [ ] **Step 3:** Pas de commit vide. Si le filet a forcé un correctif, commit séparé `fix(acp): …`.

---

## Hors plan

- Recette concurrence humain + IA.
- Plafond 800 CI.
- `expected_state_revision`.
- Changer tray / hotkeys pour refuser à l’arrêt.
