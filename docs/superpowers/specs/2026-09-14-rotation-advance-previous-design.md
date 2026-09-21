# Design : `rotation.advance` + `rotation.previous`

Date : 2026-09-14. Décisions validées en session (gate `!running` **A**, pas d’`expected_state_revision` **A**, branchement **A**).

Antécédents : [`docs/specs/2026-09-10-acp-poc-invariants.md`](../../specs/2026-09-10-acp-poc-invariants.md). Patron `precondition_failed` : `src/acp/pause.rs` / `App::set_pause` et `App::set_stop`. Gestes existants : `App::action_next` / `App::action_previous` (`src/app_media/actions.rs`). Lots 1–3 : PR #17 (Favoris), #18 (`profile.set_active`), #19 (`rotation.set_stop`). Branche d’impl : `feat/acp-rotation-advance` depuis `origin/main` **après** merge de #19. Pas de commit sur `main`. Les deux capabilities **même spec**.

## Objectif

Un client ACP local peut **faire un pas suivant ou précédent** avec le **même effet observable** que ◀◀ / ▶▶ (`sortir_de_pause`, `kill_all_videos` pour le suivant, `apply_next` / `apply_previous`, `rearm_timer`), sans que le worker pipe fasse de COM, mpv ou `apply_*`. Un retry = **un deuxième pas**.

## Décisions validées

| Question | Décision |
|---|---|
| Rotation arrêtée (`!running`) | **A** — `precondition_failed`, `retryable: false`. Aucune mutation, pas de bump. Même gate que pause / STOP. Pending / grâce Demarrer-Arrêter : **appliquer** (les boutons compact restent cliquables dès que `running` est vrai). |
| Compare-and-set | **A** — pas d’`expected_state_revision`. Succès toujours `applied` + bump. L’agent qui veut éviter un double pas relit `vitral.state.get`. |
| Branchement | **A** — `App::advance` / `App::previous` → `DecisionPas`. UI / tray / hotkeys **gardent** `action_next` / `action_previous` (inchangés, y compris à l’arrêt). ACP n’appelle pas `apply_*` seuls. |
| Déjà dans l’état | **N’existe pas.** Playlist vide, historique au bout, lot identique : toujours `Appliquer` si `running` (le clic fait quand même pause / minuteur / `apply_*`). |
| Quand répondre | Dès que `advance` / `previous` a fini (y compris le gel `apply_*` / kill mpv sur le thread UI). Timeouts POC inchangés (file UI 1 s, mur 3 s). |
| Forme code | `src/acp/pas.rs` (décision partagée) + `verifier_objet_vide` + `encoder_pause` pour le JSON `status` succès. |
| Projection | **Ne pas** ajouter de champ « pas » / historique. Preuve ACP : `applied` + bump ; `rotation.enabled` reste vrai ; `rotation.paused` faux après le pas (les actions sortent de pause). |

## Preuve dépôt (pourquoi ce n’est pas idempotent)

`action_next` (`src/app_media/actions.rs`) : log, `sortir_de_pause()`, `kill_all_videos()`, `apply_next()`, `rearm_timer()`.

`action_previous` : log, `sortir_de_pause()`, `apply_previous()`, `rearm_timer()`.

Le compact (`src/ui_bas/compact.rs`) enveloppe ◀◀ / pause / ▶▶ / STOP dans `add_enabled_ui(running)` : à l’arrêt, l’humain ne clique pas. Tray et hotkeys appellent encore `action_next` / `action_previous` **sans** ce filet — hors lot (on ne change pas le geste humain).

`apply_next` / `apply_previous` (`src/app_media/lot.rs`) peuvent ne pas changer le lot (recul vide, etc.). Ce n’est **pas** un no-op ACP : le cas d’usage a déjà levé la pause et réarmé le minuteur. Pas de `already_in_desired_state`.

FIFO sérialise les requêtes ACP entre elles. Ça ne fusionne pas deux `advance`. Recette concurrence humain + IA : close 2026-09-21 (`.cursor/rules/acp-recettes.mdc`).

Le gel COM / mpv **reste** dans `action_next` / `action_previous` (thread UI). `acp/` et `executer_job` n’appellent ni `apply_next`, ni `apply_previous`, ni `kill_all_videos` : seulement `App::advance` / `App::previous`.

Ne pas réouvrir le produit historique (livré `acb7420`).

## Cas d’usage

`App::advance() -> DecisionPas`  
`App::previous() -> DecisionPas`

```text
DecisionPas = Appliquer | RotationArretee
```

Décision pure `decider_pas(running, ecran_noir)` :

| `running` | `ecran_noir` | Résultat |
|---|---|---|
| non | — | `RotationArretee` |
| oui | oui | `RotationArretee` (STOP armé, `precondition_failed`) |
| oui | non | `Appliquer` |

Pas d’`Occupe`. Pas de `DejaDansLEtat`. Pending / grâce rotation ignorés.

Conséquences :

- Rotation arrêtée **ou STOP armé** : **ne pas** appeler `action_next` / `action_previous`.
- Rotation en cours hors STOP : `Appliquer` (y compris pendant pending / grâce Demarrer-Arrêter).

Sur `Appliquer` pour `advance` : `self.action_next()`.  
Sur `Appliquer` pour `previous` : `self.action_previous()`.  
Sur `RotationArretee` : return immédiat.

`acp/` : parse + `executer_job` + encode. **Zéro** I/O.

## Contrat ACP

Capabilities `rotation.advance` et `rotation.previous`, scope `control`. **Même** tableau de réponses. Params **vides** (même `verifier_objet_vide` que `vitral.state.get`).

Requête : `{ "protocol_version": 1, "request_id": "…", "capability": "rotation.advance", "params": {} }`  
Idem `rotation.previous`.

Objet params non vide / non objet → `invalid_parameters`.

Le test contrat actuel `capacite_inconnue` utilise `rotation.advance` : le **déplacer** vers une cap hors campagne (ex. `rotation.ban`).

| Situation | `ok` | Corps | Révision |
|---|---|---|---|
| `Appliquer` | true | `result.status`: `applied` | bump (même si la projection n’a pas changé : le lot n’y figure pas) |
| `RotationArretee` | false | `error.code`: `precondition_failed`, `retryable`: false | pas de bump |
| File pleine | false | `error.code`: `busy`, `retryable`: true | pas de bump |
| Extinction | false | `unavailable` | — |

Pas de `busy` métier pas. Pas de `already_in_desired_state`. Réponse succès : réutiliser `encoder_pause`. `RotationArretee` : `encoder_erreur` + `CodeErreur::PreconditionFailed`.

Un `state.get` juste après `applied` voit `rotation.enabled` vrai et `rotation.paused` faux (sortie de pause). Le lot affiché n’est pas dans la projection.

Pas d’`expected_state_revision`. Une requête par connexion. Timeouts POC inchangés.

File FIFO 8 inchangée. Plein → `busy`.

Admettre les deux capabilities dans le contrat enveloppe (`invariants.md` §4 / §7) **dans ce lot**. Retirer « `rotation.advance` / précédent » de la liste hors-MVP §4.3. Ne pas « réparer » le plafond 800 lignes CI.

## Hors périmètre

- `expected_state_revision` / `state_conflict`.
- Exposer historique / `recul_index` / chemins dans la projection ACP.
- Changer tray / hotkeys pour refuser à l’arrêt.
- Extraire `apply_*` hors du thread UI.
- Ban, Favoris membership, seek mpv, HTTP, token, connexions persistantes.
- Recette concurrence agent + clics humains (close 2026-09-21).
- Plafond 800 (`compact.rs` / `etendu.rs` / `main.rs`).

## Tests

- Décision pure : `!running` → `RotationArretee` ; `running` → `Appliquer`.
- Fixture `App` : `!running` → `RotationArretee` sans appeler le corps des actions (pause / lots inchangés) ; `running` + `advance` sort de pause ; second `advance` n’est pas un no-op (deux pas) ; `previous` même gate.
- Contrat JSON : parse `params: {}` pour les deux caps ; extra → `invalid_parameters` ; cap inconnue **n’est plus** `rotation.advance`.
- Tests `action_next` / `apply_previous` existants restent verts (geste inchangé).
- Pas de nouveau test DACL. Filet : `cargo test --locked` (**jamais** `cargo test --lib`), `clippy --all-targets --locked -- -D warnings`.

## Recette (agent sur le pipe)

C’est **l’agent** qui envoie le JSON, pas l’humain qui clique. Relancer **cette** branche : tuer `vitral.exe`, `unset CARGO_TARGET_DIR`, `cargo build --release --locked` → uniquement `<session>\target\release\vitral.exe`. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`.

Départ : rotation **arrêtée**.

1. `rotation.advance` `{}` → `precondition_failed`.
2. `rotation.previous` `{}` → `precondition_failed`.
3. `rotation.set_enabled` `{ "enabled": true }` → `applied` (attendre `rotation.enabled` vrai).
4. `rotation.advance` `{}` → `applied` ; `state.get` : `paused` faux.
5. Second `rotation.advance` `{}` → `applied` encore (deux pas, révision a bougé).
6. `rotation.previous` `{}` → `applied`.
7. Remettre `rotation.set_enabled` `{ "enabled": false }` pour quitter la recette.

Pas de checklist clics.

## Recette concurrence — close (2026-09-21)

Non recettable via un agent dans le chat (latence > grâce). Considérée bonne. Voir `.cursor/rules/acp-recettes.mdc`.
