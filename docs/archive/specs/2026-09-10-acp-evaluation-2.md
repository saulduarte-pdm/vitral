# Évaluation ACP 2 — 2026-09-10

**Statut :** deuxième évaluation d’architecture (phase 0), **archivée**. Historique des « décisions à valider ». Aucun code.
**Branche au moment de l’archive :** `main` (`579b4f1e3628f1b191e8806113106fbe1bc35511`).
**Source :** revue critique du prompt ACP, fondée sur une inspection partielle du dépôt local à cette ref.
**Antécédent :** [`docs/archive/specs/2026-09-10-acp-premiere-reflexion.md`](2026-09-10-acp-premiere-reflexion.md) (historique).
**Aval :** les décisions et invariants figés sont dans [`docs/specs/2026-09-10-acp-poc-invariants.md`](../../specs/2026-09-10-acp-poc-invariants.md).

Cette spec **n’est plus la source de vérité**. Conserver comme historique de l’évaluation 2.

---

# 1. Verdict global

**Recommandation : ne pas lancer l’implémentation ACP à partir du seul prompt source.** Le prompt est remarquablement exigeant sur les frontières de confiance, la non-exposition de primitives dangereuses et la discipline Rust, mais l’inspection accessible du dépôt ne permet pas encore de prouver les chaînes d’exécution requises pour sélectionner les capabilities POC/MVP ni de choisir définitivement HTTP ou named pipe.

**Fait** — L’analyse porte sur `main` au commit `579b4f1e3628f1b191e8806113106fbe1bc35511`. Cette ref contient une application Rust Windows déjà structurée autour des médias, de la rotation, des profils, favoris, sources, hotkeys, tray, instance unique, état, persistance et vidéo.

**Recommandation** — La Phase 0 doit se conclure par une matrice de preuve exhaustive des use cases réellement appelables depuis `main.rs`, le tray, les hotkeys et l’UI. Tant que cette matrice n’est pas établie avec symboles et préconditions, l’ACP ne doit exposer que la possibilité hypothétique de lecture d’état, elle-même à confirmer au niveau des structures et propriétaires réels.

# 2. Forces du prompt source

| Axe | Constats positifs |
|---|---|
| Objectif produit | **Fait** — Le prompt distingue clairement un contrôle métier local des futurs adaptateurs MCP, MQTT, Home Assistant ou voix. Cette séparation empêche de transformer l’application de bureau en assemblage prématuré d’intégrations. |
| Périmètre | **Fait** — L’interdiction explicite du LAN, cloud, MQTT, MCP, assistants vocaux et tâches longues dans le POC réduit fortement la surface d’attaque et le risque de dérive. |
| Capabilities | **Fait** — Le principe « capabilities métier stables, jamais clics UI, JSON interne, chemins ou IPC mpv brut » est le bon invariant architectural. Il protège l’évolution de l’UI et de l’infrastructure. |
| Sécurité | **Fait** — La distinction demandée entre processus du même utilisateur, autres comptes, sessions, UAC, malware local et administrateur est adaptée à Windows et évite le faux sentiment de sécurité d’un token local. |
| Concurrence | **Fait** — L’exigence de définir propriétaire logique, invariants, exécuteur et opérations interdites avant d’introduire `Arc<Mutex<_>>`, canaux ou runtime async est particulièrement pertinente dans une application GUI/tray Windows. |
| Contrat | **Fait** — Les exigences de DTO externes distincts, erreurs machine-readables, corrélation, idempotence, préconditions et révision d’état posent les bases d’un contrat durable. |
| Qualité Rust | **Fait** — Les garde-fous sur la taille des modules, l’absence de modules fourre-tout et l’interdiction de `unwrap()`, `expect()` et panic aux frontières externes sont cohérents avec un service local exposé. |
| Collaboration IA | **Fait** — L’obligation de preuve dépôt, l’interdiction d’inventer des abstractions et le refus des refactors opportunistes limitent très bien les risques propres à des agents de code. |

**Fait** — Le dépôt lui-même confirme que Vitral est suffisamment riche pour justifier ce niveau de prudence : il comporte notamment `video.rs` (43 869 octets), `rotation.rs` (33 824), `window.rs` (34 641), `app_interface.rs` (30 398) et `config.rs` (61 543). L’ACP ne doit pas devenir un raccourci contournant les invariants répartis dans ces modules.

# 3. Faiblesses et corrections

| Problème | Gravité | Conséquence concrète | Correction recommandée | À intégrer au prompt amélioré |
|---|---:|---|---|---|
| **Hypothèse** — Le prompt présuppose plusieurs éléments de contexte, notamment les emplacements `%APPDATA%\Vitral\config.json` et `state.json`, l’IPC mpv nommé et certains comportements UI, sans exiger une preuve initiale avant d’en dériver la conception. | Élevé | Risque de concevoir autour d’un état, d’un nom de pipe ou d’une persistance qui ne correspondent pas exactement au code courant. | Ajouter une règle de précédence : « le dépôt à la ref analysée prévaut sur toute description produit ; toute divergence est listée comme décision ou correction documentaire ». | Oui |
| **Hypothèse** — Le terme « activation de l’application » est ambigu : premier plan de fenêtre, restauration depuis tray, reprise moteur, activation d’un profil ou activation de la rotation. | Élevé | Une capability mal nommée peut déclencher un comportement Windows inattendu ou contourner des règles d’interaction utilisateur. | Définir chaque intention au moyen d’un résultat observable et d’effets exclus : par exemple `application.window.request_foreground` n’est pas `rotation.set_enabled`. | Oui |
| **Hypothèse** — « Pause/reprise explicite » peut viser mpv, la rotation, ou les deux. | Élevé | Risque de créer un `set_paused` qui ne sait pas quel moteur affecter et n’est pas idempotent. | Préfixer la ressource dans le contrat : `video.playback.set_paused` ou `rotation.set_enabled`, seulement après preuve de comportements indépendants. | Oui |
| **Fait** — Le prompt impose l’analyse HTTP/pipe, mais ne fixe pas l’ordre de décision : contrat et modèle de menace devraient précéder le choix de transport. | Moyen | Le choix de crate/framework peut dicter artificiellement le contrat et l’architecture interne. | Ordre obligatoire : preuve des use cases → état projeté → modèle de menace → contrat transport-neutre → choix de transport → dépendances. | Oui |
| **Hypothèse** — `expected_state_revision` est utile pour des mutations concurrentes, mais le prompt ne limite pas son usage aux commandes pour lesquelles une condition de concurrence est réellement nécessaire. | Moyen | Complexité excessive pour des commandes idempotentes sans compétition réelle ; clients inutilement fragiles après un changement d’état non pertinent. | Préciser que l’absence de précondition reste valide ; le serveur renvoie une révision post-opération ; le client ne fournit `expected_state_revision` que lorsqu’il veut du compare-and-set. | Oui |
| **Hypothèse** — L’audit JSONL est demandé sans préciser le niveau de garantie recherché ni la conduite à tenir en cas de disque plein. | Moyen | Risque de bloquer les commandes ou le thread UI, ou au contraire de prétendre à un audit non garanti. | Définir l’audit comme « best effort non bloquant » pour POC ; à MVP, compteur de pertes, diagnostic local redacted et politique explicite d’échec ouvert/fermé. | Oui |
| **Fait** — La confirmation tray est correctement limitée, mais aucune règle de disponibilité n’empêche un design futur d’attendre l’UI pour répondre à l’ACP. | Moyen | Deadlock fonctionnel : automation bloquée si la fenêtre ou le tray est indisponible. | Ajouter : aucune requête ACP ne peut dépendre d’une confirmation synchronisée UI ; une commande nécessitant consentement retourne immédiatement `confirmation_required` avec un flux explicitement hors POC. | Oui |
| **Hypothèse** — « Token local » est exigé comme sujet d’évaluation mais pourrait devenir un défaut sans tenir compte de l’identité Windows transportée par un named pipe. | Moyen | Duplication des contrôles, secret persistant inutile, faux sentiment de protection supplémentaire contre malware du même compte. | Exiger une décision motivée : identité/ACL de pipe, token additionnel, ou les deux ; justifier leur valeur marginale et l’expérience client. | Oui |
| **Fait** — Le prompt impose une fiche de justification des dépendances, sans définir un seuil de décision ni les informations à comparer. | Faible | Évaluations incohérentes et difficiles à relire. | Ajouter un gabarit : rôle, alternatives rejetées, licence, MSRV, cibles Windows, taille/chaîne de dépendances, maintenance, CVE/advisories, coût runtime et stratégie de retrait. | Oui |
| **Hypothèse** — Le statut d’opération longue est demandé « seulement si nécessaire », mais les critères de nécessité ne sont pas définis. | Faible | Un système de jobs peut apparaître prématurément. | Énoncer qu’aucun job n’existe tant qu’une capability démontrée ne dépasse le budget de réponse du transport ou ne doit survivre à une déconnexion. | Oui |
| **Fait** — L’inspection obligatoire est large mais ne demande pas explicitement d’identifier la version de Windows ciblée, la politique d’élévation et l’architecture de packaging/installer. | Élevé | Le comportement ACL, DPAPI, sessions et lancement au démarrage peut être mal modélisé. | Ajouter l’inspection de `README.md`, scripts de packaging, manifeste éventuel, build/release et tout code de startup/instance pour identifier l’intégrité et le contexte de session. | Oui |
| **Hypothèse** — Les termes « config », « state », « profile », « source », « screen » et « favorite » risquent d’avoir des sens différents entre UX et domaine. | Moyen | DTO ACP instables, exposant indirectement les structures de persistance. | Imposer un glossaire avant le contrat et des projections ACP nommées par résultat utilisateur plutôt que par struct de stockage. | Oui |

## Correction de structure

**Recommandation** — Réordonner le futur travail ainsi :

1. Établir la ref, l’inventaire et les chemins d’exécution prouvés.
2. Établir les actifs, adversaires, privilèges et frontières Windows.
3. Sélectionner un très petit ensemble de capacités avec chaîne de preuve complète.
4. Définir projection d’état, contrat et sémantique de concurrence indépendamment du transport.
5. Comparer HTTP loopback et pipe nommé contre ce contrat et ce modèle de menace.
6. Évaluer les dépendances seulement après sélection du transport.
7. Définir POC, tests et critères de sortie.

# 4. État réel du dépôt et limites de l’inspection

## Ref et structure

**Fait** — Ref analysée : branche `main`, commit `579b4f1e3628f1b191e8806113106fbe1bc35511`. Les autres branches visibles comprennent notamment `claude/menu-black-display-bug-5ihcov`, `feat/vue-compacte-proportions-dpi`, `fix/diag-flash-apres-ban` et `snapshot/2026-08-30`; elles ne font pas partie de cette analyse.

**Fait** — La racine contient `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `build.rs`, `rebuild.ps1`, `.cargo/`, `.github/`, ainsi que des documents de conception, de planification et recette : `README.md`, `PLAN-A1.md`, `MEMO-DECISIONS-A1.md`, `SYNTHÈSE-DESIGN.md`, `DOC-RECETTE-A1.md` et `claudedesign.md`. Depuis le 2026-10-25, ces cinq documents de chantier sont dans [`docs/interne/`](../../interne/).

**Fait** — La CI comporte au moins `.github/workflows/ci.yml` et `.github/workflows/release.yml`. Leur contenu effectif, la politique de clippy et les commandes exactes exécutées n’ont pas été rendus disponibles dans les retours d’inspection reçus.

**Fait** — Le dépôt contient `deny.toml` et `Cargo.lock`, ce qui indique l’existence d’un mécanisme potentiel de gouvernance des dépendances et d’un verrouillage de versions. Les règles effectives de `deny.toml`, les dépendances déclarées dans `Cargo.toml` et le MSRV défini par `rust-toolchain.toml` restent à vérifier ligne par ligne avant toute recommandation de crate ACP.

## Cartographie observée

| Domaine apparent | Fichiers observés | Lecture ACP prudente |
|---|---|---|
| Démarrage et orchestration | `src/main.rs` (35 056 octets), `src/amorce.rs`, `src/startup.rs`, `src/extinction.rs` | **Fait** — Le dépôt sépare au moins partiellement amorçage, startup et extinction. **Hypothèse** — Ces modules contiennent les bons points d’intégration du lifecycle ACP ; les symboles doivent être inspectés. |
| État et persistance | `src/state.rs` (22 483), `src/config.rs` (61 543), `src/paths.rs`, `src/journal.rs`, `src/diag.rs` | **Fait** — État, config, chemins, journalisation et diagnostic existent comme modules distincts. **Hypothèse** — Les formats correspondent à `config.json`/`state.json` et sont adaptés à une projection ACP ; aucune conclusion de format ne peut être retenue sans contenu. |
| Média et vidéo | `src/video.rs` (43 869), `src/mpv_integrite.rs`, `src/app_media/`, `src/app_media_state.rs`, `src/wallpaper.rs`, `src/workerw.rs` | **Fait** — La vidéo et un contrôle d’intégrité mpv sont des zones explicites du code. **Hypothèse** — `video.rs` contient l’IPC nommé ou les commandes pause/stop ; à confirmer par symboles et appelants. |
| Rotation | `src/rotation.rs` (33 824), `src/app_rotation.rs`, `src/refresh.rs` | **Fait** — La rotation possède des modules domaine/app séparés au moins nominalement. **Hypothèse** — Une commande « média suivant » ou activation de rotation existe ; il faut prouver son point d’entrée. |
| Profils | `src/profil.rs`, `src/app_profils.rs` | **Fait** — Le concept de profil est implémenté dans au moins deux modules. **Hypothèse** — Le changement de profil est déjà encapsulé dans un cas d’usage réemployable. |
| Favoris et historique | `src/favoris.rs`, `src/historique.rs`, `src/historique_session.rs`, `src/app_historique.rs`, `src/app_review.rs` | **Fait** — Favoris et historique sont présents. **Hypothèse** — Il existe des commandes métier sûres pour leur mutation ; ne pas le supposer. |
| UI et tray | `src/ui.rs`, `src/app_interface.rs`, `src/ui_central.rs`, `src/ui_bas/`, `src/ui_parametres/`, `src/tray/`, `src/window.rs` | **Fait** — L’interface est répartie entre UI, fenêtre, zones centrales/basses/paramètres et tray. **Hypothèse** — Les actions tray/hotkeys sont les meilleures sources pour dériver des use cases applicatifs, pas les sources à exposer directement. |
| Hotkeys et instance | `src/hotkeys.rs`, `src/instance.rs` | **Fait** — Des modules dédiés existent pour hotkeys globales et instance unique. **Hypothèse** — `instance.rs` fournit le mécanisme de synchronisation ou de signalement de seconde instance ; son protocole reste inconnu. |
| Sources et fichiers | `src/folders.rs`, `src/scanner.rs`, `src/shellops.rs` | **Fait** — Vitral gère des dossiers, un scan et des opérations shell. **Recommandation** — Toute exposition ACP générique de ces primitives doit être explicitement exclue, même si des fonctions existent. |
| Écrans et plein écran | `src/plein_ecran.rs`, `src/sonde_plein_ecran.rs` | **Fait** — La détection/gestion du plein écran est une responsabilité explicite. **Hypothèse** — Il existe un inventaire stable d’écrans utilisable par ACP ; à vérifier dans les types et l’API d’application. |
| Mise à jour | `src/app_update/` | **Fait** — Un domaine ou flux de mise à jour existe. **Recommandation** — Il est hors périmètre ACP POC/MVP, sauf besoin produit explicite et modèle d’autorisation renforcé. |

## Limites d’inspection

**Fait** — Les appels de récupération de `Cargo.toml` et `src/main.rs` ont retourné une confirmation de téléchargement, mais pas leur contenu textuel dans les résultats exploitables de cette session. Il est donc impossible de citer des symboles, signatures, dépendances, appels ou extraits de ces fichiers sans les inventer.

**Fait** — Les recherches GitHub de `fn next` et `mpv` ont retourné zéro résultat avec `incomplete_results: true`. Ce résultat ne démontre ni l’absence de « média suivant » ni l’absence d’intégration mpv ; il est insuffisant et ne doit pas être traité comme une preuve négative.

**Fait** — Aucun module explicitement nommé `acp`, `api`, `http`, `mcp`, `mqtt`, `server` ou `transport` n’apparaît dans l’arborescence `src/` obtenue. Cela constitue un indicateur structurel, mais pas une preuve exhaustive d’absence de serveur ou pipe, car `main.rs`, `video.rs`, sous-modules et dépendances doivent être lus.

**Décision à valider** — Avant tout livrable d’implémentation, il faut effectuer une lecture effective et traçable de :

- `Cargo.toml`, `rust-toolchain.toml`, `deny.toml`, `Cargo.lock`
- `.github/workflows/ci.yml` et `.github/workflows/release.yml`
- `src/main.rs`, `src/amorce.rs`, `src/startup.rs`, `src/extinction.rs`, `src/instance.rs`
- `src/state.rs`, `src/config.rs`, `src/paths.rs`, `src/journal.rs`, `src/diag.rs`
- `src/video.rs`, `src/mpv_integrite.rs`, `src/wallpaper.rs`, `src/workerw.rs`
- `src/rotation.rs`, `src/app_rotation.rs`, `src/refresh.rs`
- `src/profil.rs`, `src/app_profils.rs`, `src/favoris.rs`, `src/folders.rs`, `src/scanner.rs`
- `src/hotkeys.rs`, `src/tray/**`, `src/ui.rs`, `src/window.rs`, `src/app_interface.rs`
- `README.md`, et dans [`docs/interne/`](../../interne/) : `PLAN-A1.md`, `MEMO-DECISIONS-A1.md`, `SYNTHÈSE-DESIGN.md`, `DOC-RECETTE-A1.md`, `claudedesign.md`.

# 5. Inventaire intentions → capabilities

**Fait** — Le tableau ci-dessous distingue strictement l’existence nominale d’un domaine dans l’arborescence de la preuve complète d’une capability. Aucun élément n’est autorisé en POC/MVP tant que les colonnes « appelants », « préconditions », « effet » et « résultat observable » n’ont pas été confirmées dans le code.

| Intention utilisateur | `capability.id` candidate | Fichiers/modules/types/méthodes observés | Appelants observés | Préconditions | Effet | Résultat stable observable | Idempotence | Concurrence | Erreurs possibles | Statut |
|---|---|---|---|---|---|---|---|---|---|---|
| Lecture d’état | `vitral.state.get` | **Fait** — `src/state.rs`, `src/config.rs`, `src/app_media_state.rs`, `src/app_rotation.rs`, `src/app_profils.rs` existent. | **Fait** — Aucun appelant/symbole exploitable n’a été inspecté. | **Hypothèse** — Instance principale vivante. | **Hypothèse** — Projection en lecture seule. | **Hypothèse** — Instantané ACP stable avec `instance_id` et `state_revision`. | **Recommandation** — Oui, lecture idempotente. | **Hypothèse** — Snapshot cohérent requis. | **Recommandation** — `unavailable`, `internal_error` redacted. | Incertain |
| Arrêt vidéo | `video.playback.set_running` avec `running: false` | **Fait** — `src/video.rs`, `src/mpv_integrite.rs`, `src/wallpaper.rs` existent. | Non observé. | Non démontrées : vidéo active, mpv disponible, écran cible éventuel. | Non démontré. | Non démontré. | **Recommandation** — seulement si l’opération réelle peut être normalisée en set explicite. | Non démontrée. | Non démontrées. | Incertain |
| Pause/reprise vidéo | `video.playback.set_paused` | **Fait** — Domaine vidéo présent via `src/video.rs`. | Non observé. | Non démontrées. | Non démontré. | Non démontré. | **Recommandation** — idempotente uniquement si le moteur expose état réel et positionnement explicite. | Non démontrée. | Non démontrées. | Incertain |
| Média suivant | `rotation.advance` | **Fait** — `src/rotation.rs`, `src/app_rotation.rs`, `src/refresh.rs` existent. | Non observé. | Non démontrées : source sélectionnable, liste non vide, mode rotation actif ou non. | Non démontré. | Non démontré : média courant / révision modifiée. | **Hypothèse** — probablement non idempotente ; une retry peut avancer deux fois. | Non démontrée. | Non démontrées. | Incertain |
| Changement de profil | `profile.set_active` | **Fait** — `src/profil.rs` et `src/app_profils.rs` existent. | Non observé. | Non démontrées : ID stable, profil existant, vidéo/rotation compatible. | Non démontré. | Non démontré : profil actif ACP projeté. | **Recommandation** — candidate idempotente si l’ID est stable et si appliquer le profil ne génère pas systématiquement des effets secondaires non déterministes. | Non démontrée. | Non démontrées. | Incertain |
| Lecture des favoris | `favorites.list` | **Fait** — `src/favoris.rs` existe. | Non observé. | Non démontrées. | Non démontré. | Non démontré. | **Recommandation** — lecture idempotente. | Non démontrée. | Non démontrées. | Incertain |
| Ajouter/retirer un favori | `favorites.set_membership` | **Fait** — `src/favoris.rs` existe. | Non observé. | Non démontrées : identité média stable, persistance, média connu. | Non démontré. | Non démontré. | **Recommandation** — à préférer à un toggle seulement si l’app possède déjà une sémantique métier stable. | Non démontrée. | Non démontrées. | Incertain |
| Lecture des sources | `sources.list` | **Fait** — `src/folders.rs`, `src/scanner.rs` existent. | Non observé. | Non démontrées. | Non démontré. | Non démontré. | **Recommandation** — lecture idempotente. | Non démontrée. | Non démontrées. | Incertain |
| Gestion des sources/dossiers | Aucun candidat POC/MVP | **Fait** — `src/folders.rs`, `src/scanner.rs`, `src/shellops.rs` existent. | Non observé. | Sans objet. | Sans objet. | Sans objet. | Sans objet. | Sans objet. | Chemins arbitraires, scan long, divulgation filesystem, opérations shell. | Hors périmètre ACP |
| Lecture des écrans | `displays.list` | **Fait** — `src/plein_ecran.rs`, `src/sonde_plein_ecran.rs`, `src/window.rs`, `src/workerw.rs` existent. | Non observé. | Non démontrées : API d’inventaire stable, confidentialité des métadonnées. | Non démontré. | Non démontré. | **Recommandation** — lecture idempotente. | Non démontrée. | Non démontrées. | Incertain |
| Activation de l’application | Aucun nom retenu | **Fait** — `src/window.rs`, `src/tray/`, `src/ui.rs` existent. | Non observé. | Le sens métier n’est pas défini. | Non démontré. | Non démontré. | Non qualifiable. | Non démontrée. | Non démontrées. | Absent |
| Activer/désactiver rotation | `rotation.set_enabled` | **Fait** — `src/rotation.rs` et `src/app_rotation.rs` existent. | Non observé. | Non démontrées : distinction avec pause vidéo / plein écran / mode dégradé. | Non démontré. | Non démontré. | **Recommandation** — candidate POC idéale seulement si une mutation explicite et un état booléen canonique existent. | Non démontrée. | Non démontrées. | Incertain |
| Accès aux réglages bruts | Aucun | **Fait** — `src/config.rs` existe et est très volumineux. | Sans objet. | Sans objet. | Sans objet. | Sans objet. | Sans objet. | Sans objet. | Risque de contournement des invariants métier et compatibilité cassée. | Hors périmètre ACP |
| Fichiers arbitraires / shell / PowerShell | Aucun | **Fait** — `src/shellops.rs` existe, ce qui rend la frontière particulièrement importante. | Sans objet. | Sans objet. | Sans objet. | Sans objet. | Sans objet. | Sans objet. | Exécution arbitraire, exfiltration, escalade par chaîne de confiance. | Hors périmètre ACP |
| Mise à jour de l’application | Aucun POC/MVP | **Fait** — `src/app_update/` existe. | Non observé. | Non démontrées. | Non démontré. | Non démontré. | Non qualifiable. | Non démontrée. | Changement de binaire, élévation, téléchargement. | Hors périmètre ACP |

**Recommandation** — Pour le POC, la seule sélection acceptable est :

- `vitral.state.get`, **si et seulement si** une projection cohérente et propriétaire est prouvée.
- Une unique commande `set_*`, potentiellement `rotation.set_enabled` ou `profile.set_active`, **uniquement** si l’inspection démontre un cas d’usage central déjà appelé par l’UI/tray/hotkeys, avec état final observable et sémantique idempotente.

**Recommandation** — `rotation.advance` ne doit pas entrer dans le POC. Même si le comportement est confirmé, il est intrinsèquement non idempotent : une déconnexion après traitement peut induire un retry client et deux avancements. Il nécessite une sémantique d’idempotence supplémentaire, par exemple une clé client conservée dans un cache borné, ce qui est disproportionné pour le POC.

# 6. Règles Rust et collaboration IA à conserver

| Règle | Statut | Application pratique ACP |
|---|---|---|
| DTO externes séparés des types internes | **Recommandation** | `acp_contract` ne dépend pas de la sérialisation de `config.rs` ou `state.rs`. Les conversions sont explicites à une frontière unique. |
| Capabilities sans primitives | **Recommandation** | Pas de `run_command`, `execute_powershell`, `read_file`, `write_json`, `set_config`, `mpv.command`, `set_path` ni `invoke_hotkey`. |
| Modules orientés responsabilité | **Recommandation** | Prévoir, si nécessaire : `contract`, `dispatch`, `state_projection`, `authorization`, `audit`, `transport`, `lifecycle`. Aucun `manager.rs` ou `utils.rs` ACP. |
| Taille de fichiers | **Recommandation** | 200–500 lignes visées ; revue de découpage à partir de 600 ; plafond strict 800 lignes. Les gros modules existants — notamment `src/config.rs` et `src/video.rs` — ne justifient pas d’ajouter un nouveau bloc monolithique. |
| Async et partage d’état | **Recommandation** | Aucun runtime async par défaut. Le transport doit déléguer au propriétaire applicatif ; aucun handler réseau ne manipule directement l’état GUI mutable. |
| Invariants de concurrence | **Recommandation** | Documenter : qui possède l’état canonique, qui incrémente `state_revision`, où les commandes sont sérialisées, et quels I/O sont interdits sur le thread UI/tray. |
| Pas de panics aux frontières | **Recommandation** | Toute entrée ACP est validée ; les erreurs sont converties vers un vocabulaire stable. Éviter `unwrap`, `expect`, indexation non vérifiée et panics dans transport, parsing, auth, audit et dispatch. |
| Dépendance justifiée | **Décision à valider** | Avant crate serveur/pipe, produire la fiche exigée : rôle, options rejetées, licence, MSRV, cible Windows, taille, maintenance, sécurité, impact binaire et retrait. |
| Tests avant évolution | **Recommandation** | Définir la commande CI réelle après lecture de `.github/workflows/ci.yml`, puis exiger formatage, clippy selon politique explicite, tests unitaires, intégration et non-régression. |
| Changements IA minimaux | **Recommandation** | Une unité de travail ACP = une frontière claire, une intention, tests associés. Pas de migration de persistance, renommage global, changement de runtime ni nettoyage de code non lié. |
| Preuve avant abstraction | **Recommandation** | Chaque handler ACP doit citer le cas d’usage central existant qu’il appelle. S’il n’existe pas, créer d’abord un cas d’usage applicatif minimal et testé ; ne pas appeler l’UI. |

# 7. Conception ACP améliorée

## Frontières minimales

| Frontière | Responsabilité | Interdictions |
|---|---|---|
| Domaine Vitral | Règles fondamentales sur média, rotation, profil, favoris, écrans et transitions. | Ne connaît ni HTTP, ni pipe, ni token, ni JSON ACP. |
| Application Vitral | Cas d’usage déjà partagés ou extraits de l’UI/tray/hotkeys ; impose préconditions et effets. | Ne dépend pas des DTO ACP, ne lit pas directement une requête réseau. |
| ACP core | Valide capability/paramètres, autorise, applique préconditions, appelle le cas d’usage, fabrique réponse et erreurs stables. | Ne lit ni `config.json` brut ni `state.json` brut ; ne parle pas à mpv directement ; ne manipule pas la fenêtre. |
| Projection d’état | Fabrique un snapshot externe minimal à partir de l’état applicatif autorisé. | Ne sérialise pas les structures internes ou fichiers de persistance. |
| Transport | Décode, limite, authentifie au niveau transport, transmet vers ACP core, encode et applique timeouts. | N’implémente aucune règle métier. |
| Infrastructure | Pipe/HTTP, stockage de secret, audit, threads de fond, sockets, ACL/DACL. | Ne choisit pas les transitions métier. |
| UI/tray/hotkeys | Déclenchent les mêmes cas d’usage applicatifs que l’ACP. | Ne constituent jamais un protocole externe et ne sont jamais pilotés par faux clics. |
| Adaptateurs futurs | MCP, Home Assistant, MQTT, voix ; traduisent leur protocole vers le contrat ACP. | N’accèdent jamais au domaine ou au transport local interne autrement que comme clients ACP. |

## Contrat transport-neutre minimal

**Recommandation** — Le contrat POC doit rester volontairement petit, avec une représentation JSON seulement au niveau du transport :

| Élément | Politique proposée |
|---|---|
| Version | `protocol_version` obligatoire, version majeure initiale `1`. Toute incompatibilité majeure retourne `unsupported_protocol_version`. |
| Corrélation | `request_id` opaque fourni par le client ou généré par le serveur ; valeur redacted/contrôlée dans l’audit ; utilisé pour l’observabilité, jamais comme déduplication. |
| Capability | Nom stable en namespace, par exemple `vitral.state.get` ou `rotation.set_enabled`, seulement après preuve code. |
| Paramètres | Objet fermé, avec allowlist de champs, types et bornes. Champs inconnus rejetés afin d’éviter une extension silencieuse dangereuse. |
| Réponse succès | `ok: true`, `request_id`, `instance_id`, `state_revision`, `result`. Pas de types internes, chemins locaux ou config brute. |
| Réponse erreur | `ok: false`, `request_id`, `error.code`, `error.retryable`, éventuellement `error.conflict_revision`. Aucun chemin, secret, stack trace, commande mpv ou détail système. |
| Erreurs initiales | `invalid_request`, `unsupported_protocol_version`, `unknown_capability`, `invalid_parameters`, `unauthenticated`, `forbidden`, `precondition_failed`, `state_conflict`, `unavailable`, `busy`, `timeout`, `internal_error`. |
| Retry | Les lectures et `set_*` peuvent être retriées si la réponse est inconnue ; les opérations non idempotentes ne sont pas proposées en POC. `retryable` est indicatif, jamais une permission de rejouer aveuglément. |
| Idempotence | Une clé `idempotency_key` est différente de `request_id`. Elle est absente du POC si seules lecture et commande `set_*` existent. |
| Conflit | `expected_state_revision` facultatif seulement pour les écritures qui ont besoin d’un compare-and-set. Un mismatch retourne `state_conflict` sans effet. |
| Commandes longues | Absentes en POC. Ne créer une ressource job qu’après preuve qu’une capability métier ne peut pas répondre dans le budget de timeout et doit survivre à une déconnexion. |

## Projection d’état ACP

**Recommandation** — Définir une projection strictement orientée contrôle, pas une image complète du stockage :

| Champ potentiel | Statut | Justification |
|---|---|---|
| `instance_id` | Recommandation | Identifie une exécution précise de Vitral ; aide les clients à détecter un redémarrage. |
| `state_revision` | Recommandation | Compteur monotone en mémoire pour les snapshots et préconditions. |
| `availability` | Recommandation | Exprime seulement les domaines réellement contrôlables, par exemple `ready`, `degraded`, `stopping`, après preuve de ces états. |
| `rotation` | Hypothèse | À exposer seulement après confirmation du modèle de rotation existant et de ses invariants. |
| `active_profile` | Hypothèse | À exposer seulement si le profil actif possède une identité externe stable non fondée sur un chemin. |
| `current_media` | Hypothèse | À limiter à un identifiant opaque ou un libellé sûr ; ne pas divulguer de chemin local par défaut. |
| `video` | Hypothèse | À exposer seulement si pause/lecture/arrêt sont états canoniques réellement disponibles. |
| `display_summary` | Hypothèse | À exposer seulement si l’application a déjà une représentation stable, sans fuite de données inutiles. |
| Configuration brute | Hors périmètre | `config.json`, réglages non filtrés et formats internes n’appartiennent pas au contrat. |
| Historique complet | Hors périmètre POC | Peut exposer des chemins, noms de fichiers et informations privées ; besoin produit à démontrer. |

## `instance_id` et `state_revision`

**Recommandation** — À chaque démarrage réussi de l’instance principale, générer un nouvel `instance_id` opaque en mémoire. Il ne doit pas être un nom d’utilisateur, PID, chemin ou identifiant matériel.

**Recommandation** — `state_revision` est un entier monotone en mémoire, incrémenté atomiquement dans le propriétaire applicatif après toute mutation ACP-visible réellement aboutie. Le snapshot associé à une réponse doit contenir la révision post-opération.

**Recommandation** — Après redémarrage, `instance_id` change et `state_revision` peut redémarrer à zéro ou un. Un client qui constate un nouvel `instance_id` doit invalider toute précondition ou cache de l’ancienne instance.

**Recommandation** — Ne pas faire persister la révision dans `state.json` au POC : cela crée une dépendance de compatibilité et de crash recovery sans valeur démontrée. La persistance pourra être évaluée plus tard seulement si un client a besoin de détecter une continuité inter-redémarrage.

## Autorisation minimale

**Recommandation** — Commencer avec deux scopes conceptuels :

| Scope | Capabilities admissibles |
|---|---|
| `read` | `vitral.state.get` et futures lectures explicitement approuvées |
| `control` | Une petite allowlist de mutations réversibles/idempotentes réellement prouvées |

**Recommandation** — Ne pas créer `admin` ou `dangerous` au POC. Ces scopes n’ont de sens que lorsqu’une capability administrative réelle est retenue, ce qui n’est pas le cas dans le périmètre actuel.

## Confirmation humaine

**Recommandation** — Le POC et le MVP initial ne doivent déclencher aucune confirmation tray pour `read` ni pour `control` ordinaire déjà autorisé.

**Recommandation** — Réserver une éventuelle confirmation future à :

- changement de politique de sécurité ;
- émission, révocation ou export d’un secret ;
- extension d’autorisation ;
- opération à effet durable et difficilement réversible ;
- commande administrative qui n’est pas nécessaire aux automatisations courantes.

**Recommandation** — Une demande de confirmation ne doit jamais bloquer synchroniquement la boucle UI/tray ou laisser une connexion ACP en attente. Hors POC, elle doit être modélisée par un statut asynchrone explicite ou refusée.

## Audit JSONL

| Sujet | Politique recommandée |
|---|---|
| Événements | Démarrage/arrêt ACP, acceptation/refus auth, capability, résultat, code d’erreur, durée, `request_id` réduit ou hashé si nécessaire, `instance_id`, identité transport autorisée si elle est sûre. |
| Allowlist | Journaliser uniquement les champs explicitement choisis. Par défaut, ne jamais journaliser payload brut. |
| Redaction | Ne jamais écrire token, header autorisation, secret, chemin local, URI complet, contenu de fichier, variables d’environnement, stack trace ni commande mpv brute. |
| Exécution | Écriture hors thread UI/tray, avec file bornée et stratégie de perte documentée. |
| POC | Audit best-effort non bloquant, rotation simple ou taille maximale de fichier, absence de payload. |
| MVP | Rotation bornée, rétention documentée, test de saturation/disque plein, compteur de pertes et diagnostic redacted. |
| Échec audit | L’échec ne doit pas bloquer la commande POC ; produire un indicateur de santé interne. Toute politique fail-closed future doit être une décision de sécurité explicite. |

## Lifecycle

**Recommandation** — Le serveur ACP ne démarre qu’après disponibilité du propriétaire applicatif auquel il délègue les commandes. S’il ne peut pas s’initialiser, Vitral doit rester utilisable comme application desktop ; l’ACP est annoncé indisponible sans empêcher la rotation ou l’UI.

**Recommandation** — À l’arrêt, le transport cesse d’accepter des requêtes, les requêtes en cours reçoivent un délai borné, puis le worker est arrêté sans bloquer le thread UI/tray. Aucun arrêt ne doit laisser un pipe/socket publiquement accessible ou un secret imprimé dans les diagnostics.

```mermaid
flowchart LR
    C[Client local autorisé] --> T[Transport ACP]
    T --> A[Authentification et limites]
    A --> D[ACP dispatch]
    D --> Z[Autorisation read/control]
    Z --> P[Validation paramètres et préconditions]
    P --> U[Cas d'usage application Vitral]
    U --> S[Projection état ACP]
    S --> T
    D --> J[Audit redacted asynchrone]
    U -. jamais accès direct .-> T
    T -. jamais accès brut .-> F[config.json / state.json / IPC mpv]
```

# 8. Comparaison et recommandation de transport

## Modèle de menace préalable

| Adversaire / situation | Capacité | Ce que le transport peut protéger | Limite incontournable |
|---|---|---|---|
| Processus non privilégié, même compte Windows | Peut tenter de se connecter à un endpoint local et de lire des fichiers accessibles à l’utilisateur. | Named pipe avec DACL et contrôle d’identité ; token secret contre un processus qui ne possède pas le token. | Un token stocké dans un fichier lisible par le même utilisateur est récupérable par ce processus. |
| Malware sous le même compte | Peut lire mémoire/fichiers utilisateur, injecter dans le processus, intercepter ou appeler l’API en tant qu’utilisateur. | Très peu : limites de protocole, réduction d’exposition, audit postérieur. | Ni token local, ni loopback, ni ACL au SID du même utilisateur ne constituent une barrière contre un malware exécuté sous ce même compte. |
| Autre compte Windows, même PC | Peut tenter pipe/socket mais ne partage pas nécessairement droits/secret. | DACL du pipe limitée au SID de l’utilisateur/session ; stockage DPAPI lié à l’utilisateur ; HTTP lié à loopback avec token robuste. | Une mauvaise ACL, un secret exposé ou des droits administratifs changent la situation. |
| Autre session Windows | Peut être un autre utilisateur ou le même utilisateur dans une autre session. | Named pipe : ACL SID et éventuellement vérification de session du client si l’API Windows le permet et si le besoin le justifie. | Le SID peut être le même entre sessions ; la politique inter-session doit être explicitement définie. |
| Processus élevé par UAC | Peut avoir des privilèges supplémentaires, mais pas nécessairement l’identité utilisateur d’une autre session. | L’intégrité/UAC ne remplace pas une autorisation ACP. | Un design qui exige élévation pour ACP complique l’UX et ne protège pas contre l’administrateur. |
| Administrateur local | Peut lire, déboguer, modifier, injecter ou prendre possession de ressources locales. | Aucune protection forte attendue de l’ACP local. | L’admin local est hors barrière de sécurité de ce POC ; le document doit l’indiquer explicitement. |
| Exposition réseau accidentelle | Un bind à `0.0.0.0`, `::`, proxy, firewall ou configuration erronée rend le service joignable. | HTTP : bind explicite `127.0.0.1`, décision IPv6 explicite, tests de non-LAN. Pipe : pas de socket TCP à écouter. | Une erreur d’implémentation ou de configuration peut recréer l’exposition pour HTTP. |
| Fuite de secret | Logs, captures, URI, fichiers config, diagnostics, historiques shell. | Redaction, absence de token dans query string, stockage protégé, rotation/révocation. | Une fois le secret exfiltré sous le même compte, l’authentification par token ne distingue plus l’attaquant du client légitime. |

## Comparaison

| Critère | HTTP loopback | Named pipe JSON | Conclusion ACP |
|---|---|---|---|
| Sécurité locale Windows | **Hypothèse** — Nécessite un token et bind strict ; l’OS ne fournit pas une identité cliente HTTP directement exploitable dans l’application. | **Hypothèse** — Peut s’appuyer sur ACL/DACL et, selon implémentation, identité du client Windows. | **Recommandation** — Avantage pipe pour une barrière inter-utilisateur Windows. |
| Authentification et autorisation | Token bearer simple pour Python/PowerShell, mais secret à gérer. | DACL/identité peuvent réduire le besoin d’un token ; scopes restent applicatifs. | **Décision à valider** — Déterminer si l’identité pipe suffit pour POC ou si un token apporte une valeur supplémentaire démontrée. |
| ACL et identité client | Peu naturel au niveau HTTP. | Natif Windows, mais demande une implémentation correcte du descripteur de sécurité et des cas sessions. | **Recommandation** — Favorable au pipe si la maintenance Windows native est acceptable. |
| Exposition réseau | Risque réel en cas de bind erroné ; nécessiter `127.0.0.1` et une décision IPv6 explicite, idéalement aucun bind sur `::`. | Pas de bind TCP/IP, donc risque LAN nettement plus faible. | **Recommandation** — Avantage pipe. |
| Ergonomie PowerShell/Python | Excellente : outils HTTP standards, tests simples. | Bonne mais moins universelle ; nécessite client Windows pipe ou bibliothèque dédiée. | **Recommandation** — Avantage HTTP pour prototypage client. |
| MCP / Home Assistant futurs | Très facile à consommer si plus tard exposé via un adaptateur local ; ne signifie pas LAN. | Adaptateur dédié requis mais parfaitement possible. | **Recommandation** — Ne pas choisir HTTP seulement pour des intégrations futures non incluses. |
| Débogage et supervision | Très pratique avec clients HTTP, mais ne jamais afficher token dans URL/logs. | Plus spécialisé ; nécessite outil de diagnostic dédié ou client de test. | **Recommandation** — HTTP plus confortable, pipe plus maîtrisé. |
| Dépendances Rust/runtime | Souvent implique HTTP parser/serveur et possiblement async runtime selon crate. | Peut utiliser API Windows/abstraction pipe ; peut aussi exiger crates et gestion I/O Windows spécifique. | **Fait** — Impossible de mesurer le coût réel sans lecture de `Cargo.toml`, toolchain et dépendances actuelles. |
| Démarrage et instance unique | Port collision possible ; port aléatoire ou fixe implique discovery sécurisé. | Nom de pipe doit être unique et géré avec instance unique ; collision explicite. | **Hypothèse** — Le module `src/instance.rs` peut fournir un précédent ; à vérifier. |
| Résilience | Limites connexions, timeout, body max, slowloris à traiter ; gestion IPv4/IPv6. | Taille de message, framing, connexions lentes, instance déconnectée à traiter. | Égalité : les deux demandent bornes et timeouts explicites. |
| Surface d’attaque | Parser HTTP, méthodes, headers, routage, écoute réseau loopback. | Parser JSON + framing pipe + sécurité Windows. | Pipe réduit l’exposition réseau ; HTTP réduit le code client. |
| Maintenance et testabilité | Tests d’intégration simples et multi-langages. | Tests Windows-spécifiques indispensables ; excellente cohérence avec le produit Windows. | Dépend du niveau de support multiplateforme attendu ; Vitral semble Windows-centré, à confirmer par manifests et CI. |

## Recommandation de transport

**Décision à valider** — Aucun transport ne doit être irréversiblement retenu avant lecture de `Cargo.toml`, `rust-toolchain.toml`, CI, `src/instance.rs` et du lifecycle effectif dans `src/main.rs`. Cette analyse ne dispose pas de la liste réelle de crates ni des modèles de thread déjà utilisés.

**Recommandation conditionnelle POC** — Préférer un **pipe nommé JSON Windows** si l’inspection confirme :

- Vitral est intentionnellement Windows-only ;
- les APIs/crates Windows nécessaires sont déjà présentes ou ajoutables sans runtime async lourd ;
- le module `instance.rs` possède un modèle de nommage/session/lifecycle réutilisable ;
- une DACL restrictive au SID de l’utilisateur est implémentable et testable ;
- l’équipe accepte un petit client de test Python/PowerShell spécifique aux pipes.

Cette recommandation réduit le risque d’exposition LAN accidentelle et permet une sécurité Windows plus naturelle entre comptes. Elle ne protège toutefois **pas** contre le malware exécuté sous le même compte.

**Recommandation conditionnelle MVP** — Conserver le pipe nommé comme transport MVP si les clients réels sont scripts locaux, assistants locaux et adaptateurs locaux. Un passage vers HTTP n’est justifié que si un besoin démontré exige un écosystème HTTP local plus large et si le coût de migration est analysé.

**Recommandation** — Ne pas faire une migration POC pipe → MVP HTTP par confort présumé. Elle implique au minimum : discovery d’endpoint/port, modèle IPv4/IPv6, tests de non-exposition LAN, stratégie token, anti-fuite d’URL/header, nouvelles limites connexions/body, tests clients, audit différent et surface de sécurité accrue. Le contrat ACP doit être transport-neutre pour que ce changement reste possible, mais sa possibilité ne le rend pas gratuit.

**Hypothèse** — HTTP loopback peut être un bon POC seulement si la priorité absolue est l’ergonomie des scripts Python/PowerShell et si le projet accepte explicitement le coût du token, du bind strict `127.0.0.1`, de l’absence d’écoute `::`, des tests réseau et d’une politique de secret. Sans ces garanties, il n’est pas un raccourci sûr.

```mermaid
flowchart TB
    subgraph UserSession["Session Windows de l'utilisateur"]
      Client[Scripts / assistant local]
      ACP[ACP Vitral]
      Client --> ACP
    end

    subgraph VitralTrusted["Processus Vitral"]
      Core[ACP core]
      App[Cas d'usage applicatifs]
      Store[Config / state internes]
      Mpv[mpv IPC interne]
      Core --> App
      App --> Store
      App --> Mpv
    end

    ACP --> Core

    OtherUser[Autre compte / session] -. DACL ou token selon transport .-> ACP
    LAN[LAN / Internet] -. interdit : aucun bind LAN .-> ACP
    Malware[Même compte : malware] -. peut potentiellement lire/injecter/appeler .-> ACP
    Admin[Administrateur local] -. hors garantie de sécurité .-> ACP

    Adapter[MCP / HA / MQTT / voix futurs] --> Client
```

# 9. Périmètre POC, MVP et après-MVP

| Phase | Inclus | Exclus | Condition de passage |
|---|---|---|---|
| Phase 0 — inventaire | **Fait** — Inspection de la ref et des modules. **Recommandation** — Matrice de preuves, modèle de menace, choix des capacités, contrat abstrait, décision transport/dépendances. | Tout code, toute migration, toute branche, toute issue ou PR. | Chaque capability candidate a une chaîne code complète et les décisions humaines sont enregistrées. |
| POC | Un transport unique ; `vitral.state.get` si projection prouvée ; une unique commande `set_*` démontrée ; authentification minimale proportionnée au transport ; erreur structurée ; audit redacted non bloquant ; limites taille/timeout ; tests essentiels. | LAN, cloud, MCP, MQTT, HA, voix, tray confirmation, jobs/tâches longues, exécution shell, accès arbitraire fichiers, config brute, gestion sources/dossiers. | Tests de contrat, auth, non-exposition/ACL, instance unique et non-blocage UI satisfaits. |
| MVP | Trois à cinq capabilities **démontrées**, préférablement lectures et `set_*` réversibles ; lifecycle complet ; scopes `read`/`control` ; audit JSONL avec rotation/rétention ; contrat documenté ; tests d’intégration et de concurrence ; comportement dégradé. | Admin générique, dangereux, LAN, cloud, MCP/HA/MQTT intégrés au core, filesystem arbitraire, task engine général. | Retour d’usage local prouvant besoin d’adaptateurs et stabilité du contrat. |
| Après-MVP | Adaptateurs MCP, Home Assistant, MQTT, voix, seulement comme clients/traducteurs du contrat ACP stable ; capabilities additionnelles soumises à preuve et revue menace. | Accès direct de ces adaptateurs au domaine, à mpv, au stockage ou à l’UI. | Besoin produit, modèle de menace révisé, stratégie de distribution et support définis. |

**Recommandation** — Le POC doit prioriser une seule question : « un client local autorisé peut-il lire une projection sûre de l’état et exécuter une commande métier idempotente sans contourner l’application, sans bloquer l’UI et sans ouvrir une nouvelle surface réseau ? »

# 10. Risques de sécurité et de fiabilité

| Risque | Niveau | Conséquence | Mitigation |
|---|---:|---|---|
| Exposition LAN accidentelle d’un serveur HTTP | Élevé | Contrôle potentiellement accessible depuis le réseau local ou au-delà selon pare-feu/proxy. | Pipe nommé prioritaire ou bind HTTP strict `127.0.0.1`, aucune écoute IPv6 non désirée, test automatisé de non-bind LAN. |
| Faux sentiment de sécurité du token local | Élevé | Malware sous le même compte récupère le token ou appelle l’ACP avec les droits utilisateur. | Documenter la limite explicitement ; réduire les capabilities ; DACL/ACL ; stockage protégé ; redaction ; pas de promesse de protection contre same-user malware. |
| Contournement des invariants via JSON/config | Bloquant | Corruption de persistance, incompatibilités, état UI incohérent, action non validée. | Projection read-only ; mutations exclusivement par cas d’usage métier ; aucun `set_config`. |
| Contournement via mpv IPC brut | Bloquant | État vidéo désynchronisé, commandes arbitraires mpv, fuite de détails internes. | ACP ne parle jamais directement à mpv ; uniquement application/domain Vitral. |
| Commande non idempotente rejouée | Élevé | Avance deux médias, bascule deux fois, duplication d’effet après timeout/déconnexion. | POC exclusivement lecture + `set_*`; clés d’idempotence seulement après besoin prouvé. |
| Blocage UI/tray | Élevé | Vitral devient non réactif sous clients lents, disque plein, audit ou I/O. | Worker/transport hors UI ; file bornée ; timeout ; aucune synchronisation qui attend le tray. |
| États concurrents non cohérents | Élevé | Réponse ACP contredit l’UI ou une commande remplace une modification utilisateur. | Propriétaire d’état unique ; sérialisation appli ; snapshot cohérent ; `state_revision` et préconditions optionnelles. |
| Logs contenant secrets ou chemins | Élevé | Fuite de token et données privées ; escalade à partir des diagnostics. | Allowlist stricte, redaction centralisée, jamais payload brut, jamais token/URI complète/chemins. |
| Saturation audit/disque | Moyen | Dégradation performance, blocage, perte d’audit non détectée. | Écriture asynchrone, rotation, quotas, rétention, compteur de pertes, mode best-effort déclaré. |
| Seconde instance / collision endpoint | Moyen | Deux serveurs, commandes dirigées vers la mauvaise instance, port/pipe occupé. | Coordination avec `src/instance.rs` à inspecter ; nom/endpoint unique ; lifecycle explicite ; pas d’ACP dans l’instance secondaire. |
| Crash/mise à jour pendant commande | Moyen | Réponse inconnue, retry dangereux, client conservant un état obsolète. | `instance_id`, `state_revision`, commandes idempotentes au POC, erreurs `unavailable`, arrêt borné. |
| Expansion prématurée vers MCP/HA/MQTT | Moyen | Couplage, runtime supplémentaire, authentification incohérente, dette permanente. | Adaptateurs ultérieurs strictement externes au core et clients du contrat ACP. |
| Crates non évaluées | Moyen | Incompatibilité MSRV/Windows, binaire plus lourd, chaîne vulnérable, maintenance difficile. | Fiche de dépendance préalable, lecture de `Cargo.toml`/lock/deny/CI avant sélection. |

# 11. Décisions à valider

| ID | Décision | Options | Recommandation actuelle | Pourquoi une validation humaine est requise |
|---|---|---|---|---|
| D1 | Transport POC | Named pipe JSON / HTTP loopback | Named pipe JSON conditionnellement | Dépend du support Windows réel, crates existantes, client cible et modèle de session. |
| D2 | Politique inter-session | Même SID toutes sessions / session courante seulement | Session courante seulement si les automatisations ne doivent pas traverser les sessions. | Impacte DACL, identité et expérience utilisateur. |
| D3 | Auth POC pipe | DACL/identité seule / DACL + token | DACL d’abord ; token seulement si valeur démontrée. | Un token crée un cycle de vie secret et ne protège pas same-user malware. |
| D4 | Secret HTTP éventuel | DPAPI / Credential Manager / fichier ACL | DPAPI utilisateur ou Credential Manager, jamais config brute ; à comparer. | Dépend des clients, de la récupération au runtime et de la stratégie de révocation. |
| D5 | Scope initial | `read`, `control` / ajouter `admin` | Seulement `read` et `control`. | Les scopes administratifs ne correspondent à aucune capability prouvée. |
| D6 | Capability POC idempotente | `rotation.set_enabled` / `profile.set_active` / autre | Aucune avant preuve code ; préférer le premier cas d’usage réellement centralisé. | L’implémentation doit appeler un comportement existant, pas une logique reconstruite. |
| D7 | Exposition de l’état média | Identifiant opaque / nom affiché / chemin | Aucun chemin ; privilégier identifiant opaque ou libellé filtré. | Arbitrage UX, confidentialité et stabilité de contrat. |
| D8 | Politique audit lors d’échec | Fail-open / fail-closed | Fail-open POC avec signal de santé. | Fail-closed peut empêcher Vitral de fonctionner pour un problème disque non critique. |
| D9 | Révision d’état | Mémoire seulement / persistance | Mémoire seulement au POC. | Persistance ajoute contraintes crash, migration et compatibilité. |
| D10 | Politique confirmation | Absente / asynchrone future | Absente POC/MVP initial. | Les commandes retenues doivent rester automatisables ; la confirmation nécessite un protocole dédié. |
| D11 | Compatibilité protocole | Version majeure seule / négociation étendue | Version majeure explicite, ajout extensible conservateur. | Engage les futurs adaptateurs et la maintenance. |
| D12 | Objectif plateforme | Windows-only affirmé / portabilité future | Traiter comme Windows-first tant que CI/docs ne prouvent pas autre chose. | Décision structurante pour pipes, ACL et dépendances. |

# 12. Backlog ACP priorisé

**Recommandation** — Ce backlog décrit des unités de décision et de validation. Il ne recommande aucune modification immédiate de fichier, branche, commit, issue ou pull request.

| Priorité | Unité | Objectif | Hors périmètre | Dépendances | Fichiers pressentis à confirmer | Critères d’acceptation | Tests | Risques / invariants | Rollback | Décision humaine |
|---:|---|---|---|---|---|---|---|---|---|---|
| P0 | ACP-00 — Gel de ref et dossier de preuve | Capturer la ref, l’arborescence et les preuves par symbole des comportements. | Code ACP, refactor. | Accès lecture GitHub complet. | Tous les fichiers listés en section 4. | Chaque assertion ACP est classée Fait/Hypothèse/Recommandation/Décision ; les lacunes sont explicites. | Relecture architecture. | Invariant : aucune capability dérivée d’un seul nom de fichier. | Sans objet : document décisionnel. | Non. |
| P0 | ACP-01 — Inventaire build et dépendances | Déterminer MSRV, cibles Windows, crates actuelles, CI réelle, licences et politique deny. | Ajout de crate. | ACP-00. | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `.cargo/**`, `.github/workflows/*.yml`, `build.rs`, `rebuild.ps1`. | Fiche dépendance prête pour comparer transport pipe/HTTP. | Validation CI théorique ; inspection lock/deny. | Invariant : aucun framework ajouté sans compatibilité MSRV/Windows/licence. | Sans objet. | Oui : tolérance taille binaire/runtime. |
| P0 | ACP-02 — Cartographie d’exécution métier | Tracer UI/tray/hotkeys vers cas d’usage, persistance et vidéo/mpv. | Exposer UI ou hotkeys comme API. | ACP-00. | `main.rs`, `app_interface.rs`, `ui.rs`, `window.rs`, `tray/**`, `hotkeys.rs`, `video.rs`, `rotation.rs`, `profil.rs`, `favoris.rs`. | Chaque capability candidate cite types, fonctions, appelants, préconditions, effet et résultat observable. | Tests existants associés identifiés. | Invariant : transport ne touche pas UI mutable ni mpv brut. | Sans objet. | Non. |
| P0 | ACP-03 — Modèle de menace Windows | Fixer actifs, adversaires, sessions, intégrité UAC, admin, secrets, logs, LAN. | Contrôle antimalware ou promesse de protection admin. | ACP-01, ACP-02. | `instance.rs`, startup/lifecycle, logs/diag/paths ; packaging/docs à confirmer. | Matrice menace complète et garanties/limites écrites. | Revue sécurité. | Invariant : token ne prétend jamais protéger against same-user malware. | Sans objet. | Oui : inter-session, secret, niveau de garantie. |
| P0 | ACP-04 — Choix transport documenté | Sélectionner pipe ou HTTP contre le modèle de menace et coûts réels. | Double transport, migration. | ACP-01, ACP-03. | Dépend des crates et lifecycle confirmés. | ADR ou décision équivalente : transport, auth, ACL/bind, limites, lifecycle, migration évitée. | Plan de tests transport. | Invariant : aucun LAN, aucune dépendance non justifiée. | Revenir à Phase 0 sans code. | Oui. |
| P0 | ACP-05 — Sélection capability POC | Retenir lecture d’état + un `set_*` entièrement démontré. | `toggle_*`, media suivant, fichiers, config, shell. | ACP-02. | `state.rs`, cas d’usage applicatifs pertinents à confirmer. | Chaîne de preuve complète ; DTO ne divulgue pas chemin/config interne. | Plan unit/contract/integration. | Invariant : commande idempotente et résultat observable. | Remplacer la capability avant implémentation. | Oui. |
| P1 | ACP-06 — Contrat transport-neutre | Formaliser v1, erreurs, corrélation, état projeté, préconditions et retry. | OpenAPI/MCP/MQTT, jobs. | ACP-05. | Futurs modules de responsabilité à confirmer ; ne pas figer noms de fichiers ici. | Schéma validable ; inconnus rejetés ; aucun type interne exporté. | Tests de sérialisation/contrat, corpus invalide. | Invariant : `request_id` n’est pas une clé d’idempotence. | Retirer v1 avant publication externe. | Oui : compatibilité/erreurs publiques. |
| P1 | ACP-07 — Intégration application minimale | Créer ou extraire le point d’entrée applicatif minimal réutilisable par UI et ACP, si absent. | Refactor global UI/rotation/vidéo. | ACP-02, ACP-05, ACP-06. | Module de cas d’usage exact à confirmer. | Même précondition/effet pour UI et ACP ; aucune logique métier dupliquée. | Unit tests de use case et régressions UI applicables. | Invariant : aucun accès transport dans le domaine. | Désactiver l’appel ACP tout en conservant flux UI. | Non. |
| P1 | ACP-08 — Transport POC durci | Ajouter le transport unique avec taille max, framing, timeout, limites connexions et auth adéquate. | HTTP LAN, IPv6 non maîtrisé, multi-transport. | ACP-04, ACP-06, ACP-07. | Lifecycle, instance et modules ACP précis à confirmer. | Une requête lecture et une commande idempotente passent ; erreurs stables ; aucune réponse avec détail interne. | Tests auth, payload trop gros, timeout, malformed JSON, seconde instance, non-exposition LAN ou ACL. | Invariant : I/O transport hors UI/tray. | Désactivation complète du transport sans impact Vitral. | Oui : limites et politique auth. |
| P1 | ACP-09 — Projection, révision et audit POC | Produire snapshot ACP, `instance_id`, révision, audit redacted best-effort. | Persistance de révision, historique riche, audit garanti. | ACP-06 à ACP-08. | `state.rs`, `journal.rs`, `diag.rs`, `paths.rs` à confirmer. | Snapshot cohérent ; changement de revision après mutation ; audit sans token/chemin/payload brut. | Tests snapshot, conflit, redaction, audit indisponible. | Invariant : audit ne bloque pas UI ni commande. | Désactiver audit ACP sans désactiver contrôle, selon décision fail-open. | Oui : rétention POC. |
| P1 | ACP-10 — Validation POC | Vérifier l’ensemble sur machine Windows réelle, avec UI/tray. | Ajout capabilities. | ACP-08, ACP-09. | CI et scripts à confirmer. | Tests reproductibles, aucune régression app, aucun bind LAN, comportement crash/arrêt documenté. | Intégration Windows, concurrence UI/ACP, arrêt, déconnexion client. | Invariant : application fonctionnelle ACP indisponible. | Feature flag/arrêt du transport si problème avant MVP. | Non. |
| P2 | ACP-11 — Capabilities MVP prouvées | Ajouter 2–4 capabilities supplémentaires seulement après chaînes de preuve. | Sources/fichiers arbitraires, shell, update. | POC validé. | Selon capability confirmée. | Chaque capability a contrat, preconditions, erreur, audit, tests et rollback. | Unit/contract/integration/concurrence. | Invariant : pas de `toggle` sans justification retry/idempotence. | Retrait individuel de capability du registre. | Oui, capability par capability. |
| P2 | ACP-12 — Lifecycle et audit MVP | Rotation/rétention audit, mode dégradé, arrêt gracieux, health interne minimal. | Monitoring cloud, télémetrie. | POC validé. | `extinction.rs`, `startup.rs`, `journal.rs`, `diag.rs`, `instance.rs` à confirmer. | Stratégie crash/update/seconde instance ; saturation audit testée. | Tests de crash simulé, bind/pipe failure, disque plein simulé. | Invariant : aucune attente réseau dans UI. | Désactivation ACP ou retour audit POC. | Oui : objectifs de rétention. |
| P3 | ACP-13 — Adaptateur futur | Étudier MCP, HA ou MQTT comme client ACP externe. | Intégration au core, LAN par défaut. | Contrat ACP stable et besoin démontré. | Nouveau projet/module adaptateur séparé à définir ultérieurement. | Aucun accès direct au domaine/persistance ; mêmes scopes/erreurs. | Tests de conformité adaptateur. | Invariant : adapter remplaçable sans changer ACP core. | Désinstallation/désactivation adaptateur. | Oui : produit, distribution, exposition réseau. |

# 13. Prompt Perplexity amélioré

```text
Tu es Kilmi, principal software architect, security reviewer Windows, Rust engineer et prompt engineer.

Tu réalises exclusivement une revue d’architecture et un inventaire fondé sur le dépôt Vitral `github.com/saulduarte-pdm/vitral`.

## Règle de non-modification

Tu ne dois créer, modifier, déplacer, supprimer ou committer aucun fichier, branche, issue, pull request, release, tag ou paramètre de dépôt. Tu ne fournis aucun code Rust applicatif.

## Objectif

Produire un livrable décisionnel exploitable pour un futur chantier « Application Control Plane » (ACP) local : un socle permettant à des scripts, assistants IA locaux et adaptateurs dédiés de lire un état projeté de Vitral et d’exécuter un ensemble minuscule de commandes métier contrôlées.

Le livrable ne doit pas supposer l’existence d’une API, d’un protocole, d’un pipe, d’un endpoint HTTP, d’un comportement mpv, d’un fichier ou d’une capability sans preuve dans le dépôt.

## Règle de précédence

Le code et les fichiers du dépôt à la ref Git analysée prévalent sur le contexte produit et sur les hypothèses de ce prompt.

Pour toute affirmation significative, utilise exactement un préfixe :

- `Fait` : confirmé par la ref avec chemin, symbole, appelant, type, méthode ou extrait ;
- `Hypothèse` : plausible mais non démontrée ;
- `Recommandation` : proposition d’architecture ;
- `Décision à valider` : arbitrage humain produit, sécurité, maintenance ou compatibilité.

Ne transforme jamais une hypothèse en fait. Si l’information est absente, indique précisément les fichiers, modules, types, méthodes, tests ou workflows à inspecter.

## Ordre impératif d’analyse

1. Identifier la branche/ref Git et le commit analysés.
2. Lire et inventorier :
   - `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `.cargo/**`;
   - `.github/workflows/**`, scripts build/package/release, `build.rs`;
   - l’arborescence complète de `src/`;
   - les documents d’architecture, décisions, planification, recette et TODO ;
   - les tests existants et leurs commandes CI.
3. Tracer les chemins d’exécution effectifs depuis UI, tray, hotkeys et démarrage vers les cas d’usage, l’état, la persistance, la vidéo/mpv, la rotation, les profils, favoris, sources, écrans et arrêt.
4. Construire la matrice de preuves des capabilities candidates.
5. Construire le modèle de menace Windows.
6. Définir un contrat ACP indépendant du transport.
7. Comparer les transports.
8. Proposer POC, MVP, après-MVP et backlog.

Ne choisir aucune dependency, runtime, transport ou capability avant les étapes 1 à 6.

## Principes ACP non négociables

1. L’ACP expose des capabilities métier stables, jamais des clics UI, hotkeys, types Rust internes, fichiers JSON, chemins, shell, PowerShell ou commandes mpv brutes.
2. Le transport externe ne peut pas accéder directement à l’état mutable UI ni contourner les règles métier.
3. Toute capability doit avoir une chaîne de preuve complète : intention, fichiers/modules/types/méthodes, appelants, préconditions, effet, résultat observable, erreurs et concurrence.
4. Ne jamais inventer une capability, abstraction, méthode, type ou module.
5. Préférer les commandes explicites idempotentes, `set_*` avant `toggle_*`.
6. Une action non idempotente n’est admissible qu’avec sémantique de retry et, si nécessaire, clé d’idempotence distincte de la corrélation.
7. Le POC reste strictement local au poste. Aucun bind LAN, cloud, MCP, MQTT, Home Assistant, Google Home, Alexa ou assistant vocal.
8. Les futurs MCP, Home Assistant, MQTT et assistants vocaux sont des adaptateurs au-dessus du contrat ACP ; ils ne déterminent pas le cœur ACP.
9. Aucun accès à fichiers arbitraires, config brute, chemins génériques, scripts ou exécution de code.
10. Les erreurs publiques sont stables et machine-readables ; elles ne divulguent ni chemin, secret, token, détail mpv, stack trace ni détail interne.
11. Aucun I/O réseau, IPC, audit ou traitement long ne bloque le thread UI/tray.
12. Tout partage d’état ou concurrence doit préciser : propriétaire logique, invariants, thread/exécuteur, sérialisation, opérations interdites et stratégie shutdown.

## Garde-fous Rust

- Aucun nouveau fichier Rust ne dépasse 800 lignes.
- Signaler un risque de modularité à 600 lignes et proposer un découpage par responsabilité avant de poursuivre.
- Viser 200 à 500 lignes lorsqu’un découpage naturel existe.
- Ne jamais créer `utils.rs`, `helpers.rs`, `common.rs`, `manager.rs`, `service.rs` ou `mod.rs` fourre-tout.
- Si des modules ACP sont nécessaires, préférer des responsabilités explicites telles que `contract`, `dispatch`, `authorization`, `audit`, `transport`, `lifecycle`, `handlers`, `state_projection`.
- Séparer DTO externes et types du domaine Vitral, avec validation et conversion explicites.
- Éviter `unwrap()`, `expect()` et panic dans les futurs chemins de production et aux frontières externes.
- Avant tout commit futur, exiger les commandes réellement définies par le dépôt : `cargo fmt`, politique `cargo clippy` explicitement identifiée, `cargo test` et tests de régression applicables.
- Aucun crate, framework réseau, runtime async, macro opaque ou code généré massif sans fiche : rôle, alternatives, maintenance, licence, MSRV, cibles Windows, taille/impact binaire, sécurité, compatibilité dépôt et stratégie de retrait.

## Modèle de menace Windows obligatoire

Identifier les actifs, adversaires, frontières de confiance, garanties et limites. Distinguer :

- processus non privilégié sous le même compte Windows ;
- malware exécuté sous le même compte ;
- autre compte Windows sur le même PC ;
- autre session Windows, y compris même SID si pertinent ;
- processus élevé via UAC ;
- administrateur local ;
- exposition réseau accidentelle ;
- fuite de token via logs, captures, URI, config, diagnostics ou historique shell.

Expliquer explicitement :
- ce qu’un token local protège ;
- ce qu’il ne protège pas contre un malware sous le même compte ;
- ce qu’un administrateur local peut contourner ;
- les garanties supplémentaires potentielles d’une DACL/ACL de named pipe ;
- les limites de ces garanties.

Pour chaque transport évalué, traiter :
- ACL/DACL et identité client pour named pipes ;
- bind strict `127.0.0.1`, décision IPv6 explicite et test de non-LAN pour HTTP ;
- taille maximale des requêtes, framing, timeouts, limites de connexion ;
- absence de bind LAN ;
- stockage du secret : DPAPI, Windows Credential Manager, fichier protégé par ACL, ou absence de secret si l’identité pipe suffit ;
- rotation/révocation du secret ;
- redaction systématique.

## Capabilities

Pour chaque intention, remplir strictement ce tableau :

intention utilisateur → capability.id candidate → fichiers/modules/types/méthodes observés → appelants observés → préconditions → effet → résultat stable observable → idempotence → concurrence → erreurs possibles → statut

Statuts autorisés uniquement :
- `directement disponible` ;
- `disponible avec extraction/refactor limité` ;
- `incertain` ;
- `absent` ;
- `hors périmètre ACP`.

Toute capability POC/MVP sans chaîne de preuve complète est interdite.

Examiner au minimum, sans présumer leur existence :
- lecture d’état ;
- arrêt vidéo ;
- pause/reprise explicitement qualifiée ;
- média suivant ;
- changement de profil ;
- favoris ;
- sources ;
- écrans ;
- activation de l’application, dont le sens doit être désambiguïsé ;
- rotation ;
- fichiers et réglages, normalement hors périmètre.

## Contrat ACP minimal

Proposer un contrat indépendant du transport comprenant seulement :
- `protocol_version` ;
- `request_id` de corrélation ;
- capability ;
- paramètres validés et objets fermés ;
- réponse structurée ;
- erreurs publiques machine-readables ;
- règle de retry ;
- distinction entre `request_id` et clé d’idempotence ;
- préconditions et conflits ;
- `instance_id` ;
- `state_revision` ;
- statut de commandes longues seulement si une capability prouvée le nécessite.

Définir une projection ACP distincte de `config.json`, `state.json` et des types internes. Ne pas exposer de chemin local par défaut.

Préciser :
- quand `state_revision` est incrémentée ;
- comment la cohérence du snapshot est garantie ;
- ce qui se passe après redémarrage ;
- comment un client détecte l’invalidation de cache via `instance_id`.

## Autorisation, confirmation et audit

Commencer par scopes `read` et `control`. N’ajouter `admin` ou `dangerous` que si une capability réelle et le modèle de menace le justifient.

La confirmation tray est absente du POC et ne doit jamais bloquer une requête ou une boucle UI. Elle est réservée à des changements de sécurité/politique, secrets, administration ou opérations réellement irréversibles.

Définir un audit JSONL avec :
- allowlist stricte de champs ;
- redaction centralisée ;
- aucun payload brut ni token/chemin/secret ;
- exécution asynchrone hors UI ;
- file bornée ;
- rotation/rétention ;
- comportement explicite en cas de disque plein ou échec audit ;
- distinction POC best-effort et MVP.

## Transport

Comparer HTTP loopback et named pipe JSON dans un tableau sur :
- sécurité Windows locale ;
- authentification et scopes ;
- ACL/DACL et identité cliente ;
- risque LAN ;
- ergonomie PowerShell/Python ;
- intégration future MCP/Home Assistant ;
- débogage ;
- dépendances/runtime Rust ;
- startup/instance unique ;
- résilience ;
- surface d’attaque ;
- maintenance et testabilité.

Ne proposer une troisième option que si un besoin démontré n’est couvert par aucune des deux.

N’annoncer une recommandation POC/MVP que si elle est justifiée par les dépendances, le lifecycle, la CI et le modèle de concurrence réellement observés. Analyser explicitement le coût d’une migration POC vers MVP avant de la recommander.

## Phases

Distinguer :

- Phase 0 : inventaire et décisions, aucun code ;
- POC : un transport, lecture d’état prouvée, une commande `set_*` idempotente prouvée, auth proportionnée, erreurs structurées, audit redacted, tests essentiels ;
- MVP : trois à cinq capabilities prouvées, lifecycle, scopes proportionnés, audit avec rotation, contrat documenté, tests d’intégration ;
- Après-MVP : adaptateurs MCP, Home Assistant, MQTT ou voix au-dessus du contrat, jamais dans le core.

Le POC exclut LAN, cloud, MCP, MQTT, Home Assistant, voix, confirmation tray, tâches longues générales, shell, PowerShell, commandes, fichiers arbitraires et mutation brute de configuration.

## Format obligatoire de réponse

Réponds en français, dans cet ordre exact :

1. Verdict global
2. Forces du prompt source
3. Faiblesses et corrections
4. État réel du dépôt et limites de l’inspection
5. Inventaire intentions → capabilities
6. Règles Rust et collaboration IA à conserver
7. Conception ACP améliorée
8. Comparaison et recommandation de transport
9. Périmètre POC, MVP et après-MVP
10. Risques de sécurité et de fiabilité
11. Décisions à valider
12. Backlog ACP priorisé
13. Prompt Perplexity amélioré

Utilise des tableaux Markdown pour les comparaisons, inventaires, priorités et matrices. Cite les chemins exacts, modules, types, méthodes et appelants lorsque la lecture les confirme. Ne produis aucun code Rust applicatif. Ne recommande aucune modification effective de fichier, branche, commit, issue ou pull request à cette étape.

Dessine au maximum deux diagrammes Mermaid, uniquement après les tableaux factuels :
- flux ACP ;
- limites de confiance et adaptateurs.

Termine par les seules questions bloquantes que l’inspection du dépôt n’a pas permis de résoudre.
```

## Questions bloquantes restantes

**Fait** — Elles restent bloquantes parce que le contenu effectif des fichiers essentiels n’a pas été disponible dans les résultats d’inspection reçus, malgré leur présence confirmée dans le dépôt.

1. **Décision à valider après inspection :** quels sont les types, fonctions et appelants exacts qui portent l’état applicatif, la persistance, les transitions de rotation, le profil actif et le moteur vidéo ?
2. **Décision à valider après inspection :** `src/video.rs` contient-il réellement un IPC mpv, quel est son transport, quel thread le possède et quelles opérations y sont déjà synchronisées ?
3. **Décision à valider après inspection :** quelle est la sémantique distincte de pause, arrêt, rotation, « média suivant » et activation dans le comportement actuel de Vitral ?
4. **Décision à valider après inspection :** comment `src/instance.rs` identifie-t-il et coordonne-t-il l’instance principale, les secondes instances et éventuellement les sessions Windows ?
5. **Décision à valider après inspection :** quelles crates, quel MSRV, quelles cibles Windows et quelle politique CI/clippy existent réellement, afin de mesurer le coût pipe nommé contre HTTP ?
6. **Décision à valider après inspection :** Vitral est-il explicitement Windows-only dans ses manifests, CI, packaging et politique de support, ou une portabilité future doit-elle influencer le choix du transport ?
7. **Décision à valider :** les automatisations ciblées doivent-elles fonctionner uniquement dans la session Windows interactive courante, ou traverser plusieurs sessions du même utilisateur ?
