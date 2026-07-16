# Libelles de la revue et de l'historique — afficher la collection plutot que le fichier

Date : 2026-07-17.
Taille : petit (src/rotation.rs, src/ui.rs, tests unitaires).

## Probleme

Les lignes de la revue en cours et de l'historique affichent le nom de fichier brut
(ex. "123546987.png"). Ce nom est souvent opaque et sans signification pour l'utilisateur.
L'information utile est la collection, c'est-a-dire le dossier configure dans
`config.folders` qui contient le fichier.

Le scan est recursif : le dossier parent immediat du fichier peut etre un sous-dossier
intermediaire sans signification (ex. "2024", "janvier"), ce qui rend le parent immediat
aussi peu informatif que le nom du fichier.

Contexte de l'existant :

- `rotation::review_label` (src/rotation.rs, ligne 36) construit le libelle :
  "Ecran N (dims) -- [video] nom_de_fichier". C'est cette fonction qui doit etre
  remplacee ou completee.
- Le libelle est utilise dans src/ui.rs a la ligne 309 :
  `let line = review_label(i, &dims, path);`
- Un mecanisme de survol (`label_elide_px`) est deja en place a la ligne 352 de
  src/ui.rs pour afficher le chemin complet au survol.

## Decision

Remplacer la fonction `review_label` par une nouvelle fonction qui accepte en
parametre supplementaire la liste des dossiers configures (`config.folders`), et
renvoie le format suivant :

```
Ecran N -- [video] <collection>
```

ou `<collection>` est determine ainsi :

1. Chercher quel dossier de `config.folders` est un ancetre du fichier (le chemin du
   fichier commence par le chemin du dossier configure).
2. Si plusieurs dossiers configures correspondent (imbrication), prendre le plus
   specifique (le plus long en nombre de composantes).
3. Utiliser le NOM du dossier configure trouve (composante finale du chemin), pas le
   chemin complet.
4. Repli : si le fichier n'est sous aucun dossier configure, utiliser le nom du
   dossier parent immediat du fichier (comportement actuel sans le nom de fichier).
5. Le prefixe "[video] " est conserve pour les videos.
6. Les dimensions (ex. "1920x1080") sont retirees du libelle principal.

## Details du design

### Nouvelle signature

```rust
pub(crate) fn review_label(
    screen: usize,
    path: &Path,
    folders: &[String],
) -> String
```

Le parametre `dims: &str` est supprime du libelle principal. La valeur calculee dans
`self.review_dims` est conservee dans l'etat de l'application mais est deplacee vers
l'info-bulle (voir ci-dessous).

### Info-bulle au survol

Le mecanisme `label_elide_px(ui, &line, &hover)` est deja appele a la ligne 352 de
src/ui.rs. Le deuxieme argument (le texte au survol) passe de l'affichage du chemin
seul a une chaine combinee :

```
<chemin_complet>
<largeur>x<hauteur>
```

Si les dimensions sont indisponibles ou vides, la ligne dimensions est omise (pas de
ligne vide). Le chemin complet reste toujours present.

### Logique de resolution de la collection (fonction pure)

Extraire la logique de resolution dans une fonction separee et testable :

```rust
pub(crate) fn collection_name(path: &Path, folders: &[String]) -> String
```

Algorithme :

1. Convertir chaque dossier de `folders` en `Path`.
2. Pour chaque dossier, verifier si `path.starts_with(dossier)`.
3. Parmi les dossiers correspondants, garder celui qui a le plus de composantes
   (le plus specifique).
4. Renvoyer le `file_name()` (composante finale) de ce dossier.
5. Si aucun dossier ne correspond : renvoyer le `file_name()` du parent immediat
   de `path`, ou une chaine vide si le parent n'existe pas.

Aucune entree/sortie disque dans cette fonction (pas d'appel a `Path::exists`,
`metadata`, ni lecture de fichiers).

### Appel site dans src/ui.rs

Ligne 309 (actuellement) :

```rust
let line = review_label(i, &dims, path);
```

Apres modification :

```rust
let line = review_label(i, path, &self.config.folders);
```

Ligne 352 (hover text), actuellement `&path.display().to_string()`, devient :

```rust
let hover = if dims.is_empty() {
    path.display().to_string()
} else {
    format!("{}\n{}", path.display(), dims)
};
// puis :
label_elide_px(ui, &line, &hover);
```

La variable `dims` reste calculee comme avant (via `self.review_dims`) et reste
accessible dans la closure pour l'info-bulle.

### Champ `config.folders`

`config.folders` est de type `Vec<String>`. Il est deja accessible dans `App` via
`self.config.folders`. Aucune modification de `Config` ni de la structure de donnees.

## Perimetre et non-objectifs

Perimetre :
- Revue en cours (`ReviewKind::Current`).
- Historique / revue precedente (`ReviewKind::Previous`).
- Les deux partagent le meme rendu dans la boucle de src/ui.rs (ligne 300-356) :
  une seule modification couvre les deux.

Hors perimetre (non-objectifs) :
- Les bannissements : la liste des bannissements affiche deliberement le nom de
  fichier precis, qui reste pertinent pour identifier exactement l'image bannie.
  Aucune modification dans cette section.
- Aucun changement de donnees persistees, de structure `Config`, ni d'API publique
  (`Config::load`, `Config::save`, champs existants).
- Aucun changement de comportement de rotation ou de scan.
- Aucune modification des dimensions calculees dans `review_dims` ni de la duree
  dans `review_durations` : seul leur affichage change (info-bulle vs libelle).

## Tests

Les tests sont ecrits AVANT l'implementation (rouge d'abord, vert apres).
La suite complete `cargo test` doit etre verte a l'issue de l'implementation.

### Cas minimum obligatoires pour `collection_name`

**(a) Fichier directement sous un dossier configure**

```
folders = ["C:/wallpapers/nature"]
path    = "C:/wallpapers/nature/sunset.png"
attendu = "nature"
```

**(b) Fichier sous un sous-dossier d'un dossier configure**

Le sous-dossier "2024" n'est pas un dossier configure ; le dossier racine configure
doit etre retenu.

```
folders = ["C:/wallpapers/nature"]
path    = "C:/wallpapers/nature/2024/janvier/snow.jpg"
attendu = "nature"
```

**(c) Fichier hors de tout dossier configure — repli sur le parent immediat**

```
folders = ["C:/wallpapers/nature"]
path    = "C:/other/archive/file.png"
attendu = "archive"
```

**(d) Ambiguite : plusieurs dossiers configures sont ancetres — le plus specifique gagne**

```
folders = ["C:/wallpapers", "C:/wallpapers/nature"]
path    = "C:/wallpapers/nature/2024/snow.jpg"
attendu = "nature"   // "nature" est plus specifique que "wallpapers"
```

**(e) Aucun dossier configure et aucun parent — chaine vide**

```
folders = []
path    = "file.png"   // pas de composante parent
attendu = ""
```

### Contrainte de non-regression

Les tests existants de `rotation_status`, `format_duration`, et `ecrans_du_lot` doivent
rester verts sans modification.

### Contrainte de style

- `cargo fmt --all --check` vert.
- `cargo clippy --all-targets -- -D warnings` vert.
