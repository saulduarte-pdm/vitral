# Chantier: supprimer le gel de l'interface au demarrage de la rotation

## Pourquoi

Enjeu d'ADOPTION, pas de confort. Un utilisateur qui decouvre l'application clique sur
"Demarrer" et n'obtient rien pendant deux secondes. Le reflexe est de recliquer, pas
d'attendre : l'outil parait casse au premier contact, avant meme d'avoir montre ce qu'il sait
faire.

Le correctif du 2026-08-15 (voir docs/archive/specs/2026-07-27-bug-play-plusieurs-clics.md) a rendu le
clic PERCEPTIBLE : retour visuel au survol et a l'appui, bascule du libelle peinte avant le
travail, bouton inerte pendant l'action pour absorber les clics d'insistance. Il n'a PAS
supprime la latence elle-mesure. L'interface est toujours gelee environ deux secondes.

## Mesure existante

Journal de production, binaire instrumente du 2026-08-15 :

```
21:09:14.573  pointeur pressed=true
21:09:14.660  pointeur pressed=false
21:09:14      running=true cause=bouton demarrer/arreter
21:09:16      lot applique: 2 ecran(s)
```

Environ deux secondes entre le clic et le premier effet. Aucune frame n'est peinte pendant ce
temps : tout est synchrone dans `App::update`.

## Ce qui se passe pendant ces deux secondes

`executer_bascule(true)` -> `apply_next` -> `apply_batch_on`, et pour chaque ecran servi :

- `poser_fond` : `IDesktopWallpaper::SetWallpaper` PUIS `GetWallpaper` de verification, avec
  recreation de l'instance COM et re-pose si la verification echoue ;
- `shellops::media_duration_secs` : un appel COM au Shell par video lancee ;
- `workerw::create_host` : creation de la fenetre hote ;
- `video::VideoSession::spawn` : lancement du processus mpv ;
- `wallpaper::restore_wallpaper` en fin de lot ;
- un `raise()` par session video.

Le premier lancement ajoute un `refresh()` complet si la playlist est vide (scan des 78
dossiers configures).

## Phase 1 obligatoire : attribuer le cout

Ne rien deplacer avant de savoir ce qui coute. Instrumenter `apply_batch_on` avec un
horodatage a la milliseconde autour de CHACUNE des etapes ci-dessus, faire une dizaine de
demarrages reels, et etablir la repartition. Il est tres possible qu'un seul appel domine
(la verification `GetWallpaper`, ou l'appel Shell de duree) et qu'un correctif cible suffise,
sans toucher a l'architecture des threads.

C'est la seule phase engagee a ce stade. Les suivantes dependent de son resultat.

## Resultat de la phase 1 (mesure du 2026-08-15)

Instrumentation commitee en 16ecad5, campagne de 7 demarrages a froid, journal
`target/release/diagnostic.log`.

| Poste | Mesure |
| --- | --- |
| `refresh()` (scan de la bibliotheque) | 1866 a 1981 ms, soit 96 pour cent du total |
| `apply_batch_on` en entier | 77 a 124 ms |
| `duree_shell` (`media_duration_secs`) | 8 a 34 ms, un pic isole a 87 ms |
| `set_wallpaper` | 1 a 3 ms |
| `get_wallpaper` (verification) | 0 ms |
| `create_host` / `spawn_mpv` | 1 a 2 ms / 4 a 7 ms |

Les deux hypotheses formulees ci-dessus sont FAUSSES : ni la verification
`GetWallpaper` (0 ms) ni l'appel Shell de duree (quelques dizaines de ms) ne
comptent. La pose des fonds et le lancement de mpv sont hors de cause.

Preuve croisee : le seul demarrage effectue avec une playlist deja chargee
donne `profil bascule total=124ms | refresh=0ms`. Le gel n'existe qu'au PREMIER
demarrage, et il est entierement imputable au scan.

Consequence sur la lecture du chantier : le probleme n'est pas "le travail de
mise en route est trop lourd pour une frame", mais "la bibliotheque est scannee
en entier, synchroniquement, au premier clic". Les pistes 1 et 3 ci-dessous
visaient les mauvaises cibles. La piste 2 (etaler le lot) ne changerait rien :
le lot ne coute que 80 ms.

Point secondaire releve au passage : dans `apply_batch_on`, environ 75 ms sur
les 79 ms d'un tick avec media pose ne sont attribues a aucune etape mesuree
(la somme des postes fait environ 4 ms). Constant, et nul quand le lot est vide.
Suspect principal : `persist_state()`. Sans consequence sur l'adoption, mais a
garder en tete si un jour la rotation elle-meme parait lourde.

## Phase 1b : departager les deux travaux de refresh()

`refresh()` (`src/main.rs`) fait deux choses lourdes de natures opposees :

- `scan_folders` sur chaque dossier configure : parcours du disque ;
- `chemins_a_purger` sur `banned`, `seen` et `unreadable` : un `exists()` par
  chemin persiste, ce qui peut faire des dizaines de milliers d'appels disque
  independamment du nombre de dossiers.

Les correctifs sont opposes (paralleliser/differer un parcours de dossiers n'a
rien a voir avec supprimer une purge exhaustive au demarrage), donc on mesure
avant de choisir. Postes instrumentes : `scan_dossiers`, `purge_banned`,
`purge_seen`, `purge_unreadable`, `persist`, `playlist`, sous la portee
`profil refresh`.

## Resultat de la phase 1b (mesure du 2026-08-16)

| Poste | Cout | Volume |
| --- | --- | --- |
| `purge_seen` | 1609 ms | 36 191 entrees vues |
| `scan_dossiers` | 297 ms | 78 dossiers |
| `purge_banned` | 3 ms | 99 entrees |
| `purge_unreadable` | 0 ms | 18 entrees |
| `playlist` / `persist` | 8 ms / 0 ms | |

C'est la purge qui pese, pas le parcours de dossiers : le cout est lineaire en
nombre d'entrees persistees, pas en nombre de dossiers configures (99 entrees
bannies coutent 3 ms, 36 191 entrees vues en coutent 1609). `scan_folders` est
hors de cause.

Decoupage du cout de la purge, mesure hors application sur les memes donnees :

| Appel | Volume | Cout |
| --- | --- | --- |
| `is_dir()` sur les racines | 78 | 1,5 ms |
| `exists()` sur les entrees vues | 36 263 | 1000 ms (identique cache chaud) |

Deux couts distincts, donc. `chemins_a_purger` evaluait `racine_existe` a
l'INTERIEUR de la boucle des entrees : 36 191 x 78 appels la ou 78 suffisent.
Corrige (filtrage des racines vivantes hors boucle, garde-fou disque debranche
preserve, test `racine_existe_evaluee_une_fois_par_racine`). Gain mesure sur
demarrage a froid comparable (`scan_dossiers` = 297 ms dans les deux cas) :

| | Avant | Apres |
| --- | --- | --- |
| `purge_seen` | 1609 ms | 1258 ms |
| `refresh` total | 1920 ms | 1571 ms |
| `bascule` total | 1999 ms | 1658 ms |

Il reste un plancher irreductible de ~1000 ms de `exists()` (un acces disque par
entree vue, insensible au cache) plus ~260 ms de comparaisons de prefixes, et
297 ms de scan. Aucun reglage local ne descend cela sous 200 ms : le travail
doit sortir du thread UI.

## Phase 2 : sortir refresh() du thread UI

Retenu le 2026-08-16 contre deux alternatives moins chores (purge en tache de
fond seulement, ou purge deduite du scan sans `exists()`), qui plafonnent toutes
deux vers 310 ms et ratent donc le critere.

A noter : la piste 3 ci-dessous visait `apply_batch_on` et enumerait des
contraintes COM et d'affinite de fenetre. Elles ne s'appliquent PAS ici.
`refresh()` ne fait ni COM, ni fenetre, ni mpv : c'est du parcours disque et du
calcul sur des chemins. Le risque est celui de la coherence de l'etat pendant
l'attente, pas celui du modele de threads Windows.

Decoupage retenu :

- Lot 1 : extraire le calcul pur de `refresh()` (entrees clonees -> resultat), le
  laisser appele synchroniquement. Comportement inchange, calcul testable.
- Lot 2 : plomberie asynchrone (thread de travail, reception dans `update`,
  `executer_bascule` qui rend la main immediatement, etat "scan en cours" visible,
  et les autres appelants de `refresh` : bouton Rafraichir, ajout et retrait de
  dossier).

### Resultat mesure sur binaire release (2026-08-16)

Un demarrage a froid apres le lot 2, journal `target/release/diagnostic.log` :

```
profil bascule total=4ms (scan de fond arme)
profil refresh total=2302ms | purge_seen=1853ms | scan_dossiers=428ms | playlist=9ms
refresh asynchrone: attente=2318ms
```

Le critere des 200 ms est tenu : 4 ms de residu sur le thread UI, contre 1658 ms
avant le lot 2. Ce residu est essentiellement le clone de `seen` fait par
`refresh()` avant de partir en tache de fond.

Les 2318 ms d'attente ne sont pas comparables terme a terme aux 1658 ms mesures
avant : `scan_dossiers` vaut 428 ms sur ce run contre 297 ms sur les runs de
reference, la machine etait plus chargee (voir le piege de protocole plus haut).
Sans importance ici : le chiffre vise par le critere est le residu UI.

### Reste ouvert : le fond n'apparait toujours qu'apres le scan

Confirme a l'usage : le clic repond immediatement mais le premier fond
n'apparait qu'au bout de ~2,3 s, parce que le scan ne demarre qu'au clic. Le gel
a disparu, l'attente non. Piste : pre-chauffer le scan au lancement de
l'application (armer `refresh()` des la construction de `App`), pour que le
resultat soit deja la, ou presque, quand l'utilisateur clique.

## Pistes, par cout croissant

1. **Cibler le coupable identifie en phase 1.** Exemple : rendre la verification
   `GetWallpaper` paresseuse (une fois toutes les N poses au lieu de chaque pose), ou mettre
   en cache les durees Shell par chemin. Faible risque, gain potentiellement suffisant.
2. **Etaler le lot.** Servir un ecran par frame au lieu du lot entier dans une frame, avec un
   repaint entre chaque. Le total ne baisse pas mais le gel se fragmente en tranches courtes,
   et l'interface repond entre deux. Risque faible, effet visible immediat.
3. **Sortir le travail du thread UI.** Le plus efficace et le plus risque. Contraintes fortes
   sous Windows a verifier avant de s'engager :
   - `IDesktopWallpaper` est une instance COM creee sur le thread principal ; un thread de
     travail doit faire son propre `CoInitializeEx` et sa propre instance, et le modele
     d'appartement (STA/MTA) doit etre tranche.
   - Les fenetres hotes WorkerW ont une affinite de thread : les messages d'une fenetre sont
     delivres au thread qui l'a creee. Deplacer `create_host` impose une pompe de messages sur
     ce thread, et le hook WinEvent de `VideoSession` doit suivre.
   - L'ordre actuel est significatif et documente dans le code (noircir avant de tuer les
     videos, re-affirmer le z-order apres chaque pose) : l'asynchronisme ne doit pas le
     casser, sous peine de revoir apparaitre les flashs d'ancienne image que ces sequences
     evitent.

## Critere de succes

Le premier effet visible d'un clic sur "Demarrer" survient en moins de 200 ms, et l'interface
reste repondante (survol, deplacement de la fenetre) pendant toute la mise en route.

## Non-objectifs

- Reduire le temps total de lancement de mpv : c'est le processus externe qui le fixe.
- Toucher au comportement du menu tray, qui ne souffre pas du probleme.
