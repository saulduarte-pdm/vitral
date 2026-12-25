# Epuisement par historique des images vues

Date : 2026-06-24

## Contexte

Aujourd'hui la rotation est sans fin : la `Playlist` (`src/scanner.rs`) fusionne
toutes les images des dossiers en une liste melangee et **remelange a
l'epuisement**, donc les memes images reviennent indefiniment. La configuration
(`src/config.rs`) n'est ecrite que sur action utilisateur ; aucune ecriture
periodique.

L'utilisateur veut : une fois toutes les images d'un dossier affichees une fois,
arreter de les proposer, l'indiquer dans l'interface, et **se souvenir de
lancement en lancement** des images deja vues afin de garantir des images
differentes.

## Exigences

- Suivi d'un historique des images **vues**, persistant entre lancements.
- Un dossier est "epuise" quand toutes ses images (hors bannies) sont dans
  l'historique.
- La rotation ne tire que des images **non vues**, parmi les dossiers non
  epuises. Plusieurs dossiers : quand A est epuise, l'interface l'indique et on
  ne propose plus que B jusqu'a son epuisement ; quand tous sont epuises, arret
  complet.
- L'interface indique, par dossier, un compteur `vues/total` et l'etat epuise.
- Reinitialisation **manuelle uniquement** : bouton par dossier et bouton global
  qui effacent l'historique et relancent un cycle.
- Une image neuve (jamais vue), detectee au Rafraichir/redemarrage, reactive
  automatiquement son dossier (elle n'est pas dans l'historique).

## Approche retenue

Fichier d'etat separe (approche 1 parmi trois evaluees ; approches "tout dans
Config" et "ordre + curseur persistes" rejetees). Le `Config` (reglages durables)
reste propre et ecrit rarement ; l'etat volatil (historique) est isole dans son
propre fichier, robuste au crash.

## Conception

### 1. Modele de donnees et persistance

Nouveau module `src/state.rs`, calque sur `config.rs` :

```rust
pub struct State {
    pub seen: Vec<PathBuf>,   // images deja affichees (chemins absolus)
}
```

- Fichier `state.json` a cote de l'executable, distinct de `config.json`.
- `State::load(path)` / `State::save(path) -> io::Result<()>` comme `Config`
  (fichier absent ou invalide -> etat vide).
- En memoire, l'App tient un `HashSet<PathBuf>` pour les tests d'appartenance ;
  serialisation en `Vec` sur disque.
- `seen` ne contient que des images reellement affichees. Les bannies/corbeille
  restent gerees par `config.banned` (inchange).

### 2. Comportement de la Playlist

Changement central : plus de remelange a l'epuisement.

- `Playlist::new(paths)` recoit des chemins deja filtres (non bannis **et** non
  vus). Melange une fois.
- `next_batch(count)` avance le curseur **sans remelanger** ; en fin de liste,
  renvoie ce qui reste (0 a `count` elements), puis `None` aux appels suivants.
- L'App, apres chaque tirage, ajoute les chemins tires a `seen` et appelle
  `state.save()` (ecriture pilotee par l'evenement "fond affiche", pas un timer ;
  negligeable a un intervalle >= 5 s).
- `remove` (ban/corbeille) : inchange.

### 3. Changements UI (`src/main.rs`)

- Liste des dossiers : a cote de chaque dossier, compteur `vues/total`
  (ex. `12/12`), libelle "epuise" quand tout est vu, et petit bouton
  "Recommencer" qui retire les images de ce dossier de `seen`.
- Bouton global "Tout reinitialiser le cycle" : vide `seen`, puis `refresh()`.
- Statut, trois cas distincts :
  - aucun fichier scanne -> "Aucune image. Clique sur Rafraichir." (existant) ;
  - des images existent mais toutes vues -> "Toutes les images ont ete vues.
    Recommencer ?" et `running = false` ;
  - sinon -> "N image(s) a voir".

### 4. Cas limites (decisions explicites)

- Moins d'images neuves que d'ecrans : remplir les ecrans possibles, marquer ces
  images vues, laisser les autres ecrans sur leur fond actuel, passer en etat
  epuise.
- Image neuve dans un dossier epuise : detectee au prochain Rafraichir /
  redemarrage ; absente de `seen`, elle reactive le dossier.
- Image bannie/corbeille : retiree de `order` ; ne compte ni dans `total` ni
  dans `seen`.
- `seen` referencant un fichier disparu : ignore silencieusement ; les entrees
  orphelines sont purgees au `refresh` pour eviter que `state.json` n'enfle.

## Tests

- `state.rs` : round-trip, fichier absent -> vide, migration d'un fichier sans
  champ.
- `scanner.rs` : `next_batch` ne remelange plus (epuisement -> `None`) ; batch
  partiel quand `count` depasse le restant ; helper de statut par dossier
  (`vues/total`).
- `main.rs` : logique de statut (trois cas) extraite en fonction pure testable ;
  pas de test GUI.

Chaque point suit la discipline du depot : un test qui echoue avant, passe apres,
suite complete verte, API publique inchangee la ou ce n'est pas requis, pas
d'emoji.
