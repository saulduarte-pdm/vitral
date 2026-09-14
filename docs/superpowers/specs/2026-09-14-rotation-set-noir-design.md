# Design : `rotation.set_stop`

Date : 2026-09-14. Décisions validées en session (gate `!running` **A**, branchement **A**).

Antécédents : [`docs/specs/2026-09-10-acp-poc-invariants.md`](../../specs/2026-09-10-acp-poc-invariants.md). Patron bool + `precondition_failed` : `src/acp/pause.rs` / `App::set_pause`. Patron extraire-depuis-toggle : [`2026-09-11-rotation-set-enabled-design.md`](2026-09-11-rotation-set-enabled-design.md). Lots 1–2 : PR #17 (Favoris) et PR #18 (`profile.set_active`). Branche d’impl : `feat/acp-rotation-set-noir` depuis `origin/main` **après** merge de #18. Pas de commit sur `main`. Ignore « empiler » : les lots ACP partent chacun de `main`.

## Objectif

Un client ACP local peut **poser le STOP** (`enabled: bool`) avec le **même effet observable** que le bouton UI STOP (`ecran_noir`, pause couplée, couverture COM réversible, `running` inchangé), sans que le worker pipe fasse de COM, mpv, persist, scan ou `apply_next`.

## Décisions validées

| Question | Décision |
|---|---|
| Rotation arrêtée (`!running`) | **A** — `precondition_failed`, `retryable: false`, que `enabled` soit `true` ou `false`. Aucune mutation, pas de bump. Même gate que `rotation.set_paused` (`DecisionPause::RotationArretee`). |
| Branchement | **A** — Extraire `App::set_stop(enabled) -> DecisionStop`. `action_stop` devient `set_stop(!ecran_noir)` et ignore la décision. UI / tray / tests toggle inchangés en geste. Pas de COM depuis `acp/`. |
| Déjà dans l’état | `already_in_desired_state` si `running` et `ecran_noir == enabled`. Pas de travail, pas de bump. |
| Pendant pending / grâce rotation | Appliquer tout de suite. Pas de `busy` métier STOP (ne pas coupler au lot `set_enabled`). |
| Quand répondre | Dès que `set_stop` a fini (COM + pause armés, ou no-op / précondition). Timeouts POC inchangés (file UI 1 s, mur 3 s). |
| Forme code | `src/acp/stop.rs` + `extraire_bool` (`enabled`) + `encoder_pause` pour le JSON `status` succès. |
| Projection | **Ne pas** ajouter `ecran_noir` à `RotationProj` dans ce lot. Preuve ACP : `rotation.paused` (couplage existant) + tests fixture sur `ecran_noir`. |

## Preuve dépôt (pourquoi ce n’est pas un toggle ACP)

`action_stop` (`src/app_update/mod.rs`) est un **toggle** :

- `!running` → return immédiat (test `noir_ignore_si_rotation_arretee`) ;
- si `ecran_noir` : `false`, `restaurer_apres_noir()`, `basculer_pause()` si `pause_reste` ;
- sinon : `true`, `basculer_pause()` si pas déjà en pause, `couvrir_ecrans_noir_reversible()` ;
- `running` ne change pas.

Sans extraire un `set_stop(bool)`, un retry ACP = deux pas (allume puis éteint). Sans le gate `!running` en erreur, l’agent croirait `already` / `applied` alors que l’UI ignore le bouton.

`executer_bascule` remet `ecran_noir = false` à chaque Demarrer/Arrêter. À l’arrêt, le STOP n’est donc pas un état résiduel à « éteindre » via ACP.

Le gel COM **reste** dans le cas d’usage (thread UI), comme `refresh` pour Favoris. `acp/` et `executer_job` n’appellent ni `couvrir_ecrans_noir_reversible`, ni `restaurer_apres_noir`, ni `basculer_pause` / `set_pause` **en direct** : seulement `App::set_stop`.

Recette concurrence humain + IA : plus tard (`.cursor/rules/acp-recettes.mdc`).

## Cas d’usage

`App::set_stop(enabled: bool) -> DecisionStop`

```text
DecisionStop = Appliquer { enabled } | DejaDansLEtat | RotationArretee
```

Décision pure `decider_set_stop(running, ecran_noir, enabled)` :

| `running` | `ecran_noir == enabled` | Résultat |
|---|---|---|
| non | — | `RotationArretee` |
| oui | oui | `DejaDansLEtat` |
| oui | non | `Appliquer { enabled }` |

Pas d’`Occupe`. Pending / grâce rotation ignorés.

Conséquences :

- Rotation arrêtée : aucune COM, aucune pause, **ne pas** appeler le corps actuel d’`action_stop`.
- Même valeur, rotation en cours : no-op, **ne pas** re-couvrir / re-restaurer.
- Valeur opposée, rotation en cours : `Appliquer` (y compris pendant une bascule Demarrer/Arrêter pending — comme le clic STOP aujourd’hui s’il est `running`).

Sur `Appliquer { true }` : `ecran_noir = true` ; si `pause_reste` est `None`, `basculer_pause()` ; `couvrir_ecrans_noir_reversible()` ; log `noir=true`.

Sur `Appliquer { false }` : `ecran_noir = false` ; `restaurer_apres_noir()` ; si `pause_reste` est `Some`, `basculer_pause()` ; log `noir=false`.

Sur `RotationArretee` et `DejaDansLEtat` : return immédiat.

`action_stop(app)` :

```text
let _ = app.set_stop(!app.rotation.ecran_noir);
```

UI (`compact.rs`) et tests `tests_noir` restent sur `action_stop` (geste toggle). Ils ignorent `DecisionStop`.

`acp/` : parse + `executer_job` + encode. **Zéro** I/O.

## Contrat ACP

Capability `rotation.set_stop`, scope `control` (DACL+session déjà `read`+`control`).

Requête : `{ "protocol_version": 1, "request_id": "…", "capability": "rotation.set_stop", "params": { "enabled": true | false } }`

Champs extra / `enabled` non bool → `invalid_parameters` (même `extraire_bool` que pause / enabled / Favoris).

| Situation | `ok` | Corps | Révision |
|---|---|---|---|
| `Appliquer` | true | `result.status`: `applied` | bump (`rotation.paused` change en général) |
| `DejaDansLEtat` | true | `result.status`: `already_in_desired_state` | pas de bump |
| `RotationArretee` | false | `error.code`: `precondition_failed`, `retryable`: false | pas de bump |
| File pleine | false | `error.code`: `busy`, `retryable`: true | pas de bump |
| Extinction | false | `unavailable` | — |

Pas de `busy` métier STOP. Réponse succès : réutiliser `encoder_pause`. `RotationArretee` : `encoder_erreur` + `CodeErreur::PreconditionFailed` (déjà câblé pour `set_paused`).

Un `state.get` juste après `applied` voit `rotation.enabled` toujours vrai et `rotation.paused` selon le couplage pause (STOP allumé ⇒ pause si elle n’y était pas ; STOP éteint ⇒ reprise si `pause_reste`). Pas de champ `ecran_noir` dans ce lot.

Pas d’`expected_state_revision`. Une requête par connexion. Timeouts POC inchangés.

File FIFO 8 inchangée : lectures et mutations, y compris `set_stop`. Plein → `busy`.

Admettre la capability dans le contrat enveloppe (`invariants.md` §4 / §7) **dans ce lot**. Retirer « NOIR » de la liste hors-MVP §4.3. Ne pas « réparer » le plafond 800 lignes CI.

## Hors périmètre

- `rotation.advance` / précédent.
- Exposer `ecran_noir` (ou un `kind` STOP) dans la projection ACP.
- Worker COM/mpv, extraire la couverture écrans hors du thread UI.
- HTTP, token, connexions persistantes.
- Recette concurrence agent + clics humains.
- Plafond 800 (`compact.rs` / `etendu.rs` / `main.rs`).

## Tests

- Décision pure : les trois lignes du tableau (`!running` true et false → `RotationArretee` ; déjà égal → `DejaDansLEtat` ; opposé → `Appliquer`).
- Fixture `App` : `set_stop(true)` pose `ecran_noir` et pause ; `set_stop(true)` ensuite no-op ; `set_stop(false)` pose `ecran_noir == false` ; `!running` → `RotationArretee` sans mute. `tests_noir` existants sur `action_stop` restent verts (toggle).
- Contrat JSON : parse `enabled` ; cap inconnue inchangée (`rotation.advance`) ; extra / non bool → `invalid_parameters`.
- Pas de nouveau test DACL. Filet : `cargo test --locked` (**jamais** `cargo test --lib`), `clippy --all-targets --locked -- -D warnings`.

## Recette (agent sur le pipe)

C’est **l’agent** qui envoie le JSON, pas l’humain qui clique. Relancer **cette** branche : tuer `vitral.exe`, `unset CARGO_TARGET_DIR`, `cargo build --release --locked` → uniquement `<session>\target\release\vitral.exe`. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`.

Départ : rotation **arrêtée**.

1. `rotation.set_stop` `{ "enabled": true }` → `precondition_failed`.
2. `rotation.set_stop` `{ "enabled": false }` → `precondition_failed`.
3. `rotation.set_enabled` `{ "enabled": true }` → `applied` (attendre `rotation.enabled` vrai ; pas d’exigence sur la fin du scan).
4. `rotation.set_stop` `{ "enabled": true }` → `applied` ; `state.get` : `paused` vrai.
5. Même `enabled: true` → `already_in_desired_state`.
6. `enabled: false` → `applied` ; `paused` faux (si on n’était pas en pause avant le STOP).
7. Remettre `rotation.set_enabled` `{ "enabled": false }` pour quitter la recette.

Pas de checklist clics.

## Recette concurrence (futur, pas faite)

Même fenêtre de temps : agent ACP **et** clics humains (STOP, pause, Demarrer/Arrêter, et d’autres). Voir `.cursor/rules/acp-recettes.mdc`.
