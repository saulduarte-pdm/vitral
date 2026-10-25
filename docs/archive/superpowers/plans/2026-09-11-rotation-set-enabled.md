# rotation.set_enabled Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Exposer `rotation.set_enabled` avec le même effet que Demarrer/Arrêter, via un cas d’usage unique, sans COM/mpv dans le transport ACP.

**Architecture:** Décision pure `decider_set_enabled` ; `App::set_rotation_enabled` pose `running` + `pending_bascule` et s’arrête là. `executer_bascule` existant consomme le pending à la frame suivante. Bouton, tray et ACP appellent le set. Timeouts POC inchangés.

**Tech Stack:** Rust, named pipe ACP déjà en place (`src/acp/`), egui thread UI, pas de nouvelle crate.

**Spec:** `docs/archive/superpowers/specs/2026-09-11-rotation-set-enabled-design.md`

**Branche:** `feat/acp-rotation-set-enabled` (empilée sur `feat/acp-poc`). Ne pas committer sur `feat/acp-poc`.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| Create `src/acp/enabled.rs` | Décision pure + tests |
| Modify `src/acp/mod.rs` | `mod enabled`, export, `executer_job` |
| Modify `src/acp/contract.rs` | Cap, `Commande`, parse, tests |
| Modify `src/acp/pipe.rs` | Nom de cap pour l’audit |
| Modify `src/app_update/bascule.rs` | `App::set_rotation_enabled` + tests fixture |
| Modify `src/ui_bas/compact.rs` | Bouton → set |
| Modify `src/app_update/tray.rs` | Tray StartStop → set (plus d’`executer_bascule` immédiat) |
| Modify `docs/specs/2026-09-10-acp-poc-invariants.md` | Cap MVP admise |

Ne pas toucher : `executer_bascule`, autoplay (`fenetre.rs`), DACL, timeouts, projection (déjà `rotation.enabled` = `running`).

Le tray **perd** l’exécution synchrone : aujourd’hui il appelle `executer_bascule` tout de suite ; après, une frame de pending comme le bouton. Pendant la grâce, StartStop tray devient `Occupe` (aujourd’hui il rebascule). C’est voulu par la spec.

---

### Task 1: Décision pure

**Files:**
- Create: `src/acp/enabled.rs`
- Modify: `src/acp/mod.rs` (ajouter `mod enabled;` et les `pub(crate) use`)

- [ ] **Step 1: Écrire `src/acp/enabled.rs` avec les tests d’abord** (le fichier entier, tests inclus ; la fn peut compiler avec un `todo!()` si on veut voir l’échec — ici on pose tests + impl minimale dans les steps 1–3).

Créer le fichier avec **seulement** l’enum et les tests (impl `todo!()`):

```rust
//! Decision de `rotation.set_enabled` : armement UI, pas COM/mpv.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionBascule {
    Appliquer { enabled: bool },
    DejaDansLEtat,
    Occupe,
}

pub(crate) fn decider_set_enabled(
    running: bool,
    disponible: bool,
    enabled: bool,
) -> DecisionBascule {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deja_si_meme_valeur_disponible() {
        assert_eq!(
            decider_set_enabled(false, true, false),
            DecisionBascule::DejaDansLEtat
        );
        assert_eq!(
            decider_set_enabled(true, true, true),
            DecisionBascule::DejaDansLEtat
        );
    }

    #[test]
    fn deja_si_meme_valeur_indisponible() {
        assert_eq!(
            decider_set_enabled(true, false, true),
            DecisionBascule::DejaDansLEtat
        );
        assert_eq!(
            decider_set_enabled(false, false, false),
            DecisionBascule::DejaDansLEtat
        );
    }

    #[test]
    fn occupe_si_autre_valeur_indisponible() {
        assert_eq!(
            decider_set_enabled(true, false, false),
            DecisionBascule::Occupe
        );
        assert_eq!(
            decider_set_enabled(false, false, true),
            DecisionBascule::Occupe
        );
    }

    #[test]
    fn appliquer_si_autre_valeur_disponible() {
        assert_eq!(
            decider_set_enabled(false, true, true),
            DecisionBascule::Appliquer { enabled: true }
        );
        assert_eq!(
            decider_set_enabled(true, true, false),
            DecisionBascule::Appliquer { enabled: false }
        );
    }
}
```

Dans `src/acp/mod.rs`, après `mod pause;` :

```rust
mod enabled;
```

Après `pub(crate) use pause::{decider_set_paused, DecisionPause};` :

```rust
pub(crate) use enabled::{decider_set_enabled, DecisionBascule};
```

- [ ] **Step 2: Lancer les tests, constater l’échec**

Run: `cargo test --locked --lib acp::enabled::tests -- --nocapture`

Expected: FAIL (`todo!` panic) ou erreur de compilation.

- [ ] **Step 3: Implémenter**

Remplacer `todo!()` par :

```rust
pub(crate) fn decider_set_enabled(
    running: bool,
    disponible: bool,
    enabled: bool,
) -> DecisionBascule {
    if running == enabled {
        DecisionBascule::DejaDansLEtat
    } else if !disponible {
        DecisionBascule::Occupe
    } else {
        DecisionBascule::Appliquer { enabled }
    }
}
```

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked --lib acp::enabled::tests`

Expected: PASS (4 tests).

- [ ] **Step 5: Commit**

```bash
git add src/acp/enabled.rs src/acp/mod.rs
git commit -m "feat(acp): décider rotation.set_enabled (no-op et busy)"
```

---

### Task 2: Contrat JSON

**Files:**
- Modify: `src/acp/contract.rs`

- [ ] **Step 1: Ajouter les tests de parse** dans `mod tests` de `src/acp/contract.rs` (après `set_paused_true_est_accepte`) :

```rust
    #[test]
    fn set_enabled_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"e1","capability":"rotation.set_enabled","params":{"enabled":true}}"#;
        let q = parser_requete(ligne).expect("enabled");
        assert_eq!(q.commande, Commande::SetEnabled { enabled: true });
    }

    #[test]
    fn enabled_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.set_enabled","params":{"enabled":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }
```

- [ ] **Step 2: Compiler / tester — échec**

Run: `cargo test --locked --lib acp::contract::tests::set_enabled_true_est_accepte`

Expected: FAIL (variant `SetEnabled` inexistant).

- [ ] **Step 3: Implémenter le parse**

Ajouter la constante sous `CAP_SET_PAUSED` :

```rust
pub(crate) const CAP_SET_ENABLED: &str = "rotation.set_enabled";
```

Étendre l’enum :

```rust
pub(crate) enum Commande {
    StateGet,
    SetPaused { paused: bool },
    SetEnabled { enabled: bool },
}
```

Dans `parser_objet`, bras `match capability` :

```rust
        CAP_SET_PAUSED => Commande::SetPaused {
            paused: extraire_bool(params, "paused")?,
        },
        CAP_SET_ENABLED => Commande::SetEnabled {
            enabled: extraire_bool(params, "enabled")?,
        },
```

Remplacer `extraire_paused` par :

```rust
fn extraire_bool(params: &Value, cle: &str) -> Result<bool, CodeErreur> {
    let Value::Object(m) = params else {
        return Err(CodeErreur::InvalidParameters);
    };
    if m.len() != 1 {
        return Err(CodeErreur::InvalidParameters);
    }
    match m.get(cle) {
        Some(Value::Bool(v)) => Ok(*v),
        _ => Err(CodeErreur::InvalidParameters),
    }
}
```

Supprimer `extraire_paused`.

`pipe.rs` et `mod.rs` ne compilent plus (match non exhaustif) : **ne pas** encore dispatcher le métier. Ajouter des bras temporaires pour compiler :

Dans `src/acp/pipe.rs` (match `cap`) :

```rust
        Commande::StateGet => "vitral.state.get",
        Commande::SetPaused { .. } => "rotation.set_paused",
        Commande::SetEnabled { .. } => "rotation.set_enabled",
```

Dans `src/acp/mod.rs` `executer_job`, ajouter **temporairement** :

```rust
        Commande::SetEnabled { .. } => encoder_erreur(
            &job.request_id,
            Some(&app.acp.instance_id),
            Some(app.acp.state_revision),
            CodeErreur::InternalError,
        ),
```

(Ce bras sera remplacé à la Task 6.)

- [ ] **Step 4: Tests contrat**

Run: `cargo test --locked --lib acp::contract::tests`

Expected: PASS, y compris `capacite_inconnue` (`rotation.advance` reste `unknown_capability`).

- [ ] **Step 5: Commit**

```bash
git add src/acp/contract.rs src/acp/pipe.rs src/acp/mod.rs
git commit -m "feat(acp): parser rotation.set_enabled"
```

---

### Task 3: `App::set_rotation_enabled`

**Files:**
- Modify: `src/app_update/bascule.rs`

- [ ] **Step 1: Ajouter les tests** à la fin de `mod tests_bascule` dans `src/app_update/bascule.rs` :

```rust
    use crate::acp::DecisionBascule;
    use crate::app_update::tests_support::fixture_test;
    use std::time::{Duration, Instant};

    #[test]
    fn set_arme_pending_sans_executer() {
        let mut app = fixture_test();
        assert_eq!(
            app.set_rotation_enabled(true),
            DecisionBascule::Appliquer { enabled: true }
        );
        assert!(app.rotation.running);
        assert_eq!(app.rotation.pending_bascule, Some(true));
        assert_eq!(app.rotation.pending_frames, 0);
        assert_eq!(app.set_rotation_enabled(true), DecisionBascule::DejaDansLEtat);
        assert_eq!(app.rotation.pending_bascule, Some(true));
    }

    #[test]
    fn set_occupe_pendant_la_grace() {
        let mut app = fixture_test();
        app.rotation.running = true;
        app.rotation.bascule_inerte_jusqu_a = Some(Instant::now() + Duration::from_secs(60));
        assert_eq!(app.set_rotation_enabled(false), DecisionBascule::Occupe);
        assert!(app.rotation.running);
        assert!(app.rotation.pending_bascule.is_none());
        assert_eq!(app.set_rotation_enabled(true), DecisionBascule::DejaDansLEtat);
    }
```

- [ ] **Step 2: Échec**

Run: `cargo test --locked --lib app_update::bascule::tests_bascule::set_arme_pending_sans_executer`

Expected: FAIL (`set_rotation_enabled` inexistant).

- [ ] **Step 3: Implémenter** dans `impl App` de `src/app_update/bascule.rs` (après `bascule_disponible`) :

```rust
    pub(crate) fn set_rotation_enabled(&mut self, enabled: bool) -> crate::acp::DecisionBascule {
        use crate::acp::DecisionBascule;
        match crate::acp::decider_set_enabled(self.rotation.running, self.bascule_disponible(), enabled)
        {
            DecisionBascule::DejaDansLEtat => DecisionBascule::DejaDansLEtat,
            DecisionBascule::Occupe => DecisionBascule::Occupe,
            DecisionBascule::Appliquer { enabled } => {
                self.rotation.running = enabled;
                self.rotation.pending_bascule = Some(enabled);
                self.rotation.pending_frames = 0;
                diag::log(&format!("running={enabled} cause=set_rotation_enabled"));
                DecisionBascule::Appliquer { enabled }
            }
        }
    }
```

`use crate::diag;` est déjà dans le fichier. **Ne pas** appeler `executer_bascule`.

- [ ] **Step 4: Tests**

Run: `cargo test --locked --lib app_update::bascule::tests_bascule`

Expected: PASS (anciens + 2 nouveaux).

- [ ] **Step 5: Commit**

```bash
git add src/app_update/bascule.rs
git commit -m "feat(app): set_rotation_enabled arme pending comme le bouton"
```

---

### Task 4: Bouton Demarrer/Arrêter

**Files:**
- Modify: `src/ui_bas/compact.rs` (clic vers `L363-371` environ)

- [ ] **Step 1:** Remplacer le corps du `if resp.clicked() && bascule_active` :

Avant :

```rust
                    app.rotation.running = !app.rotation.running;
                    crate::diag::log(&format!(
                        "running={} cause=bouton demarrer/arreter",
                        app.rotation.running
                    ));
                    app.rotation.pending_bascule = Some(app.rotation.running);
                    app.rotation.pending_frames = 0;
                    ctx.request_repaint();
```

Après :

```rust
                    let cible = !app.rotation.running;
                    let _ = app.set_rotation_enabled(cible);
                    ctx.request_repaint();
```

Garder le garde `bascule_active` (`bascule_disponible`) : le bouton reste inerte pendant pending/grâce.

- [ ] **Step 2:** Pas de test egui nouveau. Vérifier que le crate compile.

Run: `cargo test --locked --lib ui_bas::compact::tests -- --test-threads=1`

Expected: PASS (tests layout existants). Si trop long : `cargo test --locked --lib bande_transport` n’existe pas ; alors `cargo check --locked`.

- [ ] **Step 3: Commit**

```bash
git add src/ui_bas/compact.rs
git commit -m "refactor(ui): Demarrer/Arrêter passe par set_rotation_enabled"
```

---

### Task 5: Tray StartStop

**Files:**
- Modify: `src/app_update/tray.rs` (`TrayAction::StartStop`)

- [ ] **Step 1:** Remplacer le bras `StartStop` :

Avant :

```rust
            tray::TrayAction::StartStop => {
                app.rotation.running = !app.rotation.running;
                diag::log(&format!(
                    "running={} cause=tray startstop",
                    app.rotation.running
                ));
                super::bascule::executer_bascule(app, app.rotation.running);
            }
```

Après :

```rust
            tray::TrayAction::StartStop => {
                let cible = !app.rotation.running;
                let _ = app.set_rotation_enabled(cible);
            }
```

Plus d’appel direct à `executer_bascule`. Le pending est consommé par `executer_etape` (déjà dans `update`). Pendant la grâce, `Occupe` : le tray ne rebascule pas.

Si `diag` n’est plus utilisé ailleurs dans le fichier, **ne pas** retirer l’import tant qu’il sert ; sinon clippy `unused_imports` à la Task 7.

- [ ] **Step 2:** `cargo check --locked`

Expected: OK.

- [ ] **Step 3: Commit**

```bash
git add src/app_update/tray.rs
git commit -m "refactor(tray): StartStop arme la bascule via le cas d'usage"
```

---

### Task 6: Dispatch ACP (FIFO UI)

**Files:**
- Modify: `src/acp/mod.rs` (`executer_job`)

- [ ] **Step 1: Test d’intégration léger** — ajouter dans `src/app_update/bascule.rs` `tests_bascule` (pas besoin de pipe) :

```rust
    #[test]
    fn occupe_mappe_sur_busy_côté_contrat() {
        use crate::acp::contract::{encoder_erreur, CodeErreur};
        let s = encoder_erreur("e1", Some("i"), Some(1), CodeErreur::Busy);
        assert!(s.contains("\"ok\":false"));
        assert!(s.contains("\"code\":\"busy\""));
        assert!(s.contains("\"retryable\":true"));
    }
```

(Le mapping Occupé → Busy est dans `executer_job` ; ce test fige le JSON. Le mapping lui-même est du code évident.)

- [ ] **Step 2:** Remplacer le bras temporaire `SetEnabled` dans `executer_job` (`src/acp/mod.rs`) :

```rust
        Commande::SetEnabled { enabled } => match app.set_rotation_enabled(enabled) {
            DecisionBascule::Occupe => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::Busy,
            ),
            DecisionBascule::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionBascule::Appliquer { .. } => {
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

Ajouter l’import : `use enabled::DecisionBascule;` **ou** `use crate::acp::DecisionBascule` est faux dans le même module — utiliser :

```rust
use enabled::{decider_set_enabled, DecisionBascule};
```

Non : `decider_set_enabled` n’est pas utilisé dans `mod.rs`. Seulement :

```rust
use enabled::DecisionBascule;
```

et garder `pub(crate) use enabled::{decider_set_enabled, DecisionBascule};`.

Réutiliser `encoder_pause` : même JSON `{ "status": "applied" | "already_in_desired_state" }`. Ne pas renommer.

`unavailable` extinction : déjà géré **avant** l’enqueue dans `pipe.rs` (`stop.load` → `Unavailable`). Ne pas dupliquer.

- [ ] **Step 3: Tests**

Run: `cargo test --locked --lib acp:: -- --test-threads=1`

Expected: PASS. Puis :

Run: `cargo test --locked --lib app_update::bascule::tests_bascule`

Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add src/acp/mod.rs src/app_update/bascule.rs
git commit -m "feat(acp): dispatcher rotation.set_enabled sur le thread UI"
```

---

### Task 7: Invariants + filet

**Files:**
- Modify: `docs/specs/2026-09-10-acp-poc-invariants.md`

- [ ] **Step 1: Doc**

Section 4.3 : retirer `rotation.set_enabled` de la liste interdite POC. Ajouter sous 4.1 une ligne MVP :

| Capability | Rôle | Notes |
|---|---|---|
| `rotation.set_enabled` | `enabled: true \| false` | Arme `pending_bascule` ; même effet que Demarrer/Arrêter ; no-op / `busy` selon spec 2026-09-11 |

Section 12 tableau MVP : remplacer « `rotation.set_enabled` si no-op + I/O hors UI » par « `rotation.set_enabled` (armement UI, COM/mpv toujours sur le thread UI) ».

Section 14 « Rouvrir `rotation.set_enabled` » : noter « rouvert 2026-09-11 : no-op = déjà dans l’état ; non bloquant pipe = pas d’`executer_bascule` depuis l’ACP ».

- [ ] **Step 2: Filet**

Run:

```
cargo fmt
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Expected: clippy clean, tests verts (844 + les nouveaux).

Si clippy `unused_imports` sur `diag` dans `tray.rs`, retirer l’import.

- [ ] **Step 3: Commit**

```bash
git add docs/specs/2026-09-10-acp-poc-invariants.md src/app_update/tray.rs
git commit -m "docs: admettre rotation.set_enabled au contrat ACP MVP"
```

---

## Recette manuelle (après Task 7)

Release de **cette** branche. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`.

```json
{"protocol_version":1,"request_id":"e1","capability":"rotation.set_enabled","params":{"enabled":true}}
```

Attendu : `applied`, UI « Arrêter », fonds ensuite. Second `true` : `already_in_desired_state`. Pendant grâce, `enabled:false` : `busy`.
