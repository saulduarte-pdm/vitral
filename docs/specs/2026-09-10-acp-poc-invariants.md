# ACP POC — décisions et invariants d’implémentation

**Statut :** source de vérité ACP. Décisions d’architecture tranchées + invariants de sécurité et de concurrence figés. Aucun code dans ce document.
**Ref analysée :** `main` @ `579b4f1e3628f1b191e8806113106fbe1bc35511` (2026-09-10 22:26:54 +0200).
**Antécédents :** [`2026-09-10-acp-premiere-reflexion.md`](../archive/specs/2026-09-10-acp-premiere-reflexion.md) (archivé), [`2026-09-10-acp-evaluation-2.md`](../archive/specs/2026-09-10-acp-evaluation-2.md) (évaluation ; « décisions à valider » désormais tranchées ici).
**Contrainte :** l’agent d’implémentation doit traiter les invariants de la section 11 comme non négociables. Pas d’HTTP, Tokio, Axum, Hyper, MCP, MQTT, token, ni mutation hors POC.

Ce fichier fige ce qui a été tranché dans le chat du 2026-09-10, y compris les précisions de clôture (DACL, SID/session, impersonation, framing, file UI, timeouts, révision, audit, une requête par connexion).

---

# 1. Verdict

Le POC ACP est un contrôle local Windows in-process, derrière une frontière de confiance :

- transport **named pipe JSON** ;
- **aucune** exposition LAN ;
- **pas** de token ;
- projection d’état sûre `vitral.state.get` ;
- une seule mutation idempotente `rotation.set_paused` ;
- Vitral reste utilisable si l’ACP ne démarre pas.

Le chantier peut être ouvert **seulement** si l’agent reçoit les invariants de ce document.

---

# 2. Ref et périmètre

| Élément | Valeur |
|---|---|
| Branche | `main` (`origin/main`) |
| Commit | `579b4f1e3628f1b191e8806113106fbe1bc35511` |
| Date | 2026-09-10 22:26:54 +0200 |
| Snapshot du jour | `snapshot/2026-09-10` au même SHA |

Ne pas mélanger les worktrees UI (`feat/listes-plus-recent-en-haut`, etc.). Relire le code à cette ref ou à un descendant documenté avant d’implémenter.

**Correction :** `src/app_update/` n’est pas une mise à jour logicielle. C’est le découpage de `eframe::App::update`. Aucun updater in-app. `rebuild.ps1` tue le process et recompile.

---

# 3. Décisions structurantes

| ID | Décision | Nature |
|---|---|---|
| D1 | Ref = `main` @ `579b4f1` | Tranchée |
| D2 | Vitral est Windows-only ; le POC ACP optimise Windows | Tranchée |
| D3 | Transport POC = named pipe JSON Windows | Tranchée |
| D4 | Auth = DACL restrictive + SID + session ; **pas de token** | Défaut sécurisé |
| D5 | Session interactive courante uniquement | Défaut sécurisé |
| D6 | Scopes `read` et `control` seulement | Défaut sécurisé |
| D7 | POC = `vitral.state.get` + `rotation.set_paused` | Tranchée |
| D8 | `instance_id` par démarrage ; `state_revision` mémoire ; pas de chemins | Tranchée / défaut |
| D9 | Audit JSONL redacted, best-effort, fail-open, APPDATA | Défaut sécurisé |
| D10 | Aucune confirmation tray | Défaut sécurisé |
| D11 | ACP optionnel ; instance secondaire sans ACP ; bornes d’arrêt | Tranchée / défaut |
| D12 | Même pipe POC → MVP ; pas de migration HTTP anticipée | Défaut sécurisé |

Preuves principales à la ref :

- `Cargo.toml` : « Windows 11 », crate `windows` 0.58, `Win32_Security`, `opt-level = "z"`.
- `rust-toolchain.toml` : cible unique `x86_64-pc-windows-msvc`, channel `1.96.0`.
- `deny.toml` : `targets = ["x86_64-pc-windows-msvc"]`.
- CI : `.github/workflows/ci.yml` sur `windows-latest` ; `fmt`, `clippy -D warnings`, `test --locked`, build release.
- `Cargo.lock` : pas de `tokio` / `hyper` / `axum`.
- `instance.rs` : `Local\Vitral_SingleInstance`, `Local\Vitral_Show` ; second process exit avant COM.
- `main.rs` : `acquire()` puis `App::new` ; `--tray` ; `action_quitter`.
- `video.rs` : pipes mpv `\\.\pipe\vitral-mpv-{pid}-{seq}` — **clients** mpv, pas un bus ACP.
- Pause applicative : `RotationState.pause_reste`, `basculer_pause` (toggle), `VideoSession::set_pause(bool)` déjà set best-effort.

---

# 4. Capabilities

## 4.1 Admises au POC

| Capability | Rôle | Notes |
|---|---|---|
| `vitral.state.get` | Lecture de la projection | Idempotente ; snapshot sur le thread UI |
| `rotation.set_paused` | `paused: true \| false` | Cycle de rotation, pas mpv brut |
| `rotation.set_enabled` | `enabled: true \| false` | Même effet que Demarrer/Arrêter : arme `pending_bascule` ; no-op / `busy` selon spec 2026-09-11. COM/mpv via `executer_bascule` sur le thread UI, jamais depuis l’ACP |
| `source.set_favorites_mode` | `enabled: true \| false` | Même effet que Favoris UI/tray : `App::basculer_favoris` ; no-op `already_in_desired_state` ; persist/`refresh` dans le cas d’usage, jamais depuis `acp/` |
| `source.set_exclude_favorites_mode` | `enabled: true \| false` | Même effet que Hors favoris UI/tray : `App::basculer_hors_favoris` ; no-op `already_in_desired_state` ; persist/`refresh` dans le cas d’usage, jamais depuis `acp/` |
| `profile.set_active` | `name: string` | Même effet que le sélecteur profil UI/tray : `App::basculer_profil` ; no-op `already_in_desired_state` seulement hors Favoris ; nom inconnu `invalid_parameters` ; persist/`refresh` dans le cas d’usage, jamais depuis `acp/` |
| `rotation.set_stop` | `enabled: true \| false` | Même effet que le bouton STOP : `App::set_stop` ; `!running` → `precondition_failed` ; no-op `already_in_desired_state` ; COM/pause dans le cas d’usage, jamais depuis `acp/` |
| `rotation.advance` | params `{}` | Même effet que ▶▶ : `App::advance` → `action_next` ; `!running` → `precondition_failed` ; pas de no-op ; `apply_*` / mpv dans le cas d’usage, jamais depuis `acp/` |
| `rotation.advance_display` | params `{ "display": entier }` | Même effet que « Suivant » d’une voie Moderne : `App::advance_display` → `suivant_sur_ecran` ; `display` part de 1 ; hors `1..=displays.count` → `invalid_parameters` ; arrêt, STOP, écran figé ou exclu, rien de posé → `precondition_failed` |
| `rotation.previous` | params `{}` | Même spec que `advance` via `App::previous` → `action_previous` |
| `interface.set_active` | `name: "legacy" \| "moderne"` | Même effet que Paramètres → Interface : `App::set_interface` → `choisir_coquille` ; no-op `already_in_desired_state` ; nom inconnu `invalid_parameters` ; persist dans le cas d’usage, jamais depuis `acp/` |
| `interface.set_color_preset` | params `{ "preset": 1..=6 }` | Même effet qu’un clic sur un modèle : `App::set_modele_couleurs` ; no-op `already_in_desired_state` ; hors bornes `invalid_parameters` ; Legacy `precondition_failed` ; pas de couleur libre |

## 4.2 `rotation.set_paused`

Extraire un cas d’usage unique `App::set_pause(paused: bool)`. UI, tray, hotkeys, STOP et ACP l’appellent. `basculer_pause` devient un wrapper toggle vers ce set. Comportement observable identique à aujourd’hui (`src/app_media/sessions.rs`).

| Élément | Valeur figée |
|---|---|
| Ressource | `running` + `pause_reste`, pas le process mpv |
| `paused: true` | Si `running` : poser `pause_reste` ; sync vidéo **via le cas d’usage**, jamais depuis le transport |
| `paused: false` | Reprendre le reste de minuteur ; **pas** `apply_next`, **pas** `executer_bascule` |
| `!running` | `precondition_failed` ; aucun IPC |
| Déjà dans l’état | `already_in_desired_state` ; aucun `set_pause` mpv ; **pas** de bump de révision |
| Pause plein écran | Inchangée : écran gelé reste gelé |
| mpv absent / pipe mort / session vide | Succès **rotation** si `pause_reste` correspond. La vidéo n’est pas garantie. Santé dans la projection, pas dans `error.code` |
| Retry | Le même `paused` est sûr |

## 4.3 Interdites au POC

favoris membership (chemins), ban, seek mpv, shell (`shellops`), dossiers, config brute, startup Run, update, foreground fenêtre (focus DAW).

---

# 5. Projection d’état

| Champ | Inclus | Exclu |
|---|---|---|
| `instance_id` | Opaque, renouvelé à chaque démarrage du primaire | PID, username, chemins |
| `state_revision` | u64 mémoire, non persisté dans `state.json` | — |
| `availability` | `ready` \| `stopping` | Détail COM / Win32 |
| `rotation.enabled` | `running` | `pending_bascule`, `next_tick` |
| `rotation.paused` | `pause_reste.is_some()` | Duration interne |
| `rotation.cycle_exhausted` | `cycle_epuise` | Compteurs par dossier |
| `source.kind` | `profile` \| `favorites` \| `exclude_favorites` | `config.folders` |
| `source.profile_name` | Nom métier (vide = défaut) | Dossiers du profil |
| `displays.count` | `monitor_count` | Device paths, rects |
| `video.active_sessions` | `videos.len()` | pipes, HWND, chemins |
| `video.playback` | `none` \| `playing` \| `paused` | JSON mpv |
| `interface.name` | `legacy` \| `moderne`, présentation affichée | — |
| `interface.color_preset` | Modèle en vigueur, 1 à 6, ou `null` | Couleurs libres (hex) |
| `mpv.present` | `unknown` \| `true` \| `false` | SHA, path `mpv.exe`, `EtatIntegriteMpv` |
| Médias courants / journal / diag | Non | `current_batch`, `diagnostic.log`, JOURNAL |

`expected_state_revision` : **absent** au POC.

---

# 6. Transport et authentification

## 6.1 Pipe

| Élément | Valeur figée |
|---|---|
| Nom | `\\.\pipe\vitral-acp-v1` |
| Créateur | Instance `Primary` uniquement |
| Interdit | Réutiliser `vitral-mpv-*`, `Local\Vitral_Show`, `Local\Vitral_SingleInstance` |
| Namespace | `\\.\pipe\` est **global** (contrairement à `Local\` des mutex). DACL + session sont obligatoires |
| Création impossible | Mode dégradé : app intacte ; pas d’endpoint |

**Décision tranchée par défaut sécurisé :** une requête par connexion, puis fermeture. Pas de multiplexage POC.

Un client ouvre le pipe, écrit une ligne JSON, lit une ligne JSON, ferme.

## 6.2 DACL exacte

| Élément | Valeur figée |
|---|---|
| Forme | SDDL protégé `D:P(A;;GRGW;;;<SID utilisateur du process Vitral>)` |
| `P` | `SE_DACL_PROTECTED` : pas d’ACE héritées |
| Droits | `GR` + `GW` seulement |
| Absents | `GA`, `WD` (WRITE_DAC), `WO`, `DC`, `GX` |
| ACE absentes | Everyone, Authenticated Users, Users, Administrators, SYSTEM, Restricted, All Application Packages |
| Interdit | DACL NULL, DACL absente / `SECURITY_ATTRIBUTES` null (le `None` de `CreateMutexW` dans `instance.rs` est **interdit** pour l’ACP), DACL non protégée |
| SYSTEM / Administrateurs | Non ajoutés au POC |

## 6.3 Identité et session — ordre

Après `ConnectNamedPipe` réussi, **avant** toute lecture du corps :

1. Interroger le token client (voir impersonation).
2. `EqualSid` avec le SID du process Vitral.
3. `TokenSessionId` égal à celui du process Vitral.
4. Échec → pas de lecture métier, pas d’enqueue UI ; tenter `unauthenticated` ; fermer ; auditer sans SID/PID/SDDL.
5. Succès → lire la ligne JSON.

`GetNamedPipeClientProcessId` n’est **pas** autoritatif (réutilisation de PID).

## 6.4 Impersonation

Impersonation **temporaire, RAII, interrogation uniquement**.

1. `ImpersonateNamedPipeClient`
2. `OpenThreadToken`
3. `DuplicateTokenEx` (`SecurityIdentification`, `TOKEN_QUERY`)
4. `RevertToSelf` **immédiat**
5. Comparer SID/session sur le **duplicata**

Interdit pendant l’impersonation : file UI, JSON, audit, `diag`, persistance, COM, mpv, `CreateFile`, réseau. Pas d’impersonation persistante autour du dispatch.

## 6.5 Framing

| Élément | Valeur figée |
|---|---|
| Encodage | UTF-8 strict |
| Mode pipe | Byte stream ; framing applicatif = LF (`0x0A`) |
| Requête / réponse | Un objet JSON par ligne |
| Taille | **65 536 octets** max par requête et par réponse, LF inclus ; compteur borné |
| Plusieurs objets dans un buffer | Violation : fermer sans dispatch |
| Non-UTF-8 / non-objet | `invalid_request` puis fermeture, ou close si I/O |
| Instances | Max **4**. Saturation : pas d’accept ou `busy` |

## 6.6 Timeouts

Plafond extinction Windows existant : 3 s (`src/extinction.rs`). L’ACP ne doit pas le dépasser.

| Phase | Plafond |
|---|---|
| Auth token après connect | 200 ms |
| Lecture requête | 1 000 ms |
| Attente file UI | 1 000 ms |
| Écriture réponse | 1 000 ms |
| Mur total après accept | 3 000 ms |
| Dès `quitting` / extinction | Plus d’accept ; in-flight → `unavailable` sans attendre le timeout UI plein |

`WaitForSingleObject(..., INFINITE)` du waker d’instance **ne s’applique pas** à l’ACP.

---

# 7. Contrat enveloppe v1

| Champ requête | Règle |
|---|---|
| `protocol_version` | Entier `1` |
| `request_id` | Chaîne 1–64, `[A-Za-z0-9._-]` uniquement |
| `capability` | `vitral.state.get`, `rotation.set_paused`, `rotation.set_enabled`, `rotation.set_stop`, `rotation.advance`, `rotation.advance_display`, `rotation.previous`, `source.set_favorites_mode`, `source.set_exclude_favorites_mode`, `profile.set_active`, `interface.set_active` ou `interface.set_color_preset` |
| `params` | Objet ; `get` : `{}` ; `set_paused` : `{ "paused": bool }` ; `set_enabled` / `set_favorites_mode` / `set_exclude_favorites_mode` / `set_stop` : `{ "enabled": bool }` ; `profile.set_active` / `interface.set_active` : `{ "name": string }` ; `set_color_preset` : `{ "preset": entier }` ; `advance_display` : `{ "display": entier }` ; advance / previous : `{}` |
| Extra | Tout champ inconnu → `invalid_request` / `invalid_parameters` |

| Champ réponse | Règle |
|---|---|
| Toujours | `ok`, `request_id` ; si connu `instance_id` + `state_revision` |
| Succès `get` | `result` = snapshot projeté |
| Succès pause / enabled / favorites / set_active / set_stop | `{ "status": "applied" \| "already_in_desired_state" }` |
| Succès advance / advance_display / previous | `{ "status": "applied" }` uniquement (pas de `already_in_desired_state`) |
| Erreur | `error.code`, `error.retryable` ; pas de message interne |

Codes : `invalid_request`, `unsupported_protocol_version`, `unknown_capability`, `invalid_parameters`, `unauthenticated`, `forbidden`, `precondition_failed`, `unavailable`, `busy`, `timeout`, `internal_error`.

Scopes POC : un client authentifié DACL+session a `read` et `control`. Pas de fichier d’ACL applicative.

Pas d’`idempotency_key` au POC.

---

# 8. Concurrence et lifecycle

## 8.1 Propriété d’état

| Invariant | Valeur |
|---|---|
| Propriétaire | `App` sur le thread egui / COM STA |
| Worker pipe | I/O uniquement ; aucun accès domaine |
| Interdit | `Arc<Mutex<App>>`, `RwLock<App>` |
| File | FIFO unique, capacité **8**. Plein → `busy` |
| Lectures | Aussi dans la FIFO (un seul modèle de cohérence) |
| Réponse | One-shot par requête ; timeout UI 1 000 ms |
| Drain | Une requête ACP par frame `update` au POC |
| Snapshot | Produit sur le thread UI au traitement FIFO |

Modèle existant à imiter : `refresh_rx` (`src/refresh.rs`, `src/main.rs`) et `dispatcher_tray` (`src/app_update/tray.rs`).

## 8.2 `state_revision`

Incrémenter lorsque le **corps projeté** (tous les champs sauf `instance_id` et `state_revision`) change, quelle que soit la source : ACP, UI, tray, hotkey, timer, scan, extinction.

| Cas | Révision |
|---|---|
| `set_paused` applique un nouvel état | +1 |
| `already_in_desired_state` | inchangée |
| Pause tray/hotkey/STOP qui change `pause_reste` | +1 |
| `apply_next` si le corps projeté change (`video.*`, `cycle_exhausted`, …) | +1 si différent |
| Tick timer sans changement projeté | inchangée |
| `vitral.state.get` | n’incrémente pas ; peut voir un bump déjà dû à l’UI |

Implémentation recommandée : une fonction unique de projection ; comparer au dernier corps ; si différent, `revision += 1`.

## 8.3 Lifecycle

| Étape | Comportement |
|---|---|
| Second process | `instance::acquire` → `AlreadyRunning` → exit **avant** COM / `App::new` / pipe ACP |
| Démarrage ACP | Après `Primary` et `App` ; échec pipe → diag redacted, app continue |
| Arrêt | Cesser l’accept ; drainer avec budget ; puis `action_quitter` existant |
| Extinction Windows | Ne pas retarder `signaler_nettoyage_termine` (plafond 3 s) |
| Kill / `rebuild.ps1` | Le pipe meurt avec le process |

---

# 9. Audit et diagnostics

| Élément | Valeur figée |
|---|---|
| Fichier | `%APPDATA%\Vitral\acp-audit.jsonl` (+ un `.old`) — **pas** à côté de `vitral.exe` |
| `hors_cloud` | Si `config.hors_cloud`, même attribut que `paths::appliquer_hors_cloud` |
| File | 128 événements ; surplus → drop + compteur atomique de pertes |
| Writer | Hors UI ; jamais dans un handler qui bloque le fil egui |
| Rotation | 256 KiB puis rename `.old` |
| Retry | Pas de retry infini |
| Fail-open | L’échec n’échoue ni la capability, ni le pipe, ni l’UI |
| Allowlist | `ts`, `event`, `capability`, `outcome`, `error_code`, `duration_ms`, `request_id` hashé (SHA-256, crate `sha2` déjà présente), `instance_id`, `lost` |
| Interdit | payload, params, SID, SDDL, PID, chemins, token, ACL, nom de pipe complet, JSON mpv, stack |

Réponse client : codes stables seulement. `diagnostic.log` : `acp pipe: create failed code=<win32>` sans SID/ACL/chemin média.

---

# 10. Modèle de menace (rappel)

| Adversaire | Garantie | Limite |
|---|---|---|
| Même compte, même session | DACL l’autorise : c’est le client légitime | — |
| Malware même compte, même session | Surface réduite | Peut ouvrir le pipe, lire APPDATA, injecter. Un token **ne changerait rien** |
| Autre compte | Refus DACL | DACL mal posée ; admin |
| Même user, autre session | Refus `TokenSessionId` | Sans ce check, le pipe global serait joignable |
| Administrateur local | Hors protection réaliste | — |
| LAN | Aucun socket TCP | — |

Ne pas réutiliser le pipe mpv ni l’event de réveil comme bus de commandes.

---

# 11. Invariants non négociables pour l’agent de code

1. Pas d’`Arc<Mutex<App>>` / `RwLock<App>` ni d’accès domaine depuis le worker pipe.
2. Jamais `video.rs::set_pause`, IPC mpv, `config.json` ou `state.json` depuis le transport ACP.
3. Un cas d’usage `set_pause(bool)` partagé UI, tray, hotkeys, STOP et ACP.
4. Une pause ACP est visible immédiatement par tray/UI, et l’inverse aussi.
5. Aucun HTTP, Tokio, Axum, Hyper, MCP, MQTT, crate réseau. Features `windows` additionnelles (`Win32_System_Pipes`, `Win32_Security_Authorization`) autorisées avec fiche licence/MSRV ; **aucune** nouvelle crate HTTP.
6. Aucun token, aucun secret, aucune clé ACP dans `config.json`.
7. SID/session = contrôle d’accès, jamais une donnée de réponse ou d’audit.
8. Tests de **refus** autre identité et autre session **avant** de déclarer la DACL correcte, plus un test same-user same-session.
9. Échec ACP = mode dégradé : Vitral, tray, hotkeys, rotation démarrent.
10. `cargo fmt --check`, `clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, build release `--locked`, plafond de lignes ; nouveaux modules ACP < 800 lignes (cible 200–500).

CI de référence : `.github/workflows/ci.yml`.

---

# 12. POC / MVP / hors périmètre

| Phase | Inclus | Exclus |
|---|---|---|
| POC | Pipe, DACL+session, `get`, `set_paused`, audit fail-open, une requête/connexion | LAN, token, confirmation, jobs, next, profils, HTTP, connexions persistantes |
| MVP | Capabilities supplémentaires **après preuve** (`source.set_favorites_mode` livré : cas d’usage unique `basculer_favoris`, I/O hors `acp/` ; `profile.set_active` livré (cas d’usage unique `basculer_profil`, no-op hors Favoris, I/O hors `acp/`) ; `rotation.set_stop` livré (cas d’usage unique `set_stop`, gate `!running` = `precondition_failed`, I/O hors `acp/`) ; `rotation.set_enabled` (armement UI, COM/mpv toujours sur le thread UI) ; `rotation.advance` / `rotation.previous` livrés (cas d’usage unique, gate `!running`, I/O hors `acp/`)) | Shell, paths, mpv brut, update, admin |
| Après-MVP | Adaptateurs MCP/HA/MQTT/voix **clients** du contrat | Intégration au core, bind LAN |

---

# 13. Glossaire

| Terme ACP | Code | Ne pas exposer |
|---|---|---|
| Rotation enabled | `RotationState.running` | `pending_bascule` |
| Paused | `pause_reste.is_some()` | Duration, IPC mpv |
| Source | `profil_actif` ou `favoris_actif` | folders |
| Display | indice `usize` | chemins moniteur |
| Instance | process primaire | mutex name, PID |

---

# 14. Critères de révision

| Décision | Rouvrir seulement si |
|---|---|
| Pipe vs HTTP | Client prioritaire démontré incapable de named pipe, **et** politique bind IPv4-only + token hors `config.json` |
| Token en plus de DACL | Révocation d’un client same-user sans redémarrer Vitral |
| Inter-session | Cas RDP/service écrit et accepté |
| ACE SYSTEM | Outil de support démontré bloqué |
| `rotation.set_enabled` | Rouvert 2026-09-11 : no-op = déjà dans l’état ; non bloquant pipe = pas d’`executer_bascule` depuis l’ACP |
| `source.set_favorites_mode` | Rouvert 2026-09-11 : no-op = déjà dans l’état ; pas de `busy` métier ; persist/`refresh` dans `basculer_favoris`. Recette concurrence close 2026-09-21 |
| `source.set_exclude_favorites_mode` | 2026-09-18 : no-op = déjà dans l’état ; pas de `busy` métier ; persist/`refresh` dans `basculer_hors_favoris`. Recette concurrence close 2026-09-21 |
| `profile.set_active` | Rouvert 2026-09-14 : no-op = même nom **et** pas Favoris ; nom inconnu = `invalid_parameters` ; pas de `busy` métier ; persist/`refresh` dans `basculer_profil`. Recette concurrence close 2026-09-21 |
| `rotation.set_stop` | Rouvert 2026-09-14 : `!running` = `precondition_failed` (true et false) ; no-op = déjà `ecran_noir` ; pas de `busy` métier ; COM/pause dans `set_stop`. Recette concurrence close 2026-09-21. Ne pas exposer `ecran_noir` dans la projection |
| `rotation.advance` / `previous` | Rouvert 2026-09-14 : `!running` = `precondition_failed` ; pas de `already_in_desired_state` ; pas d’`expected_state_revision` ; pending/grâce = appliquer ; recette concurrence close 2026-09-21 |
| Connexions persistantes | Usage mesuré au-delà du POC |
| Chemins médias | Identifiants opaques stables autres que `PathBuf` |
