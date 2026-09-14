# source.set_favorites_mode Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Exposer `source.set_favorites_mode` avec le même effet que la case Favoris / le tray, via `App::basculer_favoris` unique, sans I/O dans `src/acp/`.

**Architecture:** Décision pure `decider_set_favorites_mode` (deux issues, pas d’`Occupe`). `basculer_favoris` retourne `DecisionFavoris` et garde persist + historique + `refresh()` sur le thread UI. `executer_job` mappe vers `encoder_pause`. Timeouts POC inchangés.

**Tech Stack:** Rust, named pipe ACP (`src/acp/`), thread UI egui, pas de nouvelle crate.

**Spec:** `docs/superpowers/specs/2026-09-11-source-set-favorites-mode-design.md`

**Branche:** `feat/acp-source-set-favorites-mode` (empilée sur `feat/acp-rotation-set-enabled` / PR #12). Pas de commit sur `main` ni `feat/acp-poc`.

**Tests:** `cargo test --locked <filtre>` uniquement. **Interdit :** `cargo test --lib` (crate binaire, pas de `[lib]`).

---

## Fichiers

| Fichier | Rôle |
|---|---|
| Create `src/acp/favorites.rs` | Décision pure + tests |
| Modify `src/acp/mod.rs` | `mod favorites`, export, `executer_job` |
| Modify `src/acp/contract.rs` | Cap, `Commande`, parse, tests |
| Modify `src/acp/pipe.rs` | Nom de cap pour l’audit |
| Modify `src/app_profils.rs` | `basculer_favoris` retourne `DecisionFavoris` + tests fixture |
| Modify `docs/specs/2026-09-10-acp-poc-invariants.md` | Cap MVP admise au contrat |

Ne pas toucher : UI Favoris, tray (`basculer_favoris` déjà appelé ; résultat ignoré), `refresh` / persist / COM / mpv, DACL, timeouts, projection (`source.kind` déjà là), plafond 800 CI, `profile.set_active`.

---

### Task 1: Décision pure

**Files:**
- Create: `src/acp/favorites.rs`
- Modify: `src/acp/mod.rs` (`mod favorites;` + `pub(crate) use`)

- [ ] **Step 1: Créer `src/acp/favorites.rs` avec tests + `todo!()`**

```rust
//! Decision de `source.set_favorites_mode` : cas d'usage unique, pas d'I/O ACP.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionFavoris {
    Appliquer { enabled: bool },
    DejaDansLEtat,
}

pub(crate) fn decider_set_favorites_mode(actuel: bool, enabled: bool) -> DecisionFavoris {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deja_si_meme_valeur() {
        assert_eq!(
            decider_set_favorites_mode(false, false),
            DecisionFavoris::DejaDansLEtat
        );
        assert_eq!(
            decider_set_favorites_mode(true, true),
            DecisionFavoris::DejaDansLEtat
        );
    }

    #[test]
    fn appliquer_si_autre_valeur() {
        assert_eq!(
            decider_set_favorites_mode(false, true),
            DecisionFavoris::Appliquer { enabled: true }
        );
        assert_eq!(
            decider_set_favorites_mode(true, false),
            DecisionFavoris::Appliquer { enabled: false }
        );
    }
}
```

Dans `src/acp/mod.rs`, après `mod enabled;` :

```rust
mod favorites;
```

Après `pub(crate) use enabled::{decider_set_enabled, DecisionBascule};` :

```rust
pub(crate) use favorites::{decider_set_favorites_mode, DecisionFavoris};
```

- [ ] **Step 2: Lancer les tests, constater l’échec**

Run: `cargo test --locked acp::favorites::tests -- --nocapture`

Expected: FAIL (`todo!` panic).

- [ ] **Step 3: Implémenter**

Remplacer `todo!()` par :

```rust
pub(crate) fn decider_set_favorites_mode(actuel: bool, enabled: bool) -> DecisionFavoris {
    if actuel == enabled {
        DecisionFavoris::DejaDansLEtat
    } else {
        DecisionFavoris::Appliquer { enabled }
    }
}
```

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked acp::favorites::tests`

Expected: PASS (2 tests).

- [ ] **Step 5: Commit**

```bash
git add src/acp/favorites.rs src/acp/mod.rs
git commit -m "feat(acp): décider source.set_favorites_mode (no-op)"
```

---

### Task 2: Contrat JSON

**Files:**
- Modify: `src/acp/contract.rs`
- Modify: `src/acp/pipe.rs` (match exhaustif)
- Modify: `src/acp/mod.rs` (`executer_job` bras temporaire)

- [ ] **Step 1: Ajouter les tests de parse** dans `mod tests` de `src/acp/contract.rs` (après `enabled_entier_est_invalide`) :

```rust
    #[test]
    fn set_favorites_mode_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"f1","capability":"source.set_favorites_mode","params":{"enabled":true}}"#;
        let q = parser_requete(ligne).expect("favorites");
        assert_eq!(q.commande, Commande::SetFavoritesMode { enabled: true });
    }

    #[test]
    fn favorites_enabled_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"source.set_favorites_mode","params":{"enabled":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }
```

- [ ] **Step 2: Compiler / tester — échec**

Run: `cargo test --locked acp::contract::tests::set_favorites_mode_true_est_accepte`

Expected: FAIL (variant `SetFavoritesMode` inexistant).

- [ ] **Step 3: Implémenter le parse**

Ajouter sous `CAP_SET_ENABLED` :

```rust
pub(crate) const CAP_SET_FAVORITES_MODE: &str = "source.set_favorites_mode";
```

Étendre l’enum :

```rust
pub(crate) enum Commande {
    StateGet,
    SetPaused { paused: bool },
    SetEnabled { enabled: bool },
    SetFavoritesMode { enabled: bool },
}
```

Dans `parser_objet`, bras `match capability` :

```rust
        CAP_SET_ENABLED => Commande::SetEnabled {
            enabled: extraire_bool(params, "enabled")?,
        },
        CAP_SET_FAVORITES_MODE => Commande::SetFavoritesMode {
            enabled: extraire_bool(params, "enabled")?,
        },
```

Réutiliser `extraire_bool` (déjà générique). Ne pas ajouter d’autre extracteur.

`pipe.rs` et `mod.rs` ne compilent plus (match non exhaustif). Bras **temporaires** :

Dans `src/acp/pipe.rs` (match `cap`) :

```rust
        Commande::StateGet => "vitral.state.get",
        Commande::SetPaused { .. } => "rotation.set_paused",
        Commande::SetEnabled { .. } => "rotation.set_enabled",
        Commande::SetFavoritesMode { .. } => "source.set_favorites_mode",
```

Dans `src/acp/mod.rs` `executer_job`, **temporairement** (remplacé Task 4) :

```rust
        Commande::SetFavoritesMode { .. } => encoder_erreur(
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
git commit -m "feat(acp): parser source.set_favorites_mode"
```

---

### Task 3: `basculer_favoris` retourne `DecisionFavoris`

**Files:**
- Modify: `src/app_profils.rs`

- [ ] **Step 1: Ajouter les tests** à la fin de `src/app_profils.rs` :

```rust
#[cfg(test)]
mod tests_favoris_acp {
    use super::*;
    use crate::acp::DecisionFavoris;
    use crate::app_update::tests_support::fixture_test;

    #[test]
    fn appliquer_pose_favoris_actif() {
        let mut app = fixture_test();
        assert!(!app.config.favoris_actif);
        assert_eq!(
            app.basculer_favoris(true),
            DecisionFavoris::Appliquer { enabled: true }
        );
        assert!(app.config.favoris_actif);
        assert_eq!(
            app.basculer_favoris(true),
            DecisionFavoris::DejaDansLEtat
        );
        assert!(app.config.favoris_actif);
    }

    #[test]
    fn deja_si_meme_valeur_ne_mute_pas() {
        let mut app = fixture_test();
        assert_eq!(
            app.basculer_favoris(false),
            DecisionFavoris::DejaDansLEtat
        );
        assert!(!app.config.favoris_actif);
    }
}
```

Les appels UI/tray `app.basculer_favoris(actif);` restent valides (résultat ignoré). Ne pas les modifier.

- [ ] **Step 2: Compiler — échec**

Run: `cargo test --locked tests_favoris_acp -- --nocapture`

Expected: FAIL (type de retour `()`).

- [ ] **Step 3: Implémenter**

Remplacer `basculer_favoris` par :

```rust
    pub(crate) fn basculer_favoris(&mut self, actif: bool) -> crate::acp::DecisionFavoris {
        use crate::acp::DecisionFavoris;
        match crate::acp::decider_set_favorites_mode(self.config.favoris_actif, actif) {
            DecisionFavoris::DejaDansLEtat => DecisionFavoris::DejaDansLEtat,
            DecisionFavoris::Appliquer { enabled } => {
                let cle_avant = historique::cle_courante(
                    &self.config.profil_actif,
                    self.config.favoris_actif,
                );
                self.config.favoris_actif = enabled;
                self.media.folder_images.clear();
                self.persist();
                self.changer_source_historique(cle_avant);
                self.media.folder_infos_dirty = true;
                self.refresh();
                DecisionFavoris::Appliquer { enabled }
            }
        }
    }
```

Ordre historique / persist / `refresh` **inchangé**. Pas de COM/mpv ici. Pas de test de grâce rotation.

- [ ] **Step 4: Tests**

Run: `cargo test --locked tests_favoris_acp`

Expected: PASS (2 tests). `fixture_test` écrit config/state dans `%TEMP%` (chemins uniques) ; `persist`/`refresh` du cas d’usage sont voulus.

- [ ] **Step 5: Commit**

```bash
git add src/app_profils.rs
git commit -m "feat(app): basculer_favoris retourne DecisionFavoris"
```

---

### Task 4: Dispatcher `executer_job`

**Files:**
- Modify: `src/acp/mod.rs`

- [ ] **Step 1: Remplacer le bras temporaire** `SetFavoritesMode` dans `executer_job` par :

```rust
        Commande::SetFavoritesMode { enabled } => match app.basculer_favoris(enabled) {
            DecisionFavoris::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionFavoris::Appliquer { .. } => {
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

`DecisionFavoris` est déjà réexporté depuis ce module. Pas de bras `Occupe`. Pas d’appel `refresh`/`persist` dans `acp/`.

- [ ] **Step 2: Filet ciblé**

Run: `cargo test --locked acp::`

Expected: PASS (favorites + contract + enabled + pause existants).

- [ ] **Step 3: Commit**

```bash
git add src/acp/mod.rs
git commit -m "feat(acp): dispatcher source.set_favorites_mode sur le thread UI"
```

---

### Task 5: Invariants + filet

**Files:**
- Modify: `docs/specs/2026-09-10-acp-poc-invariants.md`

- [ ] **Step 1: Doc**

Section 4.1 : ajouter une ligne :

| Capability | Rôle | Notes |
|---|---|---|
| `source.set_favorites_mode` | `enabled: true \| false` | Même effet que Favoris UI/tray : `App::basculer_favoris` ; no-op `already_in_desired_state` ; persist/`refresh` dans le cas d’usage, jamais depuis `acp/` |

Section 4.3 : retirer « mode Favoris (MVP possible) ». Garder « favoris membership (chemins) » et « profils » (`profile.set_active` = lot suivant).

Section 7 : `capability` inclut `source.set_favorites_mode` ; `params` : `{ "enabled": bool }`. Ligne succès : pause / enabled / favorites = `{ "status": "applied" \| "already_in_desired_state" }`.

Section 12 MVP : noter `source.set_favorites_mode` comme livré (cas d’usage unique, I/O hors `acp/`).

Section 14 : ajouter une ligne `source.set_favorites_mode` — rouvert 2026-09-11 : no-op = déjà dans l’état ; pas de `busy` métier ; persist/`refresh` dans `basculer_favoris`. Recette concurrence toujours à faire.

- [ ] **Step 2: Filet**

Run:

```
cargo fmt
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Expected: clippy clean, tests verts. **Pas** `cargo test --lib`.

- [ ] **Step 3: Commit**

```bash
git add docs/specs/2026-09-10-acp-poc-invariants.md
git commit -m "docs: admettre source.set_favorites_mode au contrat ACP MVP"
```

Ne pas committer d’autres fichiers dirty (prompts, règles, spec `set_enabled`) s’ils n’appartiennent pas à ce lot.

---

## Recette pipe (après Task 5) — agent, pas clics

Relancer **cette** branche : tuer `vitral.exe`, `cargo build --release --locked` → uniquement `<session>\target\release\vitral.exe`. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`. Mode profil :

```json
{"protocol_version":1,"request_id":"f1","capability":"source.set_favorites_mode","params":{"enabled":true}}
```

Attendu : `applied`, `vitral.state.get` → `source.kind` = `favorites`. Second `true` : `already_in_desired_state`. `enabled: false` : `applied`, `source.kind` = `profile`.

Pas de checklist clics. Recette concurrence humain+IA : plus tard.
