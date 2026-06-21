# Mission Claude Code — Wallpaper Rotator

Tu travailles sur un projet Rust natif Windows 11 : un rotateur de fonds d'écran
multiécran, discret, conçu pour une machine de MAO (audio temps réel). Code en
anglais, commentaires et docstrings en français, type hints/annotations partout.

## Contexte technique (ne pas remettre en cause)

- GUI : `eframe`/`egui` minimal (feature `glow`, sans web).
- Multiécran : `IDesktopWallpaper` (COM, `windows-rs`), une image par moniteur.
- Sélecteur de dossier : `rfd` (backend natif Win32).
- Scan non récursif, ponctuel (démarrage / Rafraîchir uniquement).
- Playlist : shuffle + curseur, sans répétition avant épuisement.
- Attente : `request_repaint_after`, comportement dormant, pas de watcher.
- Persistance : `config.json`, écrit seulement sur action utilisateur.
- Contraintes dures : aucune image en RAM, aucune activité disque entre ticks,
  pas de log permanent, pas de cache, pas de DB, pas de miniatures.

Cible de build : `stable-x86_64-pc-windows-msvc`.

---

## Phase 1 — Vérification fonctionnelle

Avant toute écriture de doc, valide que le code compile et se comporte
correctement. Procède dans cet ordre et **rapporte chaque résultat** :

1. **Build complet**
   - `cargo build --release` sur la cible MSVC.
   - Si erreurs de compilation sur l'API `windows-rs` 0.58 (symboles COM),
     corrige en consultant `cargo doc -p windows --open`. Points connus à
     surveiller : `DWPOS_FILL` / `DESKTOP_WALLPAPER_POSITION` dans
     `wallpaper.rs`, et le type retourné par `GetMonitorDevicePathAt`
     (`PWSTR`/`PCWSTR`, méthode `.as_ptr()`).
   - Ne change PAS la philosophie du code pour corriger : adapte seulement
     les signatures d'API au crate réellement résolu.

2. **Lint**
   - `cargo clippy --release -- -D warnings`. Corrige les warnings sans
     introduire de complexité (pas de refactor structurel).
   - `cargo fmt --check` puis `cargo fmt`.

3. **Tests unitaires** — ajoute-les s'ils manquent, dans les modules concernés :
   - `scanner::Playlist` : aucune répétition avant épuisement sur un cycle
     complet ; playlist vide → `None` ; taille de batch == nombre d'écrans ;
     comportement du remélange en bout de liste.
   - `scanner::scan_folders` / filtre d'extension : casse insensible, rejet
     des non-images, dossier illisible ignoré.
   - `config` : round-trip serde, fichier absent → défaut, intervalle clampé
     au minimum.
   - Lance `cargo test` et rapporte le résultat.

4. **Revue des contraintes non testables automatiquement**
   Vérifie par lecture/inspection et confirme explicitement chaque point :
   - aucune image n'est décodée/chargée côté app (délégué au shell) ;
   - aucun `std::fs::write` / log en dehors de `Config::save` sur action ;
   - aucun thread de polling actif ; l'attente repose bien sur le timer egui ;
   - le scan n'est déclenché qu'au démarrage et sur Rafraîchir ;
   - COM initialisé en STA, cohérent avec `rfd`.
   Si un de ces points est violé, signale-le et propose le correctif minimal.

5. **Vérification manuelle à documenter** (tu ne peux pas l'exécuter toi-même,
   liste-la comme checklist dans le README à destination de l'utilisateur) :
   sélection multi-dossiers, affichage liste, suppression d'un dossier,
   Démarrer/Arrêter, Rafraîchir, changement d'intervalle, comportement réel
   sur 1 / 2 / 3 écrans, persistance après redémarrage de l'app.

**Livrable Phase 1** : un court rapport en fin de session listant ce qui
compile, ce qui passe les tests, et tout écart corrigé.

---

## Phase 2 — Fichiers de publication GitHub

Une fois le code validé, crée tous les fichiers nécessaires à une publication
propre. N'invente aucune info : si une donnée manque (nom d'auteur, URL du repo,
licence souhaitée), insère un placeholder explicite `<À COMPLÉTER : ...>` plutôt
que de deviner.

Crée :

1. **`README.md`** (français, c'est la langue du projet) avec :
   - titre + description courte (1-2 phrases) ;
   - badge(s) si pertinent (licence, plateforme Windows) ;
   - section « Fonctionnalités » (liste concise) ;
   - section « Contraintes de conception » résumant le parti pris MAO
     (faible RAM, disque silencieux, pas de watcher) ;
   - « Prérequis » : Windows 11, toolchain Rust, cible `x86_64-pc-windows-msvc` ;
   - « Compilation » : commandes exactes, emplacement du binaire ;
   - « Configuration » : format de `config.json`, où le placer, exemple ;
   - « Utilisation » : description des boutons et du flux ;
   - « Checklist de test manuel » (issue de la Phase 1, point 5) ;
   - « Choix techniques » : 4-5 puces justifiant IDesktopWallpaper, egui, rfd,
     timer dormant ;
   - « Limites connues » (ex. : non récursif, comportement si plus d'écrans
     que d'images) ;
   - « Licence ».

2. **`LICENSE`** — demande/place un placeholder pour le choix
   (`<À COMPLÉTER : MIT / Apache-2.0 / ...>`). Si MIT ou Apache-2.0 est choisi
   ultérieurement, prépare le texte standard correspondant en commentaire ou
   note. Ne signe pas de copyright avec un nom inventé.

3. **`.gitignore`** adapté à Rust : `/target`, `**/*.rs.bk`, `Cargo.lock`
   (garde-le versionné pour un binaire — explique le choix en commentaire),
   `config.json` (config locale utilisateur, ne pas committer), artefacts IDE
   (`.vscode/`, `.idea/`), fichiers Windows (`Thumbs.db`, `desktop.ini`).

4. **`CHANGELOG.md`** — format Keep a Changelog, une entrée `## [0.1.0]`
   initiale décrivant la première version.

5. **`CONTRIBUTING.md`** — court : style (anglais code / français commentaires),
   commandes `fmt` + `clippy` + `test` à passer avant PR, périmètre du projet
   (rester minimaliste, refuser les features qui augmentent RAM/disque).

6. **`.github/workflows/ci.yml`** — CI GitHub Actions sur `windows-latest` :
   `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo build --release`,
   `cargo test`. Déclenché sur push et pull_request.

7. **`config.example.json`** — vérifie qu'il existe et est cohérent avec la
   structure `Config` réelle ; corrige si divergence.

8. (Optionnel, si pertinent) **`.github/workflows/release.yml`** — sur tag
   `v*`, build release Windows et upload du `.exe` en artefact de release.
   Place-le seulement si tu juges le projet prêt ; sinon mentionne-le dans le
   CHANGELOG comme évolution future.

**Contraintes d'écriture des docs :**
- factuel, dense, pas de remplissage marketing ;
- toute commande doit être copiable telle quelle et correcte pour PowerShell ;
- cohérence stricte entre README et code réel (noms de fichiers, champs config,
  commandes) — si tu as modifié le code en Phase 1, répercute ici.

**Livrable Phase 2** : l'arborescence complète prête à
`git init && git add . && git commit`, avec la liste des placeholders restant
à compléter par l'utilisateur.

---

## Règle générale

Ne pas ajouter de fonctionnalité, dépendance ou abstraction non demandée. En cas
de doute entre deux approches, choisir la plus simple et la signaler. Si une
correction d'API Windows touche le comportement observable, le documenter dans
le rapport de Phase 1.
