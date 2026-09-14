# Design : `source.set_favorites_mode`

Date : 2026-09-11. Décisions validées en session (approche **A**, réponses **A**).

Antécédents : [`docs/specs/2026-09-10-acp-poc-invariants.md`](../../specs/2026-09-10-acp-poc-invariants.md) (MVP nommé, pas encore au contrat enveloppe). Patron : [`2026-09-11-rotation-set-enabled-design.md`](2026-09-11-rotation-set-enabled-design.md). Branche : `feat/acp-source-set-favorites-mode`, empilée sur `feat/acp-rotation-set-enabled` (PR #12), elle-même sur `feat/acp-poc` (PR #11). Pas de commit sur `main` ni sur `feat/acp-poc`.

## Objectif

Un client ACP local peut **entrer ou sortir du mode Favoris** avec le **même effet observable** que la case UI / le tray (`favoris_actif`, historique par source, persist, `refresh()`), sans que le worker pipe fasse de COM, mpv, persist, scan ou `apply_next`.

## Décisions validées

| Question | Décision |
|---|---|
| Pendant pending / grâce rotation | **A** — Appliquer tout de suite via `basculer_favoris`. Pas de `busy` métier Favoris. |
| Branchement | **A** — Cas d’usage unique `App::basculer_favoris`. Il retourne `DecisionFavoris`. Pas de `App::set_favorites_mode`. UI, tray, ACP. |
| Quand répondre | **A** — Dès que `basculer_favoris` a fini (persist + historique + `refresh()` armé). Timeouts POC inchangés (file UI 1 s, mur 3 s). |
| Déjà dans l’état | **A** — `already_in_desired_state`, pas de travail, pas de bump de révision. |
| Forme code | **A** — `src/acp/favorites.rs` + `encoder_pause` pour le JSON `status`. |

## Preuve dépôt (pourquoi ce n’est pas un no-op naïf)

`App::basculer_favoris` (`src/app_profils.rs`) est déjà le point unique UI + tray :

- si `config.favoris_actif == actif` : return immédiat (aucun persist, aucun `refresh`) ;
- sinon : clé historique **avant** mutation, `favoris_actif = actif`, clear `folder_images`, `persist()`, `changer_source_historique`, `folder_infos_dirty`, `refresh()`.

`refresh()` clone `seen` sur le thread UI puis scanne en fond. Le gel éventuel **reste** dans le cas d’usage. Le transport ACP et `executer_job` n’appellent ni `refresh`, ni persist, ni COM, ni mpv.

Contrairement à Demarrer/Arrêter : **pas** de `pending_bascule`, **pas** de grâce. Inventer un `busy` Favoris couplerait deux lots. La FIFO ACP sérialise déjà les jobs. Recette concurrence humain + IA : plus tard (`.cursor/rules/acp-recettes.mdc`).

## Cas d’usage

`App::basculer_favoris(actif: bool) -> DecisionFavoris`

```text
DecisionFavoris = Appliquer { enabled } | DejaDansLEtat
```

Décision pure `decider_set_favorites_mode(actuel, enabled)` :

| `actuel == enabled` | Résultat |
|---|---|
| oui | `DejaDansLEtat` |
| non | `Appliquer { enabled }` |

Pas d’`Occupe`. Pending / grâce rotation ignorés.

Conséquences :

- Même valeur : no-op, **ne pas** re-persist ni relancer `refresh`.
- Valeur opposée, même pendant une bascule rotation : `Appliquer` (comme le clic Favoris aujourd’hui).

Sur `Appliquer` : le corps actuel de `basculer_favoris` inchangé (ordre historique / persist / `refresh`). Sur `DejaDansLEtat` : return immédiat.

UI (`ui_parametres/profils.rs`) et tray (`dispatcher_tray`) restent sur `basculer_favoris(...)` ; ils ignorent le `DecisionFavoris`.

`acp/` : parse + `executer_job` + encode. **Zéro** I/O.

## Contrat ACP

Capability `source.set_favorites_mode`, scope `control` (DACL+session déjà `read`+`control`).

Requête : `{ "protocol_version": 1, "request_id": "…", "capability": "source.set_favorites_mode", "params": { "enabled": true | false } }`

Champs extra / `enabled` non bool → `invalid_parameters` (même discipline que `set_paused` / `set_enabled`).

| Situation | `ok` | Corps | Révision |
|---|---|---|---|
| `Appliquer` | true | `result.status`: `applied` | bump (`source.kind` change) |
| `DejaDansLEtat` | true | `result.status`: `already_in_desired_state` | pas de bump |
| File pleine | false | `error.code`: `busy`, `retryable`: true | pas de bump |
| Extinction | false | `unavailable` | — |

Pas de `busy` métier Favoris. Réponse succès : réutiliser `encoder_pause` (JSON `status` identique).

Projection : `source.kind` = `favorites` \| `profile` (déjà). Un `state.get` juste après `applied` voit le nouveau `kind` ; le scan de `refresh` peut encore être en vol.

Pas d’`expected_state_revision`. Une requête par connexion. Timeouts POC inchangés.

File FIFO 8 inchangée : lectures et mutations, y compris `set_favorites_mode`. Plein → `busy`.

Admettre la capability dans le contrat enveloppe (`invariants.md` §4 / §7) **dans ce lot**, comme `rotation.set_enabled` au lot précédent. Ne pas « réparer » le plafond 800 lignes CI.

## Hors périmètre

- `profile.set_active`, membership chemins Favoris.
- `rotation.set_noir`, `rotation.advance` / précédent.
- Worker COM/mpv, extraire `refresh` / persist hors du thread UI.
- HTTP, token, connexions persistantes.
- Recette concurrence agent + clics humains.
- Plafond 800 (`compact.rs` / `etendu.rs` / `main.rs`).

## Tests

- Décision pure : les deux lignes du tableau.
- Fixture `App` : `Appliquer` pose `favoris_actif` ; no-op ne mute pas (pas de second persist/`refresh` observable sur le booléen).
- Contrat JSON : parse `enabled`, cap inconnue inchangée.
- Pas de nouveau test DACL. Filet : `cargo test --locked` (**jamais** `cargo test --lib`), `clippy --all-targets --locked -- -D warnings`.

## Recette (agent sur le pipe)

C’est **l’agent** qui envoie le JSON, pas l’humain qui clique. Relancer **cette** branche : tuer `vitral.exe`, `cargo build --release --locked` → uniquement `<session>\target\release\vitral.exe`. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`. Mode profil (pas Favoris) :

```json
{"protocol_version":1,"request_id":"f1","capability":"source.set_favorites_mode","params":{"enabled":true}}
```

Attendu : `applied`, `vitral.state.get` → `source.kind` `favorites`. Second `true` : `already_in_desired_state`. Puis `enabled: false` : `applied`, `source.kind` `profile`.

Pas de checklist clics.

## Recette concurrence (futur, pas faite)

Même fenêtre de temps : agent ACP **et** clics humains (Favoris, Demarrer/Arrêter, et d’autres). Voir `.cursor/rules/acp-recettes.mdc`.
