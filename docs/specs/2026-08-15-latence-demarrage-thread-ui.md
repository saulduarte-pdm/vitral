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
