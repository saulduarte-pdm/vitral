# Scan recursif, polissage UI et maintenance CI - Plan d'implementation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ajouter le scan recursif optionnel des sous-dossiers, griser le bouton « Recommencer » a zero vue, mettre le README a jour et monter les actions GitHub (Node 20 deprecated).

**Architecture:** Le scan reste centralise dans `scanner::scan_folders`, qui recoit un drapeau `recursive` lu depuis `Config` (persiste, defaut vrai). L'UICheckbox declenche un rescan. Le reste est du polissage UI et de la documentation.

**Tech Stack:** Rust, eframe/egui 0.29, serde, GitHub Actions.

**Contraintes transverses :** pas d'emoji (code et doc) ; chaque point a un test qui echoue avant / passe apres quand il est testable ; barriere complete verte (`cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`) avant chaque commit de code.

**Spec :** `docs/superpowers/specs/2026-06-24-recursif-ui-ci-design.md`

---

## Fichiers touches

- `src/scanner.rs` : signature `scan_folders` + parcours recursif + tests.
- `src/config.rs` : champ `recursive` + migration + tests.
- `src/main.rs` : passage du drapeau au scan, case a cocher UI, bouton « Recommencer » grise.
- `README.md` : fonctionnalites, table de config, utilisation, limites connues, checklist.
- `.github/workflows/ci.yml` et `.github/workflows/release.yml` : versions d'actions.

---

## Task 0 : Branche de travail

- [ ] **Step 1 : Verifier le depot et creer la branche**

Verifier qu'on est bien dans le bon depot, sur `main` propre, puis brancher.

Run :
```powershell
git -C <session> remote -v
git -C <session> status --short
git -C <session> switch -c feature/recursif-ui-ci
```
Attendu : remote `origin` = `https://github.com/Sauldu/iwallpaper.git`, statut vide, nouvelle branche creee.

---

## Task 1 : Scan recursif dans `scanner.rs`

**Files:**
- Modify: `src/scanner.rs` (fonction `scan_folders`, lignes ~17-31)
- Test: `src/scanner.rs` (module `tests`)

- [ ] **Step 1 : Ecrire les tests qui echouent**

Ajouter ces deux tests dans le module `#[cfg(test)] mod tests` de `src/scanner.rs` (apres `scan_ignore_dossier_illisible`) :

```rust
    #[test]
    fn scan_recursif_inclut_les_sous_dossiers() {
        let dir = make_dir(&["top.jpg", "notes.txt"]);
        let sub = dir.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("deep.png"), b"x").unwrap();
        let found = scan_folders(std::slice::from_ref(&dir), true);
        assert_eq!(found.len(), 2); // top.jpg + sub/deep.png
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_non_recursif_ignore_les_sous_dossiers() {
        let dir = make_dir(&["top.jpg"]);
        let sub = dir.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("deep.png"), b"x").unwrap();
        let found = scan_folders(std::slice::from_ref(&dir), false);
        assert_eq!(found.len(), 1); // seulement top.jpg
        let _ = std::fs::remove_dir_all(&dir);
    }
```

- [ ] **Step 2 : Verifier que ca ne compile pas / echoue**

Run : `cargo test --lib scanner 2>&1`
Attendu : erreur de compilation (`scan_folders` prend 1 argument, 2 fournis) sur les nouveaux tests et sur les appels existants.

- [ ] **Step 3 : Modifier `scan_folders` (signature + recursion)**

Remplacer la fonction `scan_folders` (et son doc-comment) par :

```rust
/// Scanne les dossiers fournis et renvoie la liste des chemins d'images valides.
///
/// Si `recursive` est vrai, le parcours descend dans les sous-dossiers via une
/// pile iterative. Les liens symboliques de repertoire ne sont pas suivis :
/// `DirEntry::file_type` ne traverse pas les liens, donc un repertoire lie a son
/// `is_dir()` faux et n'est jamais empile (pas de boucle ni de reparse point).
///
/// Ne lit que les metadonnees d'entree de repertoire ; n'ouvre jamais les
/// fichiers image. Les dossiers illisibles sont ignores silencieusement.
pub fn scan_folders(folders: &[PathBuf], recursive: bool) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let mut stack: Vec<PathBuf> = folders.to_vec();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if file_type.is_dir() {
                if recursive {
                    stack.push(path);
                }
            } else if is_image(&path) {
                paths.push(path);
            }
        }
    }
    paths
}
```

- [ ] **Step 4 : Mettre a jour les appels existants dans les tests**

Dans `src/scanner.rs`, les deux tests existants appellent `scan_folders` avec un seul argument. Ajouter `, false` :

- Dans `scan_filtre_les_images_et_ignore_le_reste` :
  `let found = scan_folders(std::slice::from_ref(&dir), false);`
- Dans `scan_ignore_dossier_illisible` :
  `let found = scan_folders(&[missing, dir.clone()], false);`

- [ ] **Step 5 : Mettre a jour le doc-comment d'en-tete du module**

En haut de `src/scanner.rs`, remplacer la ligne :
`//! Le scan est non récursif et ponctuel (démarrage / Rafraîchir uniquement).`
par :
`//! Le scan est ponctuel (démarrage / Rafraîchir) et recursif sur option.`

- [ ] **Step 6 : Verifier que les tests passent**

Run : `cargo test --lib scanner 2>&1 | Select-Object -Last 5`
Attendu : tous les tests `scanner` passent (les 2 nouveaux inclus).

- [ ] **Step 7 : Commit**

```powershell
git add src/scanner.rs
git commit -m @'
feat(scanner): scan recursif optionnel des sous-dossiers

scan_folders prend un drapeau `recursive` ; parcours iteratif par pile, les
liens symboliques de repertoire ne sont pas suivis. Mode non recursif inchange.

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>
'@
```

---

## Task 2 : Champ `recursive` dans `Config`

**Files:**
- Modify: `src/config.rs` (struct `Config`, `impl Default`, helper)
- Test: `src/config.rs` (module `tests`)

- [ ] **Step 1 : Ecrire les tests qui echouent**

Ajouter dans le module `tests` de `src/config.rs` :

```rust
    #[test]
    fn config_sans_recursive_migre_vers_true() {
        let path = temp_path("recursive_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.recursive);
        let _ = std::fs::remove_file(&path);
    }
```

Modifier aussi le test `round_trip_preserve_les_donnees` : le litteral `Config { ... }` doit inclure le nouveau champ. Mettre `recursive: false` pour prouver que la valeur (differente du defaut) est preservee :

```rust
        let config = Config {
            folders: vec![PathBuf::from("C:/a"), PathBuf::from("D:/b")],
            interval_secs: 600,
            banned: vec![PathBuf::from("C:/a/bad.jpg")],
            hotkeys: Hotkeys::default(),
            recursive: false,
        };
```

- [ ] **Step 2 : Verifier que ca ne compile pas**

Run : `cargo test --lib config 2>&1`
Attendu : erreur de compilation (`recursive` inconnu / champ manquant dans le litteral `Config`).

- [ ] **Step 3 : Ajouter le champ et le helper**

Dans `src/config.rs`, ajouter le champ a la struct `Config` (apres `hotkeys`) :

```rust
    /// Inclure les sous-dossiers lors du scan (scan recursif).
    #[serde(default = "default_recursive")]
    pub recursive: bool,
```

Ajouter la fonction helper juste avant `impl Default for Config` :

```rust
/// Valeur par defaut du champ `recursive` (vrai) pour les configs anciennes
/// qui ne contiennent pas encore le champ.
fn default_recursive() -> bool {
    true
}
```

Dans `impl Default for Config`, ajouter `recursive: true,` apres `hotkeys: Hotkeys::default(),`.

- [ ] **Step 4 : Verifier que les tests passent**

Run : `cargo test --lib config 2>&1 | Select-Object -Last 5`
Attendu : tous les tests `config` passent (migration + round-trip inclus).

- [ ] **Step 5 : Commit**

```powershell
git add src/config.rs
git commit -m @'
feat(config): champ recursive persiste (defaut vrai, migration)

Config.recursive controle le scan recursif ; serde default a true pour les
config.json existantes. Round-trip et migration couverts par les tests.

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>
'@
```

---

## Task 3 : Cablage du scan et case a cocher UI

**Files:**
- Modify: `src/main.rs` (`refresh` ~ligne 228 ; bloc UI ~ligne 572)

- [ ] **Step 1 : Passer le drapeau au scan**

Dans `src/main.rs`, methode `refresh`, remplacer :
```rust
                let imgs: Vec<PathBuf> = scan_folders(std::slice::from_ref(folder))
```
par :
```rust
                let imgs: Vec<PathBuf> = scan_folders(std::slice::from_ref(folder), self.config.recursive)
```

- [ ] **Step 2 : Ajouter la case a cocher**

Dans `src/main.rs`, juste apres la fermeture du bloc du bouton « Tout réinitialiser le cycle » (la ligne `}` qui suit `self.status = "Cycle réinitialisé.".into();`) et AVANT `ui.separator();`, inserer :

```rust

            ui.add_space(4.0);
            let mut recursive = self.config.recursive;
            if ui
                .checkbox(&mut recursive, "Inclure les sous-dossiers")
                .changed()
            {
                self.config.recursive = recursive;
                self.persist();
                self.refresh();
            }
```

- [ ] **Step 3 : Barriere verte**

Run :
```powershell
cargo fmt --all --check; cargo clippy --all-targets -- -D warnings 2>&1 | Select-Object -Last 3; cargo test 2>&1 | Select-Object -Last 3
```
Attendu : fmt OK, clippy sans warning, tous les tests verts.

- [ ] **Step 4 : Verification manuelle (UI)**

Fermer toute instance qui verrouille l'exe, puis :
```powershell
Get-Process wallpaper-rotator -ErrorAction SilentlyContinue | Stop-Process -Force
cargo run --release
```
Verifier : la case « Inclure les sous-dossiers » est presente, cochee par defaut ; la decocher puis recocher fait varier le total `vues/total` d'un dossier contenant des sous-dossiers d'images.

- [ ] **Step 5 : Commit**

```powershell
git add src/main.rs
git commit -m @'
feat(ui): case "Inclure les sous-dossiers" + cablage du scan recursif

refresh passe config.recursive a scan_folders ; la case persiste le reglage
et relance un scan immediat.

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>
'@
```

---

## Task 4 : Bouton « Recommencer » grise a zero vue

**Files:**
- Modify: `src/main.rs` (bloc compteur ~lignes 542-546)

- [ ] **Step 1 : Remplacer le rendu conditionnel par un bouton desactivable**

Dans `src/main.rs`, remplacer :
```rust
                            // Recommencer ce dossier : actif seulement si des
                            // images de ce dossier sont vues.
                            if seen > 0 && ui.small_button("Recommencer").clicked() {
                                reset_folder = Some(i);
                            }
```
par :
```rust
                            // Recommencer ce dossier : toujours visible, inactif
                            // tant qu'aucune image de ce dossier n'est vue.
                            if ui
                                .add_enabled(seen > 0, egui::Button::new("Recommencer").small())
                                .clicked()
                            {
                                reset_folder = Some(i);
                            }
```

- [ ] **Step 2 : Barriere verte**

Run :
```powershell
cargo fmt --all --check; cargo clippy --all-targets -- -D warnings 2>&1 | Select-Object -Last 3; cargo test 2>&1 | Select-Object -Last 3
```
Attendu : fmt OK, clippy sans warning, tests verts.

- [ ] **Step 3 : Verification manuelle (UI)**

Relancer l'app ; un dossier a `0/N` affiche le bouton « Recommencer » grise (inactif) ; un dossier avec des vues l'affiche actif.

- [ ] **Step 4 : Commit**

```powershell
git add src/main.rs
git commit -m @'
feat(ui): bouton Recommencer toujours visible, grise a zero vue

add_enabled(seen > 0, ...) au lieu de masquer le bouton, pour une presentation
coherente entre dossiers. Comportement au clic inchange.

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>
'@
```

---

## Task 5 : Mise a jour du README

**Files:**
- Modify: `README.md`

Aucun test automatise. Verifier apres coup que le fichier reste coherent (pas d'emoji).

- [ ] **Step 1 : Fonctionnalites (arret a l'epuisement)**

Remplacer la ligne :
`- Ordre aléatoire sans répétition avant épuisement de la liste.`
par :
`- Ordre aléatoire sans répétition ; la rotation s'arrête une fois toutes les images vues (historique des vues persistant).`

- [ ] **Step 2 : Fonctionnalites (compteur + recursif)**

Juste apres la ligne :
`- Configuration persistée en JSON, écrite uniquement sur action utilisateur.`
inserer :
```markdown
- Compteur « vues / total » par dossier, avec « Recommencer » par dossier et
  « Tout réinitialiser le cycle » (réinitialisation manuelle des vues).
- Scan des sous-dossiers optionnel (case « Inclure les sous-dossiers »).
```

- [ ] **Step 3 : Table de configuration**

Remplacer la ligne `folders` de la table :
`| `folders`       | liste de chemins  | Dossiers sources scannés (non récursif).                                                               |`
par :
`| `folders`       | liste de chemins  | Dossiers sources scannés (sous-dossiers inclus si `recursive` est vrai).                                |`

Ajouter, juste apres la ligne `hotkeys` de la table :
`| `recursive`     | booléen           | Inclure les sous-dossiers lors du scan. Absent => vrai (récursif).                                      |`

- [ ] **Step 4 : Section Utilisation (case + compteur)**

Juste apres la puce :
```markdown
- **Rafraîchir les dossiers** : rescanne tous les dossiers et reconstruit la
  liste de lecture mélangée.
```
inserer :
```markdown
- **Inclure les sous-dossiers** : case à cocher (activée par défaut) ; activée,
  le scan descend aussi dans les sous-dossiers des dossiers listés. Tout
  changement relance un scan.
- **Compteur par dossier** : chaque dossier affiche « vues / total » (mention
  « épuisé » quand tout est vu), un bouton **Recommencer** (efface les vues de
  ce dossier, inactif si aucune vue) et, plus bas, **Tout réinitialiser le
  cycle** pour remettre tous les dossiers à zéro vue.
```

- [ ] **Step 5 : Limites connues (corriger les mentions perimees)**

Remplacer :
```markdown
- Scan **non récursif** : seules les images directement contenues dans les
  dossiers listés sont prises en compte (pas les sous-dossiers).
```
par :
```markdown
- Scan récursif **optionnel** : par défaut les sous-dossiers sont inclus ;
  décocher « Inclure les sous-dossiers » limite le scan aux images directement
  contenues dans les dossiers listés.
```

Remplacer :
```markdown
- Le mélange étant aléatoire, deux lots consécutifs peuvent réutiliser une image
  juste après un remélange de fin de liste, mais jamais avant épuisement complet
  du cycle en cours.
```
par :
```markdown
- La rotation s'arrête une fois toutes les images vues : aucune image n'est
  reproposée tant que le cycle n'est pas réinitialisé (« Recommencer » ou « Tout
  réinitialiser le cycle ») ou qu'une nouvelle image n'apparaît dans un dossier.
```

- [ ] **Step 6 : Checklist de test manuel**

Juste apres la puce :
`- [ ] Rafraîchir après ajout/retrait de fichiers dans un dossier.`
inserer :
```markdown
- [ ] **Inclure les sous-dossiers** : cocher/décocher la case, vérifier que le
      total d'un dossier contenant des sous-dossiers d'images change en
      conséquence.
- [ ] **Recommencer grisé** : un dossier à 0 vue affiche le bouton
      « Recommencer » inactif (grisé) ; un dossier avec des vues l'affiche actif.
```

- [ ] **Step 7 : Commit**

```powershell
git add README.md
git commit -m @'
docs(readme): scan recursif optionnel, compteur/epuisement, corrections

Documente la case "Inclure les sous-dossiers", le compteur vues/total par
dossier et l'arret a l'epuisement ; corrige les mentions perimees (scan non
recursif, remelange de fin de liste).

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>
'@
```

---

## Task 6 : Maintenance CI (versions d'actions)

**Files:**
- Modify: `.github/workflows/ci.yml`, `.github/workflows/release.yml`

Contexte : `actions/checkout@v4` et `softprops/action-gh-release@v2` ciblent Node 20 (avertissement de deprecation). Versions verifiees existantes : `actions/checkout` jusqu'a `v7`, `softprops/action-gh-release` jusqu'a `v3.0.1`. On vise la premiere majeure Node 24 pour `checkout` (`v5`) et `v3` pour `action-gh-release`.

- [ ] **Step 1 : ci.yml**

Dans `.github/workflows/ci.yml`, remplacer les deux occurrences :
`- uses: actions/checkout@v4`
par :
`- uses: actions/checkout@v5`

- [ ] **Step 2 : release.yml**

Dans `.github/workflows/release.yml`, remplacer :
`        uses: actions/checkout@v4`
par :
`        uses: actions/checkout@v5`

et remplacer :
`        uses: softprops/action-gh-release@v2`
par :
`        uses: softprops/action-gh-release@v3`

- [ ] **Step 3 : Verifier qu'il ne reste plus de v4/v2 vises**

Run :
```powershell
Select-String -Path .github/workflows/*.yml -Pattern 'checkout@v4|action-gh-release@v2'
```
Attendu : aucune correspondance.

- [ ] **Step 4 : Commit**

```powershell
git add .github/workflows/ci.yml .github/workflows/release.yml
git commit -m @'
ci: monter les actions vers Node 24 (checkout v5, action-gh-release v3)

Supprime l'avertissement "Node.js 20 is deprecated" sur les runs CI et Release.

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>
'@
```

Note : la validation reelle de ce lot intervient au prochain run CI (push de la branche / PR) ; la barriere locale (fmt/clippy/test) ne couvre pas les workflows.

---

## Cloture du chantier

- [ ] **Step 1 : Barriere complete finale**

Run :
```powershell
cargo fmt --all --check; cargo clippy --all-targets -- -D warnings 2>&1 | Select-Object -Last 3; cargo test 2>&1 | Select-Object -Last 5
```
Attendu : fmt OK, clippy sans warning, tous les tests verts (34 existants + 3 nouveaux = 37).

- [ ] **Step 2 : Mettre a jour le CHANGELOG [Non publie]**

Dans `CHANGELOG.md`, sous `## [Non publié]`, creer une sous-section `### Ajouté` (et `### Modifié` si besoin) avec :
```markdown
### Ajouté

- Scan optionnel des sous-dossiers (case « Inclure les sous-dossiers », champ
  `recursive` dans `config.json`, activé par défaut).

### Modifié

- Le bouton « Recommencer » d'un dossier est désormais toujours visible, grisé
  tant qu'aucune image de ce dossier n'a été vue.
```
Commit :
```powershell
git add CHANGELOG.md
git commit -m @'
docs(changelog): scan recursif et bouton Recommencer grise (Non publie)

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>
'@
```

- [ ] **Step 3 : Decider de l'integration**

Utiliser la skill `superpowers:finishing-a-development-branch` pour choisir : merge fast-forward dans `main` + push, et eventuelle release `v0.3.0` (decision separee de l'utilisateur).

---

## Self-review (couverture spec)

- Spec 1 (scan recursif) : Tasks 1, 2, 3. Couvert.
- Spec 2 (bouton grise) : Task 4. Couvert.
- Spec 3 (README) : Task 5. Couvert.
- Spec 4 (CI) : Task 6. Couvert.
- Barriere qualite : Tasks 3/4 + Cloture Step 1. Couvert.
- Hors perimetre (pas de reglage par dossier, pas de release ici) : respecte ; release renvoyee a la cloture comme decision separee.
