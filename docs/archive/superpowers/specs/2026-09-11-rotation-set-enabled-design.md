# Design : `rotation.set_enabled`

Date : 2026-09-11. Décisions validées en session (approche **1**, réponses **A**).

Antécédents : [`docs/specs/2026-09-10-acp-poc-invariants.md`](../../../specs/2026-09-10-acp-poc-invariants.md) (POC : cap interdite). Branche de spec : `feat/acp-rotation-set-enabled`, empilée sur `feat/acp-poc` (PR #11), pas de commit sur cette PR.

## Objectif

Un client ACP local peut **démarrer ou arrêter** le cycle de rotation avec le **même effet observable** que le bouton Demarrer/Arrêter (fonds, timer, noir, kill vidéo), sans que le worker pipe fasse de COM, mpv ou `apply_next`.

## Décisions validées

| Question | Décision |
|---|---|
| Effet | **A** — Identique au bouton, pas un booléen `running` orphelin, pas d’attente d’un worker COM/mpv. |
| Quand répondre | **A** — Dès que le thread UI a posé `running` et `pending_bascule`, comme le clic. Timeouts POC inchangés (file UI 1 s, mur 3 s). |
| Déjà dans l’état | **A** — `already_in_desired_state`, pas de travail, pas de bump de révision. |
| Pendant pending / grâce | **A** — L’**autre** valeur → `busy`. Même inertie que `bascule_disponible`. |
| Branchement | **1** — Cas d’usage unique `App::set_rotation_enabled(bool)`. Bouton, tray, ACP. Pas de duplication dans `traiter_file` seul. Pas de worker COM/mpv dans ce lot. |
| Autoplay | **Non refondu.** Premier `update` : `running = true` + `executer_bascule(true)` inchangés. |

## Preuve dépôt (pourquoi ce n’est pas un no-op naïf)

Le clic (`src/ui_bas/compact.rs`) inverse `running` **tout de suite**, pose `pending_bascule = Some(running)`, `pending_frames = 0`. Le tray fait de même (`src/app_update/tray.rs`).

À la frame suivante, `executer_etape` (`src/app_update/bascule.rs`) appelle `executer_bascule` **sur le thread UI** :

- Demarrer : `apply_next` si playlist présente ; sinon amorce + `refresh()` (clone de `seen` encore sur l’UI, scan en fond).
- Arrêter : `blacken_all_screens` puis `kill_all_videos`.
- Les deux : `sortir_de_pause()`, `ecran_noir = false`.
- Grâce 600 ms après exécution (`BASCULE_GRACE`).

« I/O hors UI » dans **ce** lot = le transport ACP et le handler FIFO **n’appellent pas** `executer_bascule` / COM / mpv. Le gel ~2 s du thread UI **reste**. Le déplacer est un chantier latence séparé.

## Cas d’usage

`App::set_rotation_enabled(enabled: bool) -> DecisionBascule`

```text
DecisionBascule = Appliquer { enabled } | DejaDansLEtat | Occupe
```

Décision pure `decider_set_enabled(running, disponible, enabled)` :

| `running == enabled` | `bascule_disponible` | Résultat |
|---|---|---|
| oui | oui ou non | `DejaDansLEtat` |
| non | non | `Occupe` |
| non | oui | `Appliquer { enabled }` |

`bascule_disponible` inchangé : `pending_bascule.is_none()` et grâce écoulée.

Conséquences :

- Même valeur pendant un Demarrer déjà armé (`running` déjà `true`) : no-op, **ne pas** réarmer `pending_frames` (sinon on retarde ou on relance `apply_next`).
- Même valeur pendant la grâce : no-op.
- Valeur opposée pendant pending ou grâce : `Occupe` → ACP `busy`.
- Au repos, valeur opposée : `Appliquer`.

Sur `Appliquer` : `running = enabled`, `pending_bascule = Some(enabled)`, `pending_frames = 0`, log `cause=set_rotation_enabled`, waker / `request_repaint` comme l’ACP aujourd’hui. **Ne pas** appeler `executer_bascule`.

`executer_bascule` inchangé. Pause levée et fonds posés **après** la réponse `applied`, au tick existant.

Bouton et tray : plus de toggle manuel ; ils appellent `set_rotation_enabled(!running)` seulement si on veut garder le geste toggle, ou `set_rotation_enabled` avec la cible explicite. L’observable (libelle, pending, grâce) reste celui d’aujourd’hui.

## Contrat ACP

Capability `rotation.set_enabled`, scope `control` (DACL+session déjà `read`+`control`).

Requête : `{ "protocol_version": 1, "request_id": "…", "capability": "rotation.set_enabled", "params": { "enabled": true | false } }`

Champs extra / `enabled` non bool → `invalid_parameters` (même discipline que `set_paused`).

| Situation | `ok` | Corps | Révision |
|---|---|---|---|
| `Appliquer` | true | `result.status`: `applied` | bump |
| `DejaDansLEtat` | true | `result.status`: `already_in_desired_state` | pas de bump |
| `Occupe` | false | `error.code`: `busy`, `retryable`: true | pas de bump |
| Extinction | false | `unavailable` | — |

Projection : `rotation.enabled` = `running` (déjà). Un `state.get` juste après `applied` voit la nouvelle valeur **avant** la pose des fonds.

Pas d’`expected_state_revision`. Une requête par connexion. Timeouts POC inchangés.

File FIFO 8 inchangée : lectures et mutations, y compris `set_enabled`. Plein → `busy`.

## Hors périmètre

- Worker COM/mpv, extraire `apply_next` hors du thread UI.
- Refondre autoplay.
- `rotation.advance`, précédent, NOIR, profils, Favoris, membership, HTTP, connexions persistantes, token.
- Exposer `pending_bascule` dans la projection.
- Confirmer dans le tray.

## Tests

- Décision pure : les trois lignes du tableau, plus grâce simulée (`disponible` faux) même valeur → `DejaDansLEtat`, valeur opposée → `Occupe`.
- Fixture `App` : `Appliquer` pose `running` + `pending` + `pending_frames == 0` ; no-op ne les mute pas.
- Contrat JSON : parse `enabled`, cap inconnue inchangée, `busy` sérialisé.
- Pas de nouveau test DACL. Filet : `cargo test --locked`, `clippy --all-targets --locked -- -D warnings`.

## Recette manuelle

Rotation arrêtée, exe de la branche ACP :

```json
{"protocol_version":1,"request_id":"e1","capability":"rotation.set_enabled","params":{"enabled":true}}
```

Attendu : `applied`, bouton/tray « Arrêter », fonds ensuite. Second `true` : `already_in_desired_state`. Pendant la grâce, `enabled: false` : `busy`. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`.
