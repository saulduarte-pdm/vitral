# Chantier: supprimer le gel de l'interface au demarrage de la rotation

## Pourquoi

Enjeu d'ADOPTION, pas de confort. Un utilisateur qui decouvre l'application clique sur
"Demarrer" et n'obtient rien pendant deux secondes. Le reflexe est de recliquer, pas
d'attendre : l'outil parait casse au premier contact, avant meme d'avoir montre ce qu'il sait
faire.

Le correctif du 2026-08-15 (voir docs/specs/2026-07-27-bug-play-plusieurs-clics.md) a rendu le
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
