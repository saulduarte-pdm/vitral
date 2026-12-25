# Design - Scan recursif, polissage UI et maintenance CI

Date : 2026-06-24

Quatre ameliorations independantes, regroupees dans un seul chantier. Aucune n'est
un correctif de bug ; ce sont des ajouts de confort et de la maintenance.

## 1. Scan recursif des sous-dossiers

### Probleme

Le scan est volontairement non recursif (`scanner.rs` : un dossier configure = ses
fichiers directs). Les images rangees dans des sous-dossiers sont ignorees.

### Conception

- `scanner.rs` : la signature passe a
  `scan_folders(folders: &[PathBuf], recursive: bool) -> Vec<PathBuf>`.
  - `recursive == false` : comportement actuel inchange (lecture du repertoire direct).
  - `recursive == true` : parcours du sous-arbre de chaque dossier via une pile
    iterative (pas de recursion de pile, pas de crate externe type walkdir pour
    rester minimaliste). Les entrees de type lien symbolique de repertoire sont
    ignorees afin d'eviter les boucles et les reparse points Windows.
  - Dans les deux modes : seules les metadonnees d'entree sont lues, aucun fichier
    image n'est ouvert ; les dossiers illisibles restent ignores silencieusement.

- `config.rs` : nouveau champ `recursive: bool` sur `Config`.
  - `#[serde(default = "default_recursive")]` ou `default_recursive()` renvoie `true`.
  - `Config::default()` initialise `recursive` a `true`.
  - Consequence migration : une `config.json` existante sans le champ se charge avec
    `recursive == true` (la recursivite s'active a la mise a jour, comportement voulu).

- `main.rs::refresh` : l'unique appel a `scan_folders` (deja par dossier, ligne ~228)
  recoit `self.config.recursive`. Le cache `folder_images` agrege donc le dossier et
  tous ses descendants ; le compteur `vues/total` par dossier reflete ce total sans
  changement de logique.

- UI (`main.rs`) : une case a cocher unique
  **« Inclure les sous-dossiers »** placee sous la liste des dossiers (avant le reglage
  d'intervalle). Au changement (`.changed()`), on met a jour `self.config.recursive`,
  on appelle `persist()` (ecriture config) puis `refresh()` (rescan immediat).

### Tests

- Recursif : un dossier contenant une image directe et un sous-dossier contenant une
  autre image -> `scan_folders(.., true)` renvoie les deux. (Echoue avant, passe apres.)
- Non recursif : le meme arbre avec `recursive == false` ne renvoie que l'image directe.
- Migration : une config sans champ `recursive` se charge avec `recursive == true`.
- Round-trip config : `recursive` est preserve par save/load.

Les appels existants a `scan_folders` dans les tests sont mis a jour avec le nouvel
argument.

## 2. Bouton « Recommencer » grise a zero vue

### Probleme

Le bouton « Recommencer » d'un dossier n'apparait que si `vues > 0`, ce qui fait
apparaitre/disparaitre le bouton de facon incoherente entre dossiers.

### Conception

`main.rs` (~ligne 544) : le bouton est toujours rendu mais desactive tant que
`vues == 0`, via `ui.add_enabled(seen > 0, egui::Button::new("Recommencer").small())`.
Le comportement au clic est inchange (reset des vues du dossier). Aucun test
automatise (rendu egui) ; verification manuelle.

## 3. README a jour

`README.md` : ajouter la mention des fonctionnalites livrees mais absentes de la
description :

- Arret a l'epuisement + historique des images vues (compteur vues/total par dossier,
  bouton « Recommencer », « Tout reinitialiser le cycle »).
- Option « Inclure les sous-dossiers » (scan recursif).
- Reference de version courante (v0.2.0).

L'emplacement exact (section fonctionnalites existante) est decide a la lecture du
fichier au moment de l'implementation. Pas d'emoji.

## 4. Maintenance CI

### Probleme

Les runs Release affichent l'avertissement « Node.js 20 is deprecated » car
`actions/checkout@v4` et `softprops/action-gh-release@v2` ciblent Node 20.

### Conception

- `.github/workflows/ci.yml` et `release.yml` : monter `actions/checkout` vers la
  derniere majeure ciblant Node 24. La version exacte est verifiee (existence du tag)
  avant commit, jamais devinee.
- `softprops/action-gh-release` : verifier s'il existe une release ciblant Node 24.
  Si oui, monter ; sinon la laisser en l'etat et le documenter (avertissement
  residuel non bloquant).

But : reduire ou supprimer l'avertissement, sans changer le comportement des
workflows. Validation : les workflows doivent rester verts (CI sur la PR/branche,
Release au prochain tag).

## Barriere de qualite

- `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (34 tests existants + nouveaux) verts.
- Verification manuelle de l'UI : case « Inclure les sous-dossiers » qui rescanne,
  comptage incluant les sous-dossiers, bouton « Recommencer » grise a zero vue.

## Hors perimetre

- Pas de reglage recursif par dossier (YAGNI ; une case globale suffit).
- Pas de publication de release dans ce chantier ; les entrees iront dans
  `CHANGELOG [Non publie]` et une future `v0.3.0` (minor) les publiera separement.
