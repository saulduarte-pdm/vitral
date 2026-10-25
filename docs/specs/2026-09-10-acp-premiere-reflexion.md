# Première réflexion ACP — 2026-09-10

**Statut :** première réflexion d’architecture (phase 0), **archivée**. Pas une décision produit. Aucun code.
**Branche au moment de l’archive :** `main` (`579b4f1`).
**Source :** revue critique du prompt ACP (architecture, sécurité Windows, Rust, collaboration IA), archivée depuis le chat.
**Contrainte :** ne pas lancer de code ACP à partir du prompt source tel quel. Phase 0 = inventaire, modèle de menace, POC minuscule, registre de décisions.

Cette spec **n’est plus la source de vérité**. L’évaluation 2 est [`docs/specs/2026-09-10-acp-evaluation-2.md`](2026-09-10-acp-evaluation-2.md) (archivée). Les décisions et invariants figés sont dans [`docs/specs/2026-09-10-acp-poc-invariants.md`](2026-09-10-acp-poc-invariants.md). Conserver ce fichier comme historique du premier cadrage. Les citations GitHub du texte source (`Vital-Rust`, `Bob-Rust`, `saulduarte-pdm/vitral`) sont celles de la revue d’origine ; elles ne remplaceront pas une inspection locale datée.

---

# 1. Verdict global

**Recommandation : ne pas lancer de code ACP à partir du prompt source tel quel.** C’est une bonne base de cadrage, particulièrement sur la distinction API métier / UI / fichiers JSON, mais il mélange encore trop fortement l’analyse du dépôt, une solution de protocole déjà orientée, des fonctionnalités futures et des détails de conception qui doivent rester conditionnels aux faits observés.

**Fait :** le dépôt est une application Rust Windows substantielle, avec des modules applicatifs explicites tels que `src/app_rotation.rs`, `src/app_media_state.rs`, `src/app_profils.rs`, `src/app_interface.rs`, ainsi que des modules runtime/UI séparés (`src/video.rs`, `src/instance.rs`, `src/hotkeys.rs`, `src/tray/`, `src/state.rs`). Il contient des fichiers importants déjà très volumineux : `src/config.rs` fait environ 61,5 kB, `src/video.rs` 43,9 kB, `src/main.rs` 35,1 kB, `src/window.rs` 34,6 kB et `src/rotation.rs` 33,8 kB. [github](https://github.com/Vital-Rust)

**Fait :** le dépôt comprend un `Cargo.toml`, un verrouillage des dépendances par `Cargo.lock`, un `deny.toml`, un `rust-toolchain.toml`, de la documentation d’architecture et de recette, dont `PLAN-A1.md`, `MEMO-DECISIONS-A1.md`, `DOC-RECETTE-A1.md` et `SYNTHÈSE-DESIGN.md` (depuis le 2026-10-25 dans [`docs/interne/`](../interne/)). Cela suggère une culture de décisions et de validation déjà présente, qu’il faut réemployer pour l’ACP plutôt que créer une architecture parallèle. [github](https://github.com/Vital-Rust)

**Recommandation :** faire de la phase 0 un livrable d’architecture contraignant : un inventaire traçable, un modèle de menace, une proposition de POC minuscule et un registre de décisions. Ne pas accepter une liste de capabilities tant que chacune n’est pas reliée à une action, un type, un flux d’exécution et un point de synchronisation réellement observés.

Le POC le plus utile n’est pas un « mini-serveur généraliste ». C’est un contrôle local à lecture + une seule commande idempotente, par exemple :

- lecture d’une projection d’état ACP ;
- arrêt explicite de la lecture vidéo si l’action est effectivement disponible au niveau application ;
- authentification locale minimale ;
- audit masqué ;
- aucun accès LAN ;
- aucune intégration MCP, MQTT, Home Assistant ou voix.

***

# 2. Forces du prompt source

| Axe | Constat | Évaluation |
|---|---|---|
| Objectif produit | **Fait :** le prompt distingue explicitement une API de capacités métier de l’exposition des réglages UI ou de la mutation directe des JSON. | Très bon garde-fou ; à conserver |
| Limitation du MVP | **Fait :** LAN, cloud, MCP, MQTT, Home Assistant, assistants vocaux, Google Home et Alexa sont exclus du MVP. | Très bon découpage temporel |
| Idempotence | **Fait :** le prompt privilégie `set_*` plutôt que `toggle_*`, et cite `set_paused(true)` comme exemple. | Excellent principe de contrat |
| Inventaire basé code | **Fait :** il exige de relier une capability à des fichiers, modules et méthodes observés. | Indispensable ; doit devenir encore plus strict |
| État et concurrence | **Fait :** il introduit `state_revision`, `expected_state_revision`, les conflits explicites et une `request_id` éventuelle. | Bonne intuition, mais à calibrer |
| Traitement des adapters | **Fait :** MCP, Home Assistant et MQTT sont explicitement positionnés comme consommateurs futurs du contrat ACP, pas comme le cœur du système. | Architecture saine |
| Sécurité | **Fait :** le prompt mentionne token local, permissions, audit, masquage des secrets, confirmation tray et absence d’exposition LAN. | Bonne base, insuffisamment reliée au modèle de menace Windows |
| Audit | **Fait :** le format JSONL append-only, la corrélation, le résultat et les erreurs sont prévus. | Pragmatique pour un desktop local |
| Résilience | **Fait :** la coexistence avec instance unique et le démarrage sont explicitement demandés. | Sujet critique correctement identifié |
| Qualité | **Fait :** le prompt demande des tests d’autorisation, idempotence, erreurs de contrat et intégration protocolaire. | Bon socle de vérification |
| Collaboration IA | **Fait :** il interdit le code avant l’inventaire, interdit de supposer qu’un concept existe et demande des questions bloquantes quand l’inspection ne peut pas trancher. | Très bon fondement de travail avec agents IA |

## Points particulièrement solides

### Séparation des chantiers

**Fait :** le prompt isole explicitement l’ACP de trois chantiers : correction de la vue compacte, regroupement de méthodes applicatives de profils, et exposition future de réglages UI. Cette séparation évite l’un des risques classiques d’un chantier transversal : faire passer un contrôle d’automatisation pour un prétexte de refactor UI ou de modification de configuration. Le dépôt présente effectivement un découpage thématique très large entre application, UI, vidéo, rotation, profils, état, hotkeys et tray ; garder un périmètre ACP autonome est donc d’autant plus important. [github](https://github.com/Bob-Rust)

### Intuition application-first

**Fait :** le dépôt comporte déjà des modules portant explicitement le préfixe `app_`, notamment `app_rotation.rs`, `app_media_state.rs`, `app_profils.rs`, `app_historique.rs`, `app_interface.rs` et `app_review.rs`. [github](https://github.com/Bob-Rust)

**Recommandation :** l’ACP doit rechercher en priorité une façade ou des cas d’usage autour de cette couche applicative. Il ne doit pas appeler directement les éléments de UI, de tray, de hotkeys ou de transport mpv. Cette orientation est cohérente avec l’organisation visible du dépôt, sans supposer que ces modules ont déjà une API ACP-compatible.

### Prudence sur l’instance unique

**Fait :** le prompt source reconnaît explicitement que `src/instance.rs` réveille une instance existante, mais qu’il ne faut pas supposer qu’il s’agit déjà d’une interface de commande distante. `src/instance.rs` existe effectivement comme module séparé. [github](https://github.com/Bob-Rust)

**Recommandation :** conserver ce principe : l’instance unique est un mécanisme de cycle de vie et de prévention de doubles instances, pas automatiquement une primitive de contrôle ACP. Toute réutilisation éventuelle doit être décidée après inspection du protocole, de la sécurité et des comportements de panne.

***

# 3. Faiblesses et corrections

## Matrice des problèmes

| # | Problème | Gravité | Pourquoi cela compte pour Vitral | Correction recommandée | À intégrer au prompt amélioré |
|---:|---|---|---|---|---|
| 1 | Le prompt présuppose des capabilities candidates avant d’avoir l’inventaire réel. | Élevé | Une action peut exister seulement dans la UI, être couplée à un événement clavier, ne pas être atomique, ou ne pas être sûre à appeler hors contexte UI. | Transformer chaque capability en hypothèse à vérifier ; interdire son inclusion POC/MVP sans chaîne de preuve. | Oui |
| 2 | Le POC est défini avec un contrat, auth, audit, simulateur et deux actions, mais sans seuil clair de complexité acceptable. | Moyen | Le POC peut devenir un MVP déguisé : transport, secret, audit, intégration domaine et tests complets d’un coup. | Définir un POC mono-transport, mono-client de test, lecture + une commande idempotente, sans confirmation, sans niveaux de rôles multiples. | Oui |
| 3 | Les « quatre niveaux d’autorisation » sont imposés avant justification. | Élevé | Une RBAC artificielle augmente contrat, stockage, UX, tests et surface de bug sans protéger mieux un processus local du même utilisateur. | Commencer par `read` et `control`, plus éventuellement `admin` seulement pour cycle de secret/politique. Ajouter un rôle uniquement pour une décision de menace précise. | Oui |
| 4 | `expected_state_revision` est proposé comme mécanisme général de concurrence. | Moyen | Si appliqué à tout, il casse les automatisations concurrentes avec UI/hotkeys ; si absent là où nécessaire, il favorise des pertes de mise à jour. | Définir au cas par cas : obligatoire pour une mutation de sélection/affectation, inutile pour `stop` idempotent, optionnel pour des commandes best-effort. | Oui |
| 5 | `state_revision` monotone est exigé sans définir son propriétaire, sa persistance ni sa sémantique après redémarrage. | Élevé | Une révision ambiguë crée des faux conflits, des retries incorrects et un contrat impossible à stabiliser. | Définir séparément `instance_id` volatile et `state_revision` monotone seulement durant l’instance ; spécifier que toute nouvelle instance invalide les révisions antérieures. | Oui |
| 6 | `request_id` et clé d’idempotence sont évoquées mais non séparées. | Moyen | Un identifiant de corrélation ne garantit pas la déduplication. Une clé d’idempotence doit être liée à une opération, une fenêtre de conservation et une empreinte de requête. | Distinguer `correlation_id` client/diagnostic et `idempotency_key` facultative pour opérations non naturellement idempotentes. | Oui |
| 7 | L’arrêt vidéo est présumé comme capability POC sans préciser l’état attendu si mpv est absent, bloqué ou déjà arrêté. | Élevé | L’interface externe risque de devenir un proxy fragile de mpv, au lieu d’un contrat Vitral stable. | Faire retourner un résultat d’état métier : appliqué, déjà atteint, indisponible, en transition, refusé. Ne pas exposer les détails mpv. | Oui |
| 8 | Le prompt évoque HTTP ou pipe mais oriente déjà vers HTTP loopback dans le MVP. | Moyen | Le choix dépend de l’architecture de threads, des dépendances, de l’ergonomie utilisateur, du contrôle ACL et des besoins futurs réels. | Demander une matrice de décision pondérée et exiger une décision humaine avant intégration. | Oui |
| 9 | Le modèle de menace est insuffisamment opérationnel. | Bloquant | « Token local » est parfois interprété à tort comme une barrière contre malware sous le même compte Windows. | Définir les adversaires, actifs, frontières, garanties et non-garanties. Dire explicitement qu’un malware même utilisateur peut généralement agir au nom de l’utilisateur. | Oui |
| 10 | La sécurité des pipes nommés n’exige pas explicitement ACL/identité du client. | Élevé | Un pipe local mal ACLé peut être accessible à d’autres sessions/comptes selon son nom et son descripteur. | Si pipe retenu : ACL explicite, propriétaire attendu, test d’accès d’un autre compte, nom aléatoire ou dérivé non secret, et protocole borné. | Oui |
| 11 | La sécurité HTTP loopback manque de contrôles spécifiques. | Élevé | Loopback n’empêche pas tout processus local de parler au service, ni les fuites de token dans les outils, logs, URL ou proxy. | Exiger liaison exclusive `127.0.0.1`/`::1` selon décision, port non fixe ou mécanisme de découverte protégé, limite de taille, délais, limitation de connexions et auth constante. | Oui |
| 12 | Les confirmations tray sont décrites trop largement. | Élevé | Une confirmation par commande rend scripts, agents et Home Assistant inutilisables ; l’absence de confirmation pour une action destructive peut être dangereuse. | Définir une politique par impact : lecture, contrôle réversible, mutation métier, administration/secrets. Ne confirmer que le dernier groupe ou les opérations irréversibles. | Oui |
| 13 | L’audit JSONL est imposé sans stratégie de verrouillage, rotation, saturation disque ou continuité d’écriture. | Moyen | L’audit peut provoquer un blocage du thread UI ou échouer pendant une commande, créant des incohérences. | Audit best-effort ou obligatoire explicitement ; écriture hors UI ; rotation par taille/date ; quota ; dégradation documentée ; aucun secret. | Oui |
| 14 | Les données auditées ne sont pas classifiées. | Élevé | Les chemins de médias, titres, noms de profils, identifiants et payloads peuvent être sensibles selon l’usage. | Définir une allowlist de champs auditables et une redaction centrale ; journaliser hashes/tailles/codes plutôt que payloads complets. | Oui |
| 15 | Le contrat OpenAPI / JSON Schema / JSON-RPC / REST est présenté comme une option de phase MVP sans critère. | Moyen | OpenAPI est excellent avec HTTP, pas forcément utile avec pipe JSON ; JSON-RPC ajoute ses propres conventions. | Choisir d’abord une sémantique de message ; produire JSON Schema du contrat canonique ; générer/ajouter OpenAPI seulement si HTTP devient transport public. | Oui |
| 16 | Le prompt ne sépare pas suffisamment commandes synchrones, longues et asynchrones. | Moyen | Rotation, lancement/arrêt mpv et transitions UI peuvent être non immédiats. | Définir au départ : POC = commandes courtes synchrones ; après-MVP = `operation_id`, statut, expiration, annulation si besoin justifié. | Oui |
| 17 | Le prompt demande un serveur in-process sans exiger une politique de cycle de vie. | Élevé | Démarrage double, arrêt incomplet, port occupé, crash, mise à jour et seconde instance créent des états incohérents. | Ajouter une machine d’état de lifecycle ACP et des critères de test démarrage/arrêt/instance secondaire. | Oui |
| 18 | L’intégration UI n’est pas assez explicitement protégée par une frontière de thread. | Bloquant | Une requête réseau qui accède directement à des structures UI peut provoquer deadlocks, violations de thread-affinity ou blocages. | Exiger un mécanisme unique et testé de passage transport → façade applicative → éventuel dispatcher UI, sans verrou retenu pendant I/O. | Oui |
| 19 | Les règles de concurrence sont bonnes mais ne demandent pas l’inventaire des propriétaires d’état. | Élevé | Le risque réel réside dans `Arc<Mutex<_>>` improvisés, canaux multiples ou locks imbriqués. | Exiger une carte : état, propriétaire logique, thread/exécuteur, lecture, mutation, invariants, opérations bloquantes. | Oui |
| 20 | La limite de 800 lignes ne tient pas compte du code existant ni de la cohésion. | Moyen | Elle peut conduire à une fragmentation cosmétique ou à ignorer des fichiers existants déjà très grands. | Limite absolue pour nouveaux fichiers ; alerte à 600 ; découpage seulement sur frontières de responsabilité/testabilité ; aucun refactor global imposé dans ACP. | Oui |
| 21 | Le prompt n’exige pas une politique de compatibilité Rust/MSRV et Windows. | Moyen | Une crate serveur ou sécurité peut relever la MSRV, augmenter les risques de build ou dégrader la compatibilité Windows. | Demander l’inspection de `rust-toolchain.toml`, du CI et de `Cargo.toml` avant toute crate. | Oui |
| 22 | Les critères d’ajout de dépendance sont insuffisamment concrets. | Moyen | Axum/Hyper/Tokio, crates Windows et bibliothèques de secret peuvent transformer un POC en plateforme lourde. | Fiche obligatoire : alternative std/existant, licence, maintenance, MSRV, taille binaire, runtime, vulnérabilités, Windows. | Oui |
| 23 | La demande Mermaid est utile mais peut détourner de l’inventaire. | Faible | Des diagrammes élégants peuvent masquer l’absence de preuve code. | Les positionner après tableau de faits ; tout bloc non confirmé doit être visualisé comme hypothétique. | Oui |
| 24 | Le prompt source cite des commits, décisions et fichiers comme faits sans demander leur vérification. | Moyen | Une branche différente, un commit absent ou une décision évoluée peut invalider l’analyse. | Tout fait historique doit être vérifié par inspection Git/dépôt et daté par ref analysée. | Oui |
| 25 | Le backlog demandé ne contraint pas assez les limites de lot. | Élevé | Les agents peuvent faire « transport + auth + commandes + UI + audit » dans une même proposition. | Une unité = un objectif, une surface limitée, un critère de sortie, rollback, fichiers pressentis et tests. | Oui |
| 26 | Le prompt ne demande pas l’analyse de la compatibilité avec les tests existants et CI avant de définir les exigences ACP. | Moyen | Les recommandations peuvent être irréalistes ou redondantes avec les outils actuels. | Inspecter `.github/`, `Cargo.toml`, les tests, scripts et politique de qualité avant de proposer le plan. | Oui |
| 27 | Le contrat d’erreur ne distingue pas erreur d’appel, refus de politique, indisponibilité temporaire et état en cours. | Moyen | Les clients IA/scripts ont besoin de savoir s’ils peuvent retry, corriger l’entrée ou demander une confirmation. | Ajouter `RETRYABLE`, `BUSY`, `PENDING_CONFIRMATION`, `UNAVAILABLE`, avec champ contrôlé `retry_after_ms` seulement si utile. | Oui |
| 28 | Les identifiants d’écrans, profils et sources sont supposés stables. | Élevé | Un nom affiché, un index ou un chemin n’est pas nécessairement stable entre sessions. | Examiner les types existants ; ne publier qu’un identifiant dont stabilité, portée et cycle de vie sont explicitement définis. | Oui |

## Corrections conceptuelles prioritaires

### Capability ≠ méthode existante

**Fait :** le dépôt contient des modules dédiés à la vidéo, à la rotation, aux profils, aux favoris, aux hotkeys, à l’instance unique et à l’état. [github](https://github.com/Bob-Rust)

**Hypothèse :** certaines intentions du prompt source peuvent déjà correspondre à des méthodes internes, mais leur existence ne prouve ni leur atomicité, ni leur sûreté hors UI, ni leur stabilité contractuelle.

**Recommandation :** une capability ACP ne doit être retenue que si les cinq éléments suivants sont démontrés :

| Condition | Question à confirmer par inspection |
|---|---|
| Action métier | Quel cas d’usage précis est déclenché ? |
| Frontière d’appel | Peut-il être appelé sans simuler clic, tray ou hotkey ? |
| Préconditions | Quels états rendent l’action impossible, inutile ou dangereuse ? |
| Résultat stable | Quel état observable permet d’affirmer appliqué / déjà atteint / refusé ? |
| Concurrence | Que se passe-t-il si hotkey, UI et ACP interviennent simultanément ? |

### Quatre rôles : une exigence prématurée

**Recommandation :** remplacer l’obligation de quatre niveaux par le modèle minimal suivant :

| Permission | Exemples | Confirmation humaine | POC | MVP |
|---|---|---:|---:|---:|
| `read` | lecture de l’état ACP, capacités exposées, version du contrat | Non | Oui | Oui |
| `control` | arrêt, pause explicite, reprise, média suivant si confirmé par le domaine | Non, sauf effet réellement sensible | Oui, une seule capacité | Oui |
| `admin` | rotation/révocation de secret, configuration de clients autorisés, diagnostics sensibles | Oui par défaut | Non | Optionnel |
| `dangerous` | suppression massive, écrasement de bibliothèque, mutation de chemins, toute opération irréversible | Oui obligatoire | Non | Seulement si le produit la justifie |

**Décision à valider :** déterminer si `admin` et `dangerous` sont réellement nécessaires au MVP, ou si un seul token local avec scopes `read` / `control` suffit.

### State revision : contrainte conditionnelle

**Recommandation :** définir trois classes de commandes :

| Classe | Exemple conceptuel | `expected_state_revision` | Idempotency key | Réponse attendue |
|---|---|---:|---:|---|
| État cible | `set_paused(true)` | Généralement non nécessaire | Non | `applied` ou `already_in_desired_state` |
| Action ponctuelle | `next` | Non, sauf besoin démontré | Optionnelle | `accepted` ou résultat final |
| Sélection concurrente | définir un profil ou une source active | Oui si une perte d’update est possible | Oui si retry client | `applied`, `conflict`, `precondition_failed` |

**Décision à valider :** choisir si Vitral veut une sémantique stricte de contrôle de concurrence pour les mutations de sélection dès le MVP, ou seulement lorsque les premières capabilities l’exigent.

***

# 4. Règles Rust et collaboration IA à conserver

## Règles Rust

| Règle | Statut | Formulation à conserver ou renforcer |
|---|---|---|
| Frontières de couches | **Recommandation** | Domaine → application → ACP core → transport → infrastructure → UI/adaptateurs, sans contournement |
| DTO externes séparés | **Recommandation** | Ne jamais sérialiser directement un type interne du domaine comme contrat ACP |
| Fichiers Rust | **Recommandation** | Nouveau fichier < 800 lignes ; alerte de conception dès 600 lignes ; cible 200–500 si cohérent |
| Découpage sémantique | **Recommandation** | `contract`, `dispatch`, `authorization`, `audit`, `transport`, `lifecycle`, `state_projection`, pas de module poubelle |
| Concurrence | **Recommandation** | Définir propriétaire, thread/exécuteur, invariants et règles de lock avant tout `Arc<Mutex<_>>` ou canal |
| UI non bloquée | **Recommandation** | Aucun I/O réseau, écriture audit ou attente de client ne doit être exécuté sur le thread UI/tray |
| Absence de panics externes | **Recommandation** | Pas de `unwrap`, `expect` ou panic sur les chemins de production déclenchables par une requête externe |
| Erreurs stables | **Recommandation** | Les erreurs internes deviennent des codes ACP documentés ; ne jamais exposer chemin local, token ou détail de backend |
| Locks | **Recommandation** | Jamais de verrou maintenu pendant I/O, appel UI, attente de canal ou opération mpv potentiellement lente |
| Async justifié | **Recommandation** | Introduire runtime async seulement si le transport et les contraintes réelles le nécessitent ; documenter les frontières |
| Dépendances | **Recommandation** | Aucune crate sans fiche de décision : rôle, alternatives, maintenance, licence, MSRV, binaire, sécurité Windows |

## Taille et modularité

**Fait :** plusieurs fichiers existants du dépôt sont déjà volumineux, notamment `src/config.rs`, `src/video.rs`, `src/main.rs`, `src/window.rs`, `src/rotation.rs` et `src/app_interface.rs`. [github](https://github.com/Bob-Rust)

**Recommandation :** la règle de 800 lignes doit servir à empêcher une nouvelle dette ACP, pas à imposer rétrospectivement un refactor transversal de tout le dépôt. Elle doit être formulée ainsi :

1. Aucun **nouveau** fichier Rust ACP ne dépasse 800 lignes.
2. À 600 lignes, l’agent signale un risque de cohésion et propose un découpage, sans modifier automatiquement.
3. Le découpage doit améliorer au moins l’un de ces aspects : responsabilité, frontière de confiance, testabilité, propriété de l’état, lisibilité du contrat.
4. Aucun fractionnement en fichiers de 20 lignes sans responsabilité propre.
5. Aucun refactor opportuniste de fichiers existants de grande taille pendant un lot ACP, sauf décision explicite, plan isolé et tests associés.

## Règles agents IA

| Moment | Obligations de l’agent |
|---|---|
| Avant analyse | Lire le dépôt, identifier la ref Git analysée, inspecter `Cargo.toml`, `rust-toolchain.toml`, CI, tests et modules concernés |
| Pendant inventaire | Étiqueter chaque assertion : `Fait`, `Hypothèse`, `Recommandation` ou `Décision à valider` |
| Avant toute proposition de capability | Citer les fichiers, types, fonctions, appelants, préconditions et niveau de disponibilité |
| Avant tout changement futur | Énoncer fichiers prévus, objectif, impact, risques, invariants, tests et plan de rollback |
| Pendant implémentation future | Un lot fonctionnel unique ; pas de refactor, migration et feature mélangés |
| Après implémentation future | Exécuter `cargo fmt`, la politique `cargo clippy` définie, `cargo test`, et ajouter un test de régression si bug corrigé |
| En cas d’incertitude | Poser une question bloquante ; ne pas inventer module, type, méthode, endpoint, format ou dépendance |

**Recommandation :** établir un format obligatoire de proposition de lot :

| Champ | Attendu |
|---|---|
| Objectif | Résultat métier limité et vérifiable |
| Hors périmètre | Ce que le lot ne fait explicitement pas |
| Fichiers pressentis | À confirmer après inspection ; aucun changement implicite |
| Invariants | Sécurité, UI, instance unique, état, compatibilité |
| Risques | Concurrence, régression, sécurité, migration, dépendances |
| Tests | Unitaire, contrat, intégration locale, manuel UI si nécessaire |
| Validation qualité | `fmt`, `clippy`, `test`, revue |
| Rollback | Comment revenir sans migration ou état irréversible |

***

# 5. Conception ACP améliorée

## Modèle minimal de contrôle

**Recommandation :** concevoir l’ACP comme un noyau de commande local, non comme un serveur de réglages.

```text
Client local
   │
   │ Requête de contrat ACP
   ▼
Transport local
   │ validation de taille / syntaxe / auth technique
   ▼
ACP core
   │ validation de version / capability / scope / préconditions
   │ corrélation / idempotence / traduction erreurs
   ▼
Façade applicative Vitral
   │ règles métier, synchronisation, éventuel passage vers UI
   ▼
Domaine + infrastructure existante
   │ vidéo, rotation, profils, persistance, tray, etc.
   ▼
Projection d’état ACP + réponse + audit redacted
```

**Recommandation :** le transport ne connaît ni les types internes Vitral, ni les structures UI, ni `config.json`, ni `state.json`. Il connaît uniquement le contrat ACP et un dispatcher d’application.

## Frontières proposées

| Couche | Responsabilité | Interdictions |
|---|---|---|
| Domaine Vitral | Invariants des profils, médias, rotation, favoris, état et règles métier existantes | Ne connaît aucun JSON ACP, token, HTTP, pipe ou client externe |
| Application Vitral | Cas d’usage orchestrés, décisions métier, adaptation aux services existants | Ne sérialise pas le protocole externe |
| ACP core | Registre de capabilities, validation, authz, idempotence, corrélation, conversion DTO ↔ entrée de cas d’usage | Ne touche pas directement UI, mpv ou fichiers de persistance |
| Transport | Lecture/écriture du protocole, limites de requête, authn technique, délai/connexion | Ne décide pas de règles métier ni ne détient l’état métier |
| Infrastructure ACP | Secret, audit, clock, stockage dedup limité, lifecycle réseau/pipe | Ne devient pas un accès générique aux fichiers Vitral |
| UI/tray | Affichage, éventuelle confirmation humaine, interaction Windows | Ne traite pas les requêtes réseau |
| Adaptateurs futurs | MCP, Home Assistant, MQTT, CLI, scripts | Ne contournent jamais ACP core |

## Contrat ACP minimal versionné

**Recommandation :** adopter une enveloppe canonique de message JSON indépendante du transport. Si HTTP est choisi, elle peut être portée par `POST /v1/command` ou des endpoints spécialisés ultérieurement. Si le pipe est choisi, chaque message frame porte cette enveloppe.

### Requête

| Champ | Rôle | Règle |
|---|---|---|
| `protocol_version` | Version de contrat ACP | Obligatoire ; rejet explicite d’une version non supportée |
| `request_id` | Corrélation | Obligatoire ; UUID/ULID ou format strict documenté |
| `capability` | Action déclarative | Obligatoire ; allowlist fermée |
| `parameters` | Entrée propre à la capability | Objet validé par schéma et taille bornée |
| `expected_state_revision` | Contrôle de conflit | Facultatif, seulement capabilities qui le supportent |
| `idempotency_key` | Déduplication de mutation non naturellement idempotente | Facultatif ; durée de conservation documentée |
| `client_metadata` | Diagnostic minimal | Facultatif, sans secret, sans chemin ni prompt complet |

### Réponse

| Champ | Rôle |
|---|---|
| `protocol_version` | Version effectivement appliquée |
| `request_id` | Corrélation |
| `outcome` | `succeeded`, `already_satisfied`, `accepted`, `rejected`, `conflict`, `pending_confirmation`, `failed` |
| `state_revision` | Révision de l’instance après l’effet, si applicable |
| `result` | DTO minimal, stable, sans type interne |
| `error` | Objet machine-readable seulement si échec/refus |
| `operation_id` | Absent au POC ; réservé aux actions longues réellement justifiées |

### Erreurs

| Code | Sens | Retry client |
|---|---|---|
| `UNAUTHORIZED` | Secret absent, invalide ou mal formé | Non sans nouvelle authentification |
| `FORBIDDEN` | Scope/politique insuffisant | Non |
| `INVALID_REQUEST` | Envelope, version, JSON ou taille invalide | Non, corriger |
| `INVALID_ARGUMENT` | Paramètre invalide | Non, corriger |
| `NOT_SUPPORTED` | Capability inconnue ou non disponible sur cette instance | Non |
| `NOT_FOUND` | Identifiant métier non résolu | Non |
| `PRECONDITION_FAILED` | État requis absent | Après lecture d’état |
| `CONFLICT` | Révision ou sélection concurrente incompatible | Après relire état |
| `BUSY` | Transition métier déjà active | Éventuellement avec backoff |
| `UNAVAILABLE` | Sous-système requis indisponible, par exemple lecteur | Oui selon diagnostic |
| `PENDING_CONFIRMATION` | Action requiert approbation humaine | Attendre/consulter état |
| `INTERNAL_ERROR` | Erreur interne masquée | Retry prudent seulement si documenté |

**Recommandation :** un contrat JSON Schema est utile dès le POC comme spécification et comme base de tests de sérialisation/validation. OpenAPI ne devient utile qu’au moment où HTTP est choisi comme transport durable et où des clients externes ont besoin d’une description d’endpoint. JSON-RPC ne doit pas être choisi par défaut : il est cohérent si les notifications, batchs ou conventions RPC apportent une valeur démontrée, sinon il ajoute une sémantique étrangère au besoin.

## État ACP

**Recommandation :** l’état exposé doit être une **projection ACP**, pas la sérialisation de `state.json`.

| Champ de projection | Utilité | Conditions |
|---|---|---|
| `protocol_version` | Compatibilité client | Toujours |
| `instance_id` | Distinguer un redémarrage d’une simple mutation | Nouveau à chaque lancement |
| `state_revision` | Détection de changement intra-instance | Monotone tant que l’instance vit |
| `capabilities` | Découverte contrôlée des actions disponibles | Filtrées par scope client |
| `playback` | État abstrait, jamais détails mpv bruts | Uniquement si observation fiable |
| `current_profile` | Identifiant + libellé non sensible si justifié | Seulement si stabilité prouvée |
| `health` | `ready`, `starting`, `degraded`, `stopping` | Nécessaire au lifecycle |
| `pending_operation` | Seulement après nécessité démontrée | Après-MVP ou MVP avancé |

**Décision à valider :** faut-il conserver une `state_revision` exclusivement volatile par instance, ou a-t-on un besoin fonctionnel réel de continuité inter-redémarrage ? La seconde option augmente fortement la complexité et ne doit pas être supposée.

## Capabilities candidates

**Fait :** le dépôt contient des modules dont les noms indiquent des domaines associés aux actions candidates : `src/app_media_state.rs`, `src/app_rotation.rs`, `src/app_profils.rs`, `src/video.rs`, `src/favoris.rs`, `src/state.rs`, `src/hotkeys.rs`, `src/instance.rs` et `src/tray/`. [github](https://github.com/Bob-Rust)

**Hypothèse :** ces modules peuvent contenir des flux réutilisables, mais il faut lire leurs types, fonctions publiques, appelants et dépendances de thread avant toute conclusion de disponibilité.

| Intention | Capability candidate | Statut actuel honnête | Inspection requise |
|---|---|---|---|
| Lire l’état | `vitral.app.get_state` | **Hypothèse forte** : probable, mais projection ACP inexistante | `src/state.rs`, `src/app_media_state.rs`, `src/main.rs`, modèles de runtime |
| Arrêter vidéo | `vitral.playback.stop` | **Hypothèse** : `src/video.rs` existe, mais sémantique métier non confirmée | `src/video.rs`, appelants UI/hotkeys, interactions mpv |
| Mettre en pause/reprendre | `vitral.playback.set_paused` | **Hypothèse** : non confirmée | `src/video.rs`, IPC mpv, actions tray/hotkeys |
| Média suivant | `vitral.rotation.next` ou `vitral.playback.next` | **Hypothèse forte** : module `app_rotation.rs` présent, nom final non déterminé | `src/app_rotation.rs`, `src/rotation.rs`, hotkeys/tray |
| Changer de profil | `vitral.profile.set_current` | **Hypothèse forte** : module `app_profils.rs` présent | `src/app_profils.rs`, `src/profil.rs`, persistance/rollback |
| Favoris | `vitral.favorites.set_enabled` | **Hypothèse** : `src/favoris.rs` existe ; la notion « enabled » doit être confirmée | `src/favoris.rs`, `src/app_profils.rs`, UI |
| Assigner source à écran | `vitral.screen.set_source` | **Incertaine** | Types d’écrans/sources, flux de rendu, règles métier |
| Activer la fenêtre | `vitral.app.activate` | **Hypothèse** : possible via UI/instance, mais pas une primitive déjà prouvée | `src/instance.rs`, `src/window.rs`, `src/tray/`, `src/main.rs` |
| Gérer fichiers/config | Aucune capability directe | **Recommandation : hors ACP initial** | Exclure les mutations arbitraires de chemins/fichiers |

## Transport : recommandation proportionnée

| Critère | HTTP loopback | Pipe nommé JSON | Conclusion pour Vitral |
|---|---|---|---|
| Intégration scripts Python/PowerShell | Très simple : clients HTTP standards | Possible mais moins ergonomique ; bibliothèques/interop spécifiques | Avantage HTTP |
| Contrôle ACL Windows | Faible intrinsèquement au niveau HTTP ; dépend token + binding | Fort si DACL explicite et identité Windows correctement vérifiées | Avantage pipe |
| Risque de réseau accidentel | Erreur de bind possible si configuration imprudente | Pas de socket réseau | Avantage pipe |
| Débogage manuel | Très bon avec outils HTTP, logs structurés et tests | Plus spécialisé | Avantage HTTP |
| Intégration future Home Assistant | Naturelle, mais seulement si HA peut joindre l’hôte ; le LAN ne doit pas être ouvert par défaut | Nécessite un adaptateur local dédié | Avantage HTTP pour adapter futur, pas pour MVP |
| Intégration MCP | Les deux conviennent derrière un adaptateur local | Les deux conviennent | Ne doit pas décider le transport |
| Dépendances Rust | Peut nécessiter serveur HTTP/runtime plus conséquent | Peut nécessiter crate Windows/implémentation spécifique | Décision après inspection `Cargo.toml` |
| Isolation par utilisateur/session | À concevoir avec token ; loopback n’exprime pas directement l’identité Windows | Peut exploiter ACL/identité Windows | Avantage pipe si menace multi-comptes prioritaire |
| Découverte/port | Port, collision, fichier de découverte éventuel | Nom de pipe et découverte locale | À concevoir dans les deux cas |
| Surface d’attaque | Parser HTTP + JSON + socket | Parser framing + JSON + pipe | Minimiser dans les deux cas |

**Recommandation :**

- **POC : pipe nommé JSON**, si l’équipe accepte une petite couche de framing et peut configurer/tester une ACL explicite pour l’utilisateur Windows courant. Cela réduit le risque de bind LAN accidentel et force une conception Windows-native.
- **Alternative POC : HTTP strictement loopback**, si l’état du dépôt montre déjà un runtime/réseau adapté et si le principal objectif est de tester rapidement les scripts Python/PowerShell. Dans ce cas, liaison explicite à `127.0.0.1` uniquement, pas `0.0.0.0`, limites de taille, timeout, token, port non documenté comme secret, et test automatisé de non-exposition.
- **MVP : ne pas changer de transport automatiquement.** Le même transport doit survivre au POC si ses propriétés de sécurité, maintenance et intégration sont satisfaisantes. Un changement POC → MVP coûte une migration de contrat, de clients, de tests et d’observabilité.

**Décision à valider :** prioriser soit la sécurité OS-native/multi-compte (pipe), soit la facilité d’écosystème local/scripts et de diagnostic (HTTP loopback), en fonction des clients réellement prévus dans les six premiers mois.

## Autorisation et confirmation

| Classe de capability | Exemples | Scope minimal | Confirmation tray | Audit |
|---|---|---|---|---|
| Observation | état, capacités, santé | `read` | Non | Échantillonné ou complet sans données sensibles |
| Contrôle réversible | pause explicite, reprise, stop idempotent si non destructif | `control` | Non par défaut | Oui |
| Sélection métier | profil, source, écran, mode de rotation | `control` + préconditions/révision si nécessaire | Non si automatisation assumée ; configurable ultérieurement | Oui |
| Administration ACP | générer/révoquer token, modifier les clients/scopes, activer diagnostics | `admin` | Oui, refus par défaut après timeout | Oui, événement renforcé |
| Destructif/irréversible | suppression, reset, purge, écrasement | `dangerous` | Oui obligatoire | Oui, haut niveau |

**Recommandation :** le tray ne doit pas devenir un firewall interactif pour les commandes ordinaires. Il doit être réservé aux changements de politique ACP, de secret, de surface d’exposition, ou aux opérations irréversibles que Vitral décide explicitement d’exposer.

## Audit et diagnostic

**Recommandation :** un journal JSONL est acceptable seulement avec une politique explicite.

| Sujet | Politique proposée |
|---|---|
| Emplacement | Dossier applicatif de diagnostic distinct de `config.json` et `state.json`, permissions utilisateur appropriées |
| Écriture | Hors thread UI ; bornée ; pas de lock métier retenu pendant l’I/O |
| Événements | démarrage/arrêt ACP, auth échouée sans secret, appel accepté/refusé, outcome, erreur, rotation/révocation de secret |
| Champs autorisés | timestamp, `request_id`, capability, scope, outcome, code erreur, durée, `instance_id`, revision éventuellement |
| Champs interdits | token, en-tête Authorization, payload complet, chemin média complet, URL privée, contenu de prompt, détails internes d’erreur |
| Redaction | Centralisée ; allowlist d’abord, redaction complémentaire ensuite |
| Rétention | Rotation date/taille, nombre maximal de fichiers, quota disque |
| Dégradation | Définir si une commande peut réussir sans audit ; pour le POC, oui mais l’événement de dégradation doit être visible |
| Diagnostic | Endpoint/capability de santé minimal, sans révéler tokens, chemins ou topologie détaillée |

***

# 6. Périmètre POC, MVP et après-MVP

## Découpage recommandé

| Niveau | Objectif | Inclus | Explicitement exclu |
|---|---|---|---|
| Phase 0 | Prouver ce qui existe et décider | inventaire code, modèle de menace, choix transport, contrat papier, backlog, ADR/décisions | code, branche, commit, refactor |
| POC | Prouver une chaîne de contrôle locale sûre et testable | 1 transport, `get_state`, 1 commande idempotente prouvée, auth minimale, erreur structurée, audit redacted, tests de contrat | UI settings, roles multiples, confirmation tray, long-running tasks, MCP/MQTT/HA |
| MVP | Fournir une API locale stable et maintenable | transport stabilisé, 3–5 capabilities prouvées, scopes simples, lifecycle, audit rotation, documentation de contrat, tests d’intégration | LAN, cloud, adaptateurs officiels, exécution de shell, fichiers arbitraires |
| Après-MVP | Ajouter des clients sans contaminer le core | adaptateur MCP, client CLI/script supporté, adaptateur HA local, MQTT local éventuel, opérations longues si prouvées | exposition distante par défaut |
| Produit avancé | Interop réseau/voix seulement avec modèle dédié | gateway formelle, auth renforcée, découverte, segmentation réseau, politique de consentement | toute ouverture implicite de port |

## POC minimal utile

**Recommandation :** le POC doit répondre à une seule question : *Vitral peut-il accepter une commande locale authentifiée, la faire passer par une façade d’application non-UI, retourner un résultat stable et l’auditer sans bloquer l’application ?*

| Élément | POC requis |
|---|---|
| Transport | Un seul choix : pipe JSON ACLé ou HTTP 127.0.0.1 strict |
| Contrat | `acp/0.1`, envelope versionnée, JSON Schema minimal |
| Authentification | Un seul secret local de développement/prototype, avec non-log et rotation conceptuelle documentée |
| Autorisation | `read` et `control` seulement |
| Capability lecture | `vitral.app.get_state`, projection minimale |
| Capability commande | Une seule commande naturellement idempotente réellement confirmée par inspection |
| Concurrence | Une règle explicite ; pas de `expected_state_revision` si la capability POC n’en a pas besoin |
| Audit | Un événement minimal redacted par appel et événements lifecycle |
| Tests | parsing/validation, auth refusée, capability refusée, stop déjà appliqué ou état cible déjà atteint, non-fuite de token, démarrage/arrêt |
| UI | Aucun changement d’UI ; aucune confirmation tray |
| Réseau | Test démontrant absence de bind LAN si HTTP |

## MVP réaliste

**Recommandation :** les capabilities MVP ne doivent être déterminées qu’après inventaire. Une cible raisonnable est de trois à cinq capacités au total, pas cinq par sous-domaine.

| Candidate | Condition d’entrée MVP |
|---|---|
| `vitral.app.get_state` | Projection d’état fiable, sans exposer JSON interne |
| `vitral.playback.set_paused` ou `stop` | Cas d’usage non-UI confirmé, résultat déterministe, mpv indisponible géré |
| `vitral.rotation.next` | Flux applicatif atomique et comportement concurrent déterminé |
| `vitral.profile.set_current` | ID stable, validation, persistance et conflit définis |
| `vitral.app.activate` | Seulement si activation de fenêtre peut être isolée du mécanisme d’instance unique |

**Recommandation :** ne pas inclure `screen.set_source` ni une gestion générale de sources tant que l’inventaire n’a pas établi le modèle d’identifiant, les invariants multi-écran et les effets de persistance.

***

# 7. Risques de sécurité et de fiabilité

## Modèle de menace local

| Adversaire / incident | Ce qu’il peut tenter | Ce que le token protège | Ce qu’il ne protège pas | Mesure principale |
|---|---|---|---|---|
| Processus non privilégié, même compte Windows | Appeler ACP, lire fichiers accessibles, voler données utilisateur | Empêche un appel aveugle s’il ne possède pas le token | Ne protège pas contre malware capable de lire mémoire/fichiers utilisateur ou d’interagir comme l’utilisateur | Réduire surface, scopes, secret protégé, pas de promesse de sécurité absolue |
| Autre compte Windows | Accéder au pipe, fichier de secret, logs, port loopback selon contexte | Peut compléter la protection | Ne remplace pas ACL/DACL et permissions fichier | ACL pipe/fichier, profil utilisateur, tests multi-compte |
| Application élevée UAC | Lire/injecter/contrôler selon droits | Peu utile contre un processus hautement privilégié | Ne protège pas de l’administrateur local | Documenter hors modèle de protection ACP |
| Malware même utilisateur | Exfiltrer token, automatiser commandes, intercepter UI | Très limité | Ne protège pas réellement l’utilisateur compromis | Scope minimal, confirmations pour admin/dangerous, logs, défense globale endpoint |
| Exposition LAN accidentelle | Scanner/appel depuis le réseau | Token réduit l’abus si non divulgué | Le service devient une surface distante inattendue | Bind explicite, test de non-exposition, pas de configuration LAN MVP |
| Fuite logs/capture | Récupérer token ou données métier | Rien après fuite | Aucun | Redaction par allowlist, interdiction payload/en-tête brut |
| Rejeu/retry client | Doubler une action | Clé d’idempotence si implémentée | N’aide pas sans sémantique de déduplication | Idempotence native / stockage dédup borné |
| Client bogué | Spam, payload trop gros, blocage | Peu | Peut dégrader Vitral | Taille max, timeout, quota, backpressure, rate limit simple si justifié |

**Fait :** Vitral est une application Windows Rust avec UI, tray, hotkeys, instance unique et un module vidéo, ce qui rend particulièrement important l’isolement entre une boucle de traitement de commandes externes et les chemins d’exécution UI/média. [github](https://github.com/Bob-Rust)

**Recommandation :** documenter explicitement la promesse de sécurité ACP :

> ACP empêche les appels non autorisés par des clients locaux ordinaires qui ne possèdent pas le secret ou les droits Windows attendus. ACP ne prétend pas protéger Vitral contre un malware déjà exécuté sous le même compte Windows, contre un administrateur local ou contre un processus ayant compromis le profil utilisateur.

## Risques de fiabilité

| Risque | Gravité | Mitigation |
|---|---:|---|
| Deadlock entre transport, verrou d’état et UI | Bloquant | Propriétaire d’état documenté, pas de lock pendant I/O, dispatcher explicite |
| Blocage UI/tray par réseau/audit | Élevé | Exécuteur dédié ou thread de service ; canaux bornés |
| Seconde instance ouvre un second serveur ACP | Élevé | L’ACP appartient exclusivement à l’instance primaire ; tests de seconde instance |
| Port occupé ou pipe résiduel | Élevé | État `degraded` clair ; stratégie de retry bornée ; arrêt propre |
| mpv absent ou transition en cours | Élevé | `UNAVAILABLE` / `BUSY`, pas de détails internes mpv |
| Écriture audit saturant disque | Moyen | Quota, rotation, écriture non bloquante, signal de dégradation |
| Contrat qui fuit structures internes | Élevé | DTO et projection ACP séparés, tests de sérialisation |
| Mutation via fichiers JSON | Bloquant | Aucun endpoint fichier/config ; cas d’usage application seulement |
| Scope trop complexe | Moyen | `read`/`control` d’abord ; admin uniquement si besoin démontré |
| Changement transport après POC | Moyen | Faire du contrat indépendant du transport ; ne migrer que sur décision motivée |

***

# 8. Décisions à valider

| # | Décision à valider | Pourquoi une validation humaine est nécessaire | Recommandation initiale |
|---:|---|---|---|
| D1 | Transport POC | Arbitrage sécurité Windows-native vs simplicité d’écosystème scripts | Pipe JSON ACLé, sauf si inspection démontre un avantage net de HTTP dans le stack existant |
| D2 | Client principal des six premiers mois | Détermine HTTP/pipe, auth, ergonomie, documentation | Scripts locaux + client de test avant MCP/HA |
| D3 | Niveau de sécurité visé | Un token ne couvre pas toutes les menaces locales | Documenter le modèle “même utilisateur compromis” comme hors protection |
| D4 | Portée de `state_revision` | Influence contrat, stockage et conflits | Révision volatile intra-instance seulement |
| D5 | Scopes MVP | Les quatre niveaux imposés sont possiblement excessifs | `read` + `control`, `admin` réservé au cycle du secret |
| D6 | Politique de confirmation | Affecte directement automatisation vs sécurité | Seulement administration et opérations irréversibles |
| D7 | Première commande POC | Elle doit être prouvée, idempotente et non destructive | Choisir après inventaire ; `stop` seulement si sa sémantique est stable |
| D8 | Audit obligatoire ou best-effort | Décide comportement si disque/audit indisponible | Best-effort pour POC ; événement de dégradation ; à renforcer MVP |
| D9 | Politique de secret | DPAPI, Credential Manager, fichier protégé ou combinaison : coût/interop différents | Décider après inspection du stack Windows et des besoins de scripts |
| D10 | Exposition IPv6 loopback | Un bind 127.0.0.1 seul peut créer une sémantique différente de `::1` | Politique explicite et testée si HTTP retenu |
| D11 | Compatibilité Rust/MSRV | Toute nouvelle crate peut affecter build et maintenance | Inspecter `rust-toolchain.toml`, CI et politique actuelle avant choix |
| D12 | Statut d’activation de fenêtre | `app.activate` peut être UI-spécifique et différent d’instance unique | Ne pas mettre dans le POC sans preuve de flux réutilisable |

**Fait :** le dépôt contient `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `deny.toml` et une configuration `.github`, mais l’inspection détaillée de leur contenu, de la CI et de la politique de lints reste nécessaire avant toute recommandation de crate ou runtime. [github](https://github.com/Vital-Rust)

***

# 9. Prompt Perplexity amélioré

```text
Tu es Kilmi, principal software architect, security reviewer Windows, Rust engineer et prompt engineer. Tu travailles sur le dépôt Vitral : `github.com/saulduarte-pdm/vitral`.

# Objectif

Produire un livrable d’architecture exploitable pour le chantier **Application Control Plane (ACP)** de Vitral : un socle local permettant ultérieurement à des scripts, assistants IA locaux et adaptateurs dédiés de lire l’état de Vitral et d’exécuter des commandes métier de manière contrôlée.

Cette étape est exclusivement une revue d’architecture et un inventaire fondé sur le dépôt. Tu ne dois créer, modifier, déplacer, supprimer ou committer aucun fichier, aucune branche, aucune issue et aucune pull request. Ne fournis aucun code applicatif Rust.

# Contexte produit

Vitral est une application desktop Windows écrite en Rust, dédiée à la rotation de fonds d’écran, images et vidéos. Le contexte déclaré indique l’existence d’une UI, d’un tray system, de hotkeys globales, d’une instance unique, de persistance locale dans `%APPDATA%\Vitral\config.json` et `%APPDATA%\Vitral\state.json`, ainsi que d’un IPC nommé vers mpv.

Vitral ne dispose pas encore, à confirmer par inspection, d’une API HTTP applicative, d’une API REST, d’un serveur local de commandes, d’un MCP, d’un MQTT ou d’un pipe nommé destiné au contrôle de Vitral.

Les fichiers de configuration et d’état ne sont pas une API publique. L’ACP ne doit jamais être conçu comme une mutation générique de JSON, de fichiers, de chemins, de commandes shell ou de PowerShell.

# Principes non négociables

1. L’ACP expose des capabilities métier stables, jamais des clics UI, hotkeys, structures Rust internes, fichiers JSON ou appels mpv bruts.
2. Le transport externe ne peut jamais accéder directement à l’état mutable de l’UI ni contourner les règles métier.
3. Toute capability doit correspondre à un comportement réellement observé dans le code, relié à des fichiers, modules, types, méthodes, appelants et préconditions précis.
4. Ne jamais inventer une capability, un type, un module, une méthode, une décision ou une abstraction sans preuve dans le dépôt.
5. Préférer les commandes explicites et idempotentes : `set_*` avant `toggle_*`. Une action ponctuelle non idempotente doit justifier sa sémantique de retry et, si nécessaire, sa clé d’idempotence.
6. Le MVP reste local au poste. Aucun bind LAN, cloud, MCP, MQTT, Home Assistant, Google Home, Alexa ou assistant vocal ne fait partie du POC.
7. MCP, Home Assistant, MQTT et les assistants vocaux sont des adaptateurs futurs au-dessus du contrat ACP ; ils ne doivent pas influencer le noyau ACP sans besoin démontré.
8. Ne jamais exposer l’exécution arbitraire de code, shell, PowerShell, scripts, chemins génériques, fichiers arbitraires ou configuration brute.
9. Les erreurs externes sont stables, machine-readables et ne divulguent ni chemins locaux, ni secrets, ni tokens, ni détails internes.
10. Aucun I/O réseau, IPC, audit ou traitement long ne doit bloquer le thread UI/tray.
11. Aucune structure partagée, aucun `Arc<Mutex<_>>`, `RwLock`, canal ou runtime async ne doit être introduit sans définir son propriétaire logique, ses invariants de concurrence, son exécuteur/thread et les opérations qu’il ne doit jamais bloquer.

# Garde-fous Rust et modularité

- Aucun nouveau fichier Rust ne doit dépasser 800 lignes.
- Dès qu’un nouveau fichier approche 600 lignes, signaler un risque de modularité et proposer un découpage cohérent avant de poursuivre.
- Viser 200 à 500 lignes lorsqu’un découpage naturel existe.
- Ne pas découper artificiellement : chaque module doit représenter une responsabilité identifiable, améliorer la testabilité ou clarifier une frontière de confiance.
- Éviter les modules fourre-tout tels que `utils.rs`, `helpers.rs`, `common.rs`, `manager.rs`, `service.rs` ou un `mod.rs` surchargé.
- Préférer des noms de responsabilité : `contract`, `dispatch`, `authorization`, `audit`, `transport`, `lifecycle`, `handlers`, `state_projection`.
- Les DTO externes ACP doivent être séparés des types du domaine Vitral, avec conversion et validation explicites aux frontières.
- Ne pas introduire de crate, framework réseau, runtime async, macro opaque ou code généré massif sans fiche de justification : rôle, alternatives, maintenance, licence, impact Windows, impact binaire, sécurité, MSRV et compatibilité avec le dépôt existant.
- Les futures implémentations devront éviter `unwrap()`, `expect()` et panic dans les chemins de production et aux frontières externes.
- Les futures implémentations devront exécuter, avant commit : `cargo fmt`, la politique `cargo clippy` explicitement définie, `cargo test`, ainsi que les tests de régression applicables.

# Modèle de menace Windows obligatoire

Avant de recommander HTTP loopback, pipe nommé, token ou stockage de secret, définir explicitement les actifs, adversaires, frontières de confiance, garanties et limites.

Distinguer au minimum :

- processus non privilégié sous le même compte Windows ;
- autre compte Windows sur le même PC ;
- autre session Windows si pertinente ;
- application élevée via UAC ;
- malware exécuté sous le même compte ;
- administrateur local ;
- exposition réseau accidentelle ;
- fuite de token dans logs, captures, URI, fichiers de configuration ou diagnostics.

Expliquer explicitement ce qu’un token local protège et ce qu’il ne peut pas protéger contre un malware exécuté sous le même compte utilisateur.

Évaluer, selon le transport retenu :

- ACL/DACL et identité client pour les named pipes ;
- liaison stricte `127.0.0.1` et politique IPv6 si HTTP ;
- taille maximale des requêtes ;
- timeout et limites de connexions ;
- absence de bind LAN ;
- stockage du secret avec options telles que DPAPI, Windows Credential Manager ou fichier protégé par ACL ;
- rotation/révocation du secret ;
- redaction systématique des données sensibles.

# Instruction d’inspection obligatoire

Avant toute conclusion, inspecte le dépôt et indique la ref Git analysée.

Inspecte au minimum :

1. `Cargo.toml`, `rust-toolchain.toml`, `Cargo.lock`, `deny.toml`, la CI dans `.github/`, les scripts de build et les tests existants.
2. L’arborescence `src/` et les modules liés à :
   - état applicatif ;
   - persistance ;
   - vidéo et IPC mpv ;
   - rotation et média suivant ;
   - profils ;
   - favoris ;
   - sources ;
   - écrans ;
   - UI ;
   - tray ;
   - hotkeys ;
   - instance unique ;
   - démarrage, arrêt, crash et mise à jour si présents.
3. Les TODO, décisions, invariants, documents d’architecture et tests qui affectent l’ACP.
4. Les chemins réels d’exécution : appelants UI/tray/hotkeys, cas d’usage applicatifs, accès au runtime, persistance et synchronisation.

Pour chaque information importante, classer explicitement l’assertion comme :

- `Fait` : confirmé par le dépôt, avec chemin, symbole ou extrait pertinent ;
- `Hypothèse` : plausible mais non démontrée ;
- `Recommandation` : choix proposé ;
- `Décision à valider` : arbitrage produit, sécurité ou maintenance nécessitant validation humaine.

Si une information est absente, indique exactement quels fichiers, modules, types, méthodes ou tests doivent être inspectés pour la confirmer. Ne comble jamais un manque par une invention.

# Travail demandé

## A. Évaluation critique du prompt ACP source

Évalue la conception ACP selon les axes suivants :

| Axe | Points de contrôle |
|---|---|
| Objectif produit | Séparer besoin métier, moyens techniques et intégrations futures |
| Périmètre | Vérifier que POC, MVP et après-MVP restent petits et réalistes |
| Architecture | Domaine / application / ACP core / transport / infrastructure / UI / adaptateurs |
| Rust et modularité | Cohésion des modules, frontières, async, ownership, concurrence, taille de fichiers |
| Capabilities | Noms, granularité, idempotence, préconditions, effets, rollback, disponibilité réelle |
| Contrat | Version, DTO, JSON Schema, OpenAPI, JSON-RPC, erreurs, corrélation, compatibilité |
| État et concurrence | `instance_id`, `state_revision`, `expected_state_revision`, conflit, retry, état transitoire |
| Transport | HTTP loopback versus pipe nommé JSON dans le contexte Windows/Rust réel |
| Sécurité | Token, ACL, permissions, DPAPI/Credential Manager, autres comptes, UAC, malware local, LAN, logs, révocation |
| Autorisation | Utilité réelle des niveaux d’accès ; simplification par scopes minimaux |
| Confirmation humaine | Commandes qui doivent réellement être confirmées sans bloquer les automatisations légitimes |
| Audit | JSONL, redaction, corrélation, rétention, rotation, saturation disque, diagnostic |
| Résilience | Démarrage, arrêt, crash, mise à jour, seconde instance, mpv indisponible, requêtes longues |
| Tests | POC vs MVP, tests unitaires, contrat, auth, intégration, concurrence, non-exposition LAN, instance unique |
| Dépendances | Coût de crates, runtime, framework, MSRV, Windows, sécurité, licence et binaire |
| Évolutivité | MCP/Home Assistant/MQTT réellement découplés du core |
| Prompt engineering | Répétitions, ambiguïtés, présupposés, ordre des décisions, instructions manquantes |
| Collaboration IA | Protection contre hallucinations, changements trop larges, refactors opportunistes et dette automatisée |

Pour chaque faiblesse identifiée, fournir :

- problème ;
- gravité : `bloquant`, `élevé`, `moyen` ou `faible` ;
- conséquence concrète pour Vitral ;
- correction recommandée ;
- intégration requise ou non dans le prompt amélioré.

## B. Inventaire capabilities fondé sur le code

Construis le tableau suivant uniquement à partir de comportements démontrés par le dépôt :

`intention utilisateur → capability.id candidate → fichiers/modules/types/méthodes observés → appelants observés → préconditions → effet → résultat stable observable → idempotence → concurrence → erreurs possibles → statut`

Les statuts permis sont :

- `directement disponible` ;
- `disponible avec extraction/refactor limité` ;
- `incertain` ;
- `absent` ;
- `hors périmètre ACP`.

Interdire une capability POC/MVP si elle n’a pas de chaîne de preuve complète. Ne déduis jamais une capability de son seul nom.

Examiner au moins les intentions suivantes, sans présumer qu’elles existent :

- lecture d’état ;
- arrêt vidéo ;
- pause/reprise explicite ;
- média suivant ;
- changement de profil ;
- favoris ;
- sources ;
- écrans ;
- activation de l’application ;
- rotation ;
- gestion de fichiers ou réglages, qui doit normalement rester hors périmètre.

## C. Architecture ACP améliorée

Propose le plus petit modèle de contrôle viable :

1. Frontières domaine, application, ACP core, transport, infrastructure, UI/tray et adaptateurs.
2. Contrat minimal indépendant du transport :
   - version de protocole ;
   - `request_id` de corrélation ;
   - capability ;
   - paramètres validés ;
   - réponse structurée ;
   - erreurs machine-readables ;
   - comportement de retry ;
   - distinction entre corrélation et clé d’idempotence ;
   - conflits et préconditions ;
   - statut des commandes longues seulement si nécessaire.
3. Projection d’état ACP distincte de `config.json`, `state.json` et types Rust internes.
4. Politique de `instance_id` et `state_revision`, en précisant ce qui se passe après redémarrage.
5. Stratégie d’autorisation minimale : commencer par `read` et `control`, n’ajouter `admin` ou `dangerous` que si le modèle de menace le justifie.
6. Politique de confirmation tray : réservée aux changements de sécurité/politique, administration ou opérations réellement irréversibles ; jamais utilisée pour bloquer une automatisation ordinaire sans justification.
7. Stratégie d’audit JSONL : allowlist de champs, redaction, rétention, rotation, comportement en cas d’échec et isolation du thread UI.
8. Stratégie de lifecycle : démarrage, arrêt, erreur de bind/pipe, seconde instance, crash, mise à jour, mode dégradé.
9. Stratégie de tests progressive.

## D. Comparaison de transport

Comparer HTTP loopback et pipe nommé JSON dans un tableau, sur :

- sécurité locale Windows ;
- authentification et autorisation ;
- ACL et identité de client ;
- risque d’exposition réseau ;
- ergonomie PowerShell/Python ;
- intégration future MCP/Home Assistant ;
- débogage et supervision ;
- dépendances Rust/runtime ;
- démarrage et instance unique ;
- résilience ;
- surface d’attaque ;
- coût de maintenance et testabilité.

Ne proposer une troisième option que si elle répond à un besoin démontré que les deux autres ne couvrent pas.

Recommander un transport POC et un transport MVP seulement avec une justification fondée sur l’état réel du dépôt. Ne recommander aucun changement POC → MVP sans analyser explicitement le coût de migration.

## E. POC, MVP et après-MVP

Sépare clairement :

- **Phase 0 :** inventaire et décisions, sans code ;
- **POC :** un seul transport, lecture d’état, une commande idempotente démontrée, auth minimale, erreur structurée, audit redacted et tests essentiels ;
- **MVP :** trois à cinq capabilities démontrées, lifecycle, scopes proportionnés, audit avec rotation, contrat documenté et tests d’intégration ;
- **Après-MVP :** adaptateurs MCP, Home Assistant, MQTT ou voix, jamais incorporés au cœur ACP.

Le POC ne doit inclure ni LAN, ni cloud, ni MCP, ni MQTT, ni Home Assistant, ni Google Home, ni Alexa, ni confirmation tray, ni gestion générale de tâches longues, ni exécution de commandes, ni accès à fichiers arbitraires.

## F. Backlog et validation

Propose un backlog ACP priorisé en unités petites, testables et réversibles.

Chaque unité doit indiquer :

- objectif ;
- hors périmètre ;
- dépendances ;
- fichiers pressentis à confirmer ;
- critères d’acceptation ;
- tests ;
- risques ;
- invariants ;
- plan de rollback ;
- décision humaine préalable éventuelle.

Ne recommander aucune modification de fichier, branche ou commit à cette étape.

# Format de réponse obligatoire

Réponds en français, strictement dans l’ordre suivant :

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

Règles de présentation :

- Utiliser des tableaux Markdown pour comparaisons, inventaires, priorités et matrices.
- Préfixer tout constat significatif par `Fait`, `Hypothèse`, `Recommandation` ou `Décision à valider`.
- Citer les fichiers, modules, types et méthodes avec leur chemin exact lorsque l’inspection le permet.
- Ne produire aucun code Rust applicatif.
- Ne proposer aucun commit ou changement de fichier.
- Dessiner au maximum deux diagrammes Mermaid, uniquement après les tableaux factuels : flux ACP et limites de confiance/adaptateurs.
- Terminer par les questions bloquantes restantes, mais uniquement si elles ne peuvent pas être résolues par inspection du dépôt.
```

**Fait :** l’analyse initiale a utilisé le connecteur GitHub en lecture seule ; aucune écriture, branche, commit ou fichier n’a été créé ou modifié. Le dépôt contient l’arborescence et les modules cités, mais la présente revue ne doit pas être interprétée comme une confirmation du détail des méthodes internes : l’inventaire capability par capability doit poursuivre l’inspection des contenus, symboles, appelants et tests des modules concernés. [github](https://github.com/Vital-Rust)
