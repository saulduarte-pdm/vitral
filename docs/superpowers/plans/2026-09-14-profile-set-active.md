# profile.set_active Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Exposer `profile.set_active` avec le même effet que le sélecteur de profil UI / tray, via `App::basculer_profil` unique, sans I/O dans `src/acp/`.

**Architecture:** Décision pure `decider_set_active` (trois issues : `Appliquer`, `DejaDansLEtat`, `Inconnu` ; pas d’`Occupe`). `basculer_profil` retourne `DecisionProfil` et garde `profil::basculer` + persist + historique + `refresh()` sur le thread UI. `executer_job` mappe succès vers `encoder_pause` et `Inconnu` vers `invalid_parameters`. Timeouts POC inchangés.

**Tech Stack:** Rust, named pipe ACP (`src/acp/`), thread UI egui, pas de nouvelle crate.

**Spec:** `docs/superpowers/specs/2026-09-14-profile-set-active-design.md`

**Branche:** `feat/acp-profile-set-active` depuis `origin/main` **après** merge de la PR #17 (`source.set_favorites_mode`). Pas de commit sur `main`. Ne pas empiler sur `feat/acp-source-set-favorites-mode`.

**Tests:** `cargo test --locked <filtre>` uniquement. **Interdit :** `cargo test --lib` (crate binaire, pas de `[lib]`).

---

## Prérequis (avant Task 1)

- [ ] PR #17 mergée dans `origin/main`.
- [ ] `git fetch origin main && git switch -c feat/acp-profile-set-active origin/main`
- [ ] Spec + ce plan présents sur la branche (les copier depuis le worktree local s’ils n’étaient pas commités : `docs/superpowers/specs/2026-09-14-profile-set-active-design.md`, `docs/superpowers/plans/2026-09-14-profile-set-active.md`). Premier commit de branche autorisé : `docs: spec et plan profile.set_active`.
- [ ] Graft avant grep. Plafond 800 CI : ne pas « réparer ». Recette concurrence : plus tard.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| Create `src/acp/profile.rs` | Décision pure + tests |
| Modify `src/acp/mod.rs` | `mod profile`, export, `executer_job` |
| Modify `src/acp/contract.rs` | Cap, `Commande`, `extraire_chaine`, parse, tests |
| Modify `src/acp/pipe.rs` | Nom de cap pour l’audit |
| Modify `src/app_profils.rs` | `basculer_profil` retourne `DecisionProfil` + tests fixture |
| Modify `docs/specs/2026-09-10-acp-poc-invariants.md` | Cap MVP admise au contrat |

Ne pas toucher : UI profils / tray (appels `basculer_profil` inchangés ; résultat ignoré), `profil::basculer`, `refresh` / persist / COM / mpv, DACL, timeouts, projection (`source.profile_name` déjà là), plafond 800 CI, `rotation.set_stop`, advance/previous.

---

### Task 1: Décision pure

**Files:**
- Create: `src/acp/profile.rs`
- Modify: `src/acp/mod.rs` (`mod profile;` + `pub(crate) use`)

- [ ] **Step 1: Créer `src/acp/profile.rs` avec tests + `todo!()`**

```rust
//! Decision de `profile.set_active` : cas d'usage unique, pas d'I/O ACP.

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DecisionProfil {
    Appliquer { name: String },
    DejaDansLEtat,
    Inconnu,
}

pub(crate) fn decider_set_active(
    profil_actif: &str,
    favoris_actif: bool,
    name: &str,
    connu: bool,
) -> DecisionProfil {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inconnu_si_pas_dans_la_liste() {
        assert_eq!(
            decider_set_active("Travail", false, "Inexistant", false),
            DecisionProfil::Inconnu
        );
        assert_eq!(
            decider_set_active("Travail", true, "Inexistant", false),
            DecisionProfil::Inconnu
        );
    }

    #[test]
    fn deja_si_meme_nom_hors_favoris() {
        assert_eq!(
            decider_set_active("Travail", false, "Travail", true),
            DecisionProfil::DejaDansLEtat
        );
    }

    #[test]
    fn appliquer_si_meme_nom_en_favoris() {
        assert_eq!(
            decider_set_active("Travail", true, "Travail", true),
            DecisionProfil::Appliquer {
                name: "Travail".to_owned()
            }
        );
    }

    #[test]
    fn appliquer_si_autre_nom_connu() {
        assert_eq!(
            decider_set_active("Travail", false, "Detente", true),
            DecisionProfil::Appliquer {
                name: "Detente".to_owned()
            }
        );
        assert_eq!(
            decider_set_active("Travail", true, "Detente", true),
            DecisionProfil::Appliquer {
                name: "Detente".to_owned()
            }
        );
    }
}
```

Dans `src/acp/mod.rs`, après `mod favorites;` :

```rust
mod profile;
```

Après `pub(crate) use favorites::{decider_set_favorites_mode, DecisionFavoris};` :

```rust
pub(crate) use profile::{decider_set_active, DecisionProfil};
```

- [ ] **Step 2: Lancer les tests, constater l’échec**

Run: `cargo test --locked acp::profile::tests -- --nocapture`

Expected: FAIL (`todo!` panic).

- [ ] **Step 3: Implémenter**

Remplacer `todo!()` par :

```rust
pub(crate) fn decider_set_active(
    profil_actif: &str,
    favoris_actif: bool,
    name: &str,
    connu: bool,
) -> DecisionProfil {
    if !connu {
        return DecisionProfil::Inconnu;
    }
    if name == profil_actif && !favoris_actif {
        DecisionProfil::DejaDansLEtat
    } else {
        DecisionProfil::Appliquer {
            name: name.to_owned(),
        }
    }
}
```

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked acp::profile::tests`

Expected: PASS (4 tests).

- [ ] **Step 5: Commit**

```bash
git add src/acp/profile.rs src/acp/mod.rs
git commit -m "feat(acp): décider profile.set_active (no-op et inconnu)"
```

---

### Task 2: Contrat JSON

**Files:**
- Modify: `src/acp/contract.rs`
- Modify: `src/acp/pipe.rs` (match exhaustif)
- Modify: `src/acp/mod.rs` (`executer_job` bras temporaire)

- [ ] **Step 1: Ajouter les tests de parse** dans `mod tests` de `src/acp/contract.rs` (après `favorites_enabled_entier_est_invalide`) :

```rust
    #[test]
    fn set_active_nom_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"p1","capability":"profile.set_active","params":{"name":"Travail"}}"#;
        let q = parser_requete(ligne).expect("profile");
        assert_eq!(
            q.commande,
            Commande::SetActive {
                name: "Travail".to_owned()
            }
        );
    }

    #[test]
    fn set_active_name_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"profile.set_active","params":{"name":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn set_active_cle_extra_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"profile.set_active","params":{"name":"Travail","x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }
```

- [ ] **Step 2: Compiler / tester — échec**

Run: `cargo test --locked acp::contract::tests::set_active_nom_est_accepte`

Expected: FAIL (variant `SetActive` inexistant).

- [ ] **Step 3: Implémenter le parse**

Ajouter sous `CAP_SET_FAVORITES_MODE` :

```rust
pub(crate) const CAP_SET_ACTIVE: &str = "profile.set_active";
```

Étendre l’enum :

```rust
pub(crate) enum Commande {
    StateGet,
    SetPaused { paused: bool },
    SetEnabled { enabled: bool },
    SetFavoritesMode { enabled: bool },
    SetActive { name: String },
}
```

Dans `parser_objet`, bras `match capability` :

```rust
        CAP_SET_FAVORITES_MODE => Commande::SetFavoritesMode {
            enabled: extraire_bool(params, "enabled")?,
        },
        CAP_SET_ACTIVE => Commande::SetActive {
            name: extraire_chaine(params, "name")?,
        },
```

Ajouter **après** `extraire_bool` :

```rust
fn extraire_chaine(params: &Value, cle: &str) -> Result<String, CodeErreur> {
    let Value::Object(m) = params else {
        return Err(CodeErreur::InvalidParameters);
    };
    if m.len() != 1 {
        return Err(CodeErreur::InvalidParameters);
    }
    match m.get(cle) {
        Some(Value::String(v)) => Ok(v.clone()),
        _ => Err(CodeErreur::InvalidParameters),
    }
}
```

`pipe.rs` et `mod.rs` ne compilent plus (match non exhaustif). Bras **temporaires** :

Dans `src/acp/pipe.rs` (match `cap`) :

```rust
        Commande::StateGet => "vitral.state.get",
        Commande::SetPaused { .. } => "rotation.set_paused",
        Commande::SetEnabled { .. } => "rotation.set_enabled",
        Commande::SetFavoritesMode { .. } => "source.set_favorites_mode",
        Commande::SetActive { .. } => "profile.set_active",
```

Dans `src/acp/mod.rs` `executer_job`, **temporairement** (remplacé Task 4) :

```rust
        Commande::SetActive { .. } => encoder_erreur(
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
git commit -m "feat(acp): parser profile.set_active"
```

---

### Task 3: `basculer_profil` retourne `DecisionProfil`

**Files:**
- Modify: `src/app_profils.rs`

Les appels UI/tray `app.basculer_profil(&nom);` restent valides (résultat ignoré). Ne pas les modifier.

- [ ] **Step 1: Ajouter les tests** à la fin de `src/app_profils.rs` (après `tests_favoris_acp`) :

```rust
#[cfg(test)]
mod tests_profil_acp {
    use crate::acp::DecisionProfil;
    use crate::app_update::tests_support::fixture_test;
    use crate::profil::Profil;

    fn installer_deux_profils(app: &mut crate::App) {
        app.config.profils = vec![
            Profil {
                nom: "Travail".to_owned(),
                folders: vec![],
            },
            Profil {
                nom: "Detente".to_owned(),
                folders: vec![],
            },
        ];
        app.config.profil_actif = "Travail".to_owned();
        app.config.favoris_actif = false;
    }

    #[test]
    fn deja_si_meme_profil_hors_favoris() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        assert_eq!(
            app.basculer_profil("Travail"),
            DecisionProfil::DejaDansLEtat
        );
        assert_eq!(app.config.profil_actif, "Travail");
        assert!(!app.config.favoris_actif);
    }

    #[test]
    fn appliquer_si_meme_nom_en_favoris() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        let _ = app.basculer_favoris(true);
        assert!(app.config.favoris_actif);
        assert_eq!(
            app.basculer_profil("Travail"),
            DecisionProfil::Appliquer {
                name: "Travail".to_owned()
            }
        );
        assert_eq!(app.config.profil_actif, "Travail");
        assert!(!app.config.favoris_actif);
    }

    #[test]
    fn appliquer_change_profil() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        assert_eq!(
            app.basculer_profil("Detente"),
            DecisionProfil::Appliquer {
                name: "Detente".to_owned()
            }
        );
        assert_eq!(app.config.profil_actif, "Detente");
        assert!(!app.config.favoris_actif);
    }

    #[test]
    fn inconnu_ne_mute_pas() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        assert_eq!(app.basculer_profil("Inexistant"), DecisionProfil::Inconnu);
        assert_eq!(app.config.profil_actif, "Travail");
        assert!(!app.config.favoris_actif);
    }
}
```

- [ ] **Step 2: Compiler — échec**

Run: `cargo test --locked tests_profil_acp -- --nocapture`

Expected: FAIL (type de retour `()`).

- [ ] **Step 3: Implémenter**

Remplacer `basculer_profil` par :

```rust
    pub(crate) fn basculer_profil(&mut self, nom: &str) -> crate::acp::DecisionProfil {
        use crate::acp::DecisionProfil;
        let connu = self.config.profils.iter().any(|p| p.nom == nom);
        match crate::acp::decider_set_active(
            &self.config.profil_actif,
            self.config.favoris_actif,
            nom,
            connu,
        ) {
            DecisionProfil::DejaDansLEtat => DecisionProfil::DejaDansLEtat,
            DecisionProfil::Inconnu => DecisionProfil::Inconnu,
            DecisionProfil::Appliquer { name } => {
                let cle_avant = historique::cle_courante(
                    &self.config.profil_actif,
                    self.config.favoris_actif,
                );
                if profil::basculer(&mut self.config, &name).is_ok() {
                    self.config.favoris_actif = false;
                    self.media.folder_images.clear();
                    self.profils_state.profil_nom_input = self.config.profil_actif.clone();
                    self.persist();
                    self.changer_source_historique(cle_avant);
                    self.media.folder_infos_dirty = true;
                    self.refresh();
                }
                DecisionProfil::Appliquer { name }
            }
        }
    }
```

Ordre historique / `profil::basculer` / reset Favoris / persist / `refresh` **inchangé**. Ne pas ajouter de no-op dans `src/profil.rs`. Pas de COM/mpv ici.

- [ ] **Step 4: Tests**

Run: `cargo test --locked tests_profil_acp`

Expected: PASS (4 tests). `fixture_test` écrit config/state dans `%TEMP%` ; `persist`/`refresh` du cas d’usage sont voulus.

- [ ] **Step 5: Commit**

```bash
git add src/app_profils.rs
git commit -m "feat(app): basculer_profil retourne DecisionProfil"
```

---

### Task 4: Dispatcher `executer_job`

**Files:**
- Modify: `src/acp/mod.rs`

- [ ] **Step 1: Remplacer le bras temporaire** `SetActive` dans `executer_job` par :

```rust
        Commande::SetActive { ref name } => match app.basculer_profil(name) {
            DecisionProfil::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionProfil::Inconnu => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::InvalidParameters,
            ),
            DecisionProfil::Appliquer { .. } => {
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

`DecisionProfil` est déjà réexporté depuis ce module. Pas de bras `Occupe`. Pas d’appel `refresh`/`persist` dans `acp/`. `InvalidParameters` n’est pas `retryable`.

- [ ] **Step 2: Filet ciblé**

Run: `cargo test --locked acp::`

Expected: PASS (profile + contract + favorites + enabled + pause existants).

- [ ] **Step 3: Commit**

```bash
git add src/acp/mod.rs
git commit -m "feat(acp): dispatcher profile.set_active sur le thread UI"
```

---

### Task 5: Invariants + filet

**Files:**
- Modify: `docs/specs/2026-09-10-acp-poc-invariants.md`

- [ ] **Step 1: Doc**

Section 4.1 : ajouter une ligne :

| Capability | Rôle | Notes |
|---|---|---|
| `profile.set_active` | `name: string` | Même effet que le sélecteur profil UI/tray : `App::basculer_profil` ; no-op `already_in_desired_state` seulement hors Favoris ; nom inconnu `invalid_parameters` ; persist/`refresh` dans le cas d’usage, jamais depuis `acp/` |

Section 4.3 : retirer « profils ». Garder « favoris membership (chemins) ». Le texte devient :

`rotation.advance` / précédent, NOIR, favoris membership (chemins), ban, seek mpv, shell (`shellops`), dossiers, config brute, startup Run, update, foreground fenêtre (focus DAW).

Section 7 : `capability` inclut `profile.set_active` ; `params` : `set_active` : `{ "name": string }`. Ligne succès : pause / enabled / favorites / set_active = `{ "status": "applied" \| "already_in_desired_state" }`.

Section 12 MVP : noter `profile.set_active` comme livré (cas d’usage unique `basculer_profil`, no-op hors Favoris, I/O hors `acp/`).

Section 14 : ajouter une ligne `profile.set_active` — rouvert 2026-09-14 : no-op = même nom **et** pas Favoris ; nom inconnu = `invalid_parameters` ; pas de `busy` métier ; persist/`refresh` dans `basculer_profil`. Recette concurrence close 2026-09-21.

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
git commit -m "docs: admettre profile.set_active au contrat ACP MVP"
```

Ne pas committer d’autres fichiers dirty (prompts, règles) s’ils n’appartiennent pas à ce lot.

---

## Recette pipe (après Task 5) — agent, pas clics

Relancer **cette** branche : tuer `vitral.exe`, `unset CARGO_TARGET_DIR`, `cargo build --release --locked` → uniquement `<session>\target\release\vitral.exe`. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`.

Deux profils connus A et B (noms réels de la machine). Départ : A actif, pas Favoris.

```json
{"protocol_version":1,"request_id":"p0","capability":"profile.set_active","params":{"name":"<A>"}}
```

Attendu : `already_in_desired_state`. Puis Favoris `enabled: true` → `applied`. Puis `profile.set_active` `{name: A}` → `applied`, `source.kind` = `profile`. Puis `{name: B}` → `applied`, `profile_name` B. Puis `{name: "Inexistant"}` → `invalid_parameters`.

Pas de checklist clics. Recette concurrence humain+IA : plus tard.
