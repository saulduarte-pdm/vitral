# Amorce persistee : poser les premiers fonds sans attendre le scan

Idee de l'utilisateur, 2026-08-16, a la suite du chantier
`2026-08-15-latence-demarrage-thread-ui.md`.

## Probleme restant

Apres le lot 2 (refresh hors du thread UI) et le pre-chauffage du scan au
lancement, le clic sur "Demarrer" repond en 4 ms, mais le premier fond
n'apparait qu'une fois le scan termine : ~2 s apres l'ouverture de
l'application. Le pre-chauffage ne supprime cette attente que si l'utilisateur
laisse la fenetre ouverte assez longtemps avant de cliquer. Un utilisateur qui
lance et clique tout de suite attend encore.

Le scan est incompressible (~1,6 a 2,3 s, dont ~1,6 s de purge `exists()` sur
des dizaines de milliers d'entrees vues). La seule facon de poser un fond plus
tot est de ne pas avoir besoin du scan pour le choisir.

## Idee

Persister, en meme temps que le reste de l'etat, les prochains medias que la
rotation allait poser (un par ecran). Au demarrage suivant, ces chemins sont
disponibles immediatement : on peut les poser sans playlist et sans scan, et
laisser le scan de fond rattraper la rotation pour la suite.

## Conception retenue

**Ecrire l'amorce a chaque rotation, pas a la fermeture.** `persist_state()` est
deja appele a chaque pose de fond : y ajouter deux chemins ne coute rien de
plus. Ecrire uniquement a la fermeture rendrait l'amorce absente au demarrage
suivant des que l'application est tuee, plante, ou s'arrete sur une extinction
Windows -- soit exactement les cas ou l'on veut qu'elle serve. La fermeture
propre n'a donc rien de special a faire.

**Champ d'etat.** Ajouter `amorce: Vec<PathBuf>` a `state::State` (a cote de
`seen` et `unreadable`), avec migration depuis un JSON qui ne le porte pas ->
liste vide, comme les champs existants.

**Contenu.** Les medias que la rotation aurait poses au prochain tick, un par
ecran actif. Nombre d'ecrans variable entre deux sessions : la pose doit se
faire sur les ecrans disponibles au moment du demarrage, et l'amorce ne doit
jamais etre supposee de la bonne longueur.

**Utilisation au demarrage.** Sur la bascule "Demarrer" avec playlist vide :
si l'amorce est non vide et que les fichiers existent encore (`exists()` sur
deux chemins, coup negligeable), les poser tout de suite, puis armer/attendre le
scan comme aujourd'hui. Les chemins poses entrent dans `seen` normalement ;
`refresh::filtrer_unseen` les ecarte deja du resultat du scan a la reception, il
n'y a donc pas de double pose a traiter specialement.

## Points a trancher a l'implementation

- Une video en amorce : elle demande mpv, dont le lancement a son propre cout.
  A verifier avant de decider si l'amorce accepte les videos ou se limite aux
  images.
- Amorce dont les fichiers ont disparu (dossier debranche) : retomber
  silencieusement sur le comportement actuel (attendre le scan), sans message
  d'erreur.
- Interaction avec l'ecran noir volontaire (Blackout, stock epuise) : l'amorce
  ne doit pas ressusciter un fond sur un ecran que l'utilisateur a noirci.

## Critere de succes

Application lancee puis "Demarrer" clique immediatement : un fond est visible en
moins de 200 ms, sans attendre la fin du scan.

## Implementation

**Lot 1 (noyau pur, commit 7157c64).** `state::State::amorce` (champ
`Vec<PathBuf>`, `#[serde(default)]`, migration vide comme `seen`/`unreadable`) ;
`Playlist::apercu` (`src/scanner.rs`, lecture seule, ne consomme pas le
curseur) ; `amorce::calculer` et `amorce::lot_utilisable` (`src/amorce.rs`,
calcul pur sans acces disque).

**Lot 2 (cablage, ce lot).**

- Ecriture : `App::persist_state` (`src/main.rs`) recalcule l'amorce a chaque
  appel ou une playlist est chargee, via la fonction pure
  `amorce::doit_recalculer(playlist_chargee: bool) -> bool`. Quand la
  playlist est absente (demarrage, ou pose de l'amorce elle-meme),
  `state.amorce` est laisse tel quel : `doit_recalculer` documente pourquoi
  (recalculer dans ce cas ecraserait l'amorce persistee par du vide juste
  avant d'en avoir besoin).
- Pose : `App::executer_bascule` (`src/app_update.rs`), branche
  `demarrer == true` et `decider_demarrage` different de `Immediat`. Relit
  `wallpaper::monitor_count`, filtre les ecrans par `ecran_utilisable`,
  appelle `amorce::lot_utilisable(&self.state.amorce, &ecrans, &|p| p.exists())`.
  Si le lot est non vide : redimensionne `current_batch`/`previous_batch`
  avant toute pose (meme resize que `apply_batch_on`), pose chaque couple via
  `apply_media_on`, puis `persist_state()` et `rearm_timer()`. La fonction
  pure `amorce::demarrage_apres_scan(amorce_posee: bool) -> bool` decide si
  `demarrage_apres_refresh` doit encore attendre le scan (faux des qu'une
  amorce a ete posee, pour eviter le clignotement decrit dans le
  commentaire de la fonction). Le scan est arme/attendu dans les deux cas
  (amorce posee ou non), inchange par ailleurs. Le chemin
  `DemarrageBascule::Immediat` (playlist deja chargee) n'est pas touche.
- Tests : `src/amorce.rs` (`doit_recalculer_tests`, `demarrage_apres_scan_tests`,
  en plus des tests de `calculer` et `lot_utilisable` herites du lot 1). Le
  cablage lui-meme (COM, shell Windows) n'est pas testable unitairement,
  seules les decisions pures le sont.
- Les `#[allow(dead_code)]` de `amorce::calculer`, `amorce::lot_utilisable` et
  `Playlist::apercu` ont ete retires (ces fonctions sont desormais appelees
  depuis `App`) et leurs commentaires "cablage dans App = lot separe" corriges.

**Reponse aux points a trancher.**

- Videos en amorce : exclues. `amorce::calculer` ne garde que les images
  (`!scanner::is_video`) et `amorce::lot_utilisable` ecarte silencieusement
  toute video presente dans une amorce ecrite par une version anterieure,
  comme un chemin disparu.
- Fichiers disparus : ignores silencieusement. `lot_utilisable` saute tout
  chemin pour lequel `fichier_existe` renvoie faux (aucun message d'erreur,
  aucune trace alarmante) ; si le lot resultant est vide, le comportement est
  strictement celui d'avant ce lot (attente du scan).
- Ecrans exclus manuellement (Blackout, ecran deconnecte) : jamais servis par
  l'amorce, puisque la liste d'ecrans passee a `lot_utilisable` est deja
  filtree par `App::ecran_utilisable` (connexion COM + `disabled_screens`)
  avant l'appel.
