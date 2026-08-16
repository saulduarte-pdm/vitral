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
