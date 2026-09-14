# Design : `profile.set_active`

Date : 2026-09-14. Décisions validées en session (no-op **A**, branchement **A**).

Antécédents : [`docs/specs/2026-09-10-acp-poc-invariants.md`](../../specs/2026-09-10-acp-poc-invariants.md). Patron bool : [`2026-09-11-rotation-set-enabled-design.md`](2026-09-11-rotation-set-enabled-design.md), [`2026-09-11-source-set-favorites-mode-design.md`](2026-09-11-source-set-favorites-mode-design.md). Lot 1 Favoris : PR #17. Branche d’impl : `feat/acp-profile-set-active` depuis `origin/main` **après** merge de #17. Pas de commit sur `main`. Ignore « empiler » : les lots ACP partent chacun de `main`.

## Objectif

Un client ACP local peut **poser le profil actif** avec le **même effet observable** que le sélecteur UI (`profil_actif`, dossiers du profil, sortie du mode Favoris, historique par source, persist, `refresh()`), sans que le worker pipe fasse de COM, mpv, persist, scan ou `apply_next`.

## Décisions validées

| Question | Décision |
|---|---|
| Déjà dans l’état | **A** — `already_in_desired_state` seulement si `name == profil_actif` **et** pas en Favoris. Même nom pendant Favoris → `applied` (sort des Favoris). Pas de travail ni bump de révision sur le no-op. |
| Branchement | **A** — Cas d’usage unique `App::basculer_profil`. Il retourne `DecisionProfil`. Pas de `App::set_active_profile`. UI, tray, ACP. `profil::basculer` **inchangé** (pas de no-op là : `profil_actif` seul ne voit pas Favoris). |
| Nom inconnu | `invalid_parameters`, état inchangé. Décidé **avant** `profil::basculer`. |
| Pendant pending / grâce rotation | Appliquer tout de suite. Pas de `busy` métier profil. |
| Quand répondre | Dès que `basculer_profil` a fini (persist + historique + `refresh()` armé, ou no-op / inconnu). Timeouts POC inchangés (file UI 1 s, mur 3 s). |
| Forme code | `src/acp/profile.rs` + `extraire_chaine` (même discipline que `extraire_bool` : objet, une seule clé `name`, string) + `encoder_pause` pour le JSON `status` succès. |

## Preuve dépôt (pourquoi ce n’est pas un no-op naïf)

`App::basculer_profil` (`src/app_profils.rs`) est déjà le point unique UI :

- calcule `cle_avant` **avant** mutation (sinon l’historique de la nouvelle source est écrasé) ;
- `profil::basculer` : nom connu → recopie dossiers + `Ok` **même si déjà actif** ; inconnu → `ErreurProfil::Inconnu`, `folders` / `profil_actif` inchangés ;
- si `Ok` : **sort des Favoris** (`favoris_actif = false`), clear `folder_images`, persist, `changer_source_historique`, `refresh()`.

Sans le no-op dans `App`, un retry ACP du profil déjà actif relancerait persist + `refresh`. Sans tenir compte de `favoris_actif`, un no-op sur `name == profil_actif` **laisserait** le mode Favoris (pire défaut d’adoption, déjà commenté dans `basculer_profil`).

`refresh()` clone `seen` sur le thread UI puis scanne en fond. Le gel éventuel **reste** dans le cas d’usage. Le transport ACP et `executer_job` n’appellent ni `refresh`, ni persist, ni COM, ni mpv.

Contrairement à Demarrer/Arrêter : **pas** de `pending_bascule`, **pas** de grâce. Inventer un `busy` profil couplerait deux lots. La FIFO ACP sérialise déjà les jobs. Recette concurrence humain + IA : plus tard (`.cursor/rules/acp-recettes.mdc`).

## Cas d’usage

`App::basculer_profil(nom: &str) -> DecisionProfil`

```text
DecisionProfil = Appliquer { name } | DejaDansLEtat | Inconnu
```

Décision pure `decider_set_active(profil_actif, favoris_actif, name, connu)` :

| `connu` | `name == profil_actif` | `favoris_actif` | Résultat |
|---|---|---|---|
| non | — | — | `Inconnu` |
| oui | oui | non | `DejaDansLEtat` |
| oui | oui | oui | `Appliquer { name }` |
| oui | non | oui ou non | `Appliquer { name }` |

Pas d’`Occupe`. Pending / grâce rotation ignorés.

Conséquences :

- Même profil, mode profil : no-op, **ne pas** re-persist ni relancer `refresh`, **ne pas** appeler `profil::basculer`.
- Même profil, mode Favoris : `Appliquer` (sort des Favoris, comme le sélecteur UI aujourd’hui).
- Autre profil connu : `Appliquer` (sort des Favoris si besoin).
- Nom absent de `config.profils` (y compris chaîne vide si aucun profil ne s’appelle ainsi) : `Inconnu`, aucune mutation.

Sur `Appliquer` : le corps actuel de `basculer_profil` inchangé (ordre historique / `profil::basculer` / reset Favoris / persist / `refresh`). Sur `DejaDansLEtat` et `Inconnu` : return immédiat.

UI et tray restent sur `basculer_profil(...)` ; ils ignorent le `DecisionProfil`.

`acp/` : parse + `executer_job` + encode. **Zéro** I/O.

## Contrat ACP

Capability `profile.set_active`, scope `control` (DACL+session déjà `read`+`control`).

Requête : `{ "protocol_version": 1, "request_id": "…", "capability": "profile.set_active", "params": { "name": "<string>" } }`

Champs extra / `name` absent / non string → `invalid_parameters` (même discipline que `extraire_bool` : objet à **une** clé).

| Situation | `ok` | Corps | Révision |
|---|---|---|---|
| `Appliquer` | true | `result.status`: `applied` | bump (`source.kind` et/ou `source.profile_name`) |
| `DejaDansLEtat` | true | `result.status`: `already_in_desired_state` | pas de bump |
| `Inconnu` | false | `error.code`: `invalid_parameters` | pas de bump |
| File pleine | false | `error.code`: `busy`, `retryable`: true | pas de bump |
| Extinction | false | `unavailable` | — |

Pas de `busy` métier profil. Réponse succès : réutiliser `encoder_pause` (JSON `status` identique). `Inconnu` n’est **pas** `precondition_failed` : le nom n’est pas dans la liste, ce n’est pas une rotation arrêtée.

Projection : `source.kind` = `favorites` \| `profile` ; `source.profile_name` déjà exposé. Un `state.get` juste après `applied` voit le nouveau nom / `kind` ; le scan de `refresh` peut encore être en vol.

Pas d’`expected_state_revision`. Une requête par connexion. Timeouts POC inchangés.

File FIFO 8 inchangée : lectures et mutations, y compris `set_active`. Plein → `busy`.

Admettre la capability dans le contrat enveloppe (`invariants.md` §4 / §7) **dans ce lot**. Ne pas « réparer » le plafond 800 lignes CI.

## Hors périmètre

- Créer, renommer, supprimer un profil ; membership chemins Favoris.
- `rotation.set_stop`, `rotation.advance` / précédent.
- Worker COM/mpv, extraire `refresh` / persist hors du thread UI.
- HTTP, token, connexions persistantes.
- Recette concurrence agent + clics humains.
- Plafond 800 (`compact.rs` / `etendu.rs` / `main.rs`).

## Tests

- Décision pure : les quatre lignes du tableau (`Inconnu` ; déjà actif sans Favoris ; déjà actif avec Favoris ; autre nom connu).
- Fixture `App` : `Appliquer` pose `profil_actif` et `favoris_actif == false` ; no-op ne mute pas ; inconnu ne mute pas.
- Contrat JSON : parse `name` string ; cap inconnue inchangée ; `name` non string / extra clé → `invalid_parameters`.
- Pas de nouveau test DACL. Filet : `cargo test --locked` (**jamais** `cargo test --lib`), `clippy --all-targets --locked -- -D warnings`.

## Recette (agent sur le pipe)

C’est **l’agent** qui envoie le JSON, pas l’humain qui clique. Relancer **cette** branche : tuer `vitral.exe`, `unset CARGO_TARGET_DIR`, `cargo build --release --locked` → uniquement `<session>\target\release\vitral.exe`. UTF-8 sans BOM, `TokenImpersonationLevel.Identification`.

Deux profils connus A et B (noms réels de la machine de recette). Départ : A actif, pas Favoris.

1. `profile.set_active` `{ "name": A }` → `already_in_desired_state` ; `state.get` : `source.kind` `profile`, `profile_name` A, révision inchangée.
2. `source.set_favorites_mode` `{ "enabled": true }` → `applied` ; `kind` `favorites`.
3. `profile.set_active` `{ "name": A }` → `applied` ; `kind` `profile`, `profile_name` A.
4. `profile.set_active` `{ "name": B }` → `applied` ; `profile_name` B.
5. `profile.set_active` `{ "name": "Inexistant" }` → `invalid_parameters` ; `profile_name` toujours B.

Pas de checklist clics.

## Recette concurrence (futur, pas faite)

Même fenêtre de temps : agent ACP **et** clics humains (profil, Favoris, Demarrer/Arrêter, et d’autres). Voir `.cursor/rules/acp-recettes.mdc`.
