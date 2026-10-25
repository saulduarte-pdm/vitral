# Bug: la rotation est suspendue sur un ecran secondaire pendant une video longue

## Description du probleme

Lorsqu'une video longue est lue sur un ecran, le deuxieme ecran suspend sa rotation de contenu
et affiche un ecran noir. Meme apres la fin de la video, la rotation ne reprend pas
automatiquement : il faut forcer manuellement le changement ("Fond suivant").

## Diagnostic

Confirme par le journal de production (`diagnostic.old.log`), le jour meme du rapport :

```
24/07 19:52:26 | video lancee ecran 0: nataly-von-...mp4 duree=Some(3793)s
24/07 19:52:37 | lot vide: epuisee=false videos_actives=true
... 479 ticks identiques ...
24/07 23:29:26 | video terminee ecran 0
```

Pic mesure : **479 ticks vides consecutifs, 79,7 minutes**, se terminant exactement a la fin de
la video. Le motif compte 5716 occurrences sur l'archive et 5191 sur le journal courant.

Chaine causale :

1. Avec `config.multi_videos` a faux, des qu'une video tourne, `apply_batch_on` calcule
   `slots_video = 0`. Les autres ecrans ne peuvent donc plus recevoir que des IMAGES.
2. `plan_batch` refusait alors toute video tiree pour ces ecrans. La video refusee etait
   CONSOMMEE dans la playlist (curseur avance) puis reinseree en fin de liste via
   `Playlist::push_back`, qui ajoutait une COPIE : `order` grossissait a chaque tick.
3. Quand la queue non-vue ne contenait plus d'image -- cas courant sur une bibliotheque a
   forte dominante video -- aucun media n'etait trouve pour l'ecran libre, et
   `blacken_screens` le passait au noir. La fonction etant idempotente, l'ecran y restait.
4. `is_exhausted()` ne pouvait plus jamais devenir vrai puisque des elements etaient ajoutes
   apres le curseur a chaque tick : d'ou le `epuisee=false` du journal. L'etat "stock epuise",
   qui aurait reinitialise le cycle, etait devenu inatteignable.
5. A la fin de la video, `apply_batch_on(Some([ecran_libere]))` ne sert QUE l'ecran libere,
   qui repart aussitot sur une video ; l'autre ecran restait noir indefiniment.

## Comportement attendu

La rotation de contenu sur le second ecran se poursuit sans interruption, meme si une video
longue est en cours sur un autre ecran. Les deux ecrans sont independants.

## Correctif

Lot 1 -- fin du report destructif :
- `Playlist::next_matching(accepte)` remplace le couple `next_batch` / `push_back`. Elle
  cherche a partir du curseur le premier element accepte par un predicat, l'echange en
  position du curseur et avance d'un cran. Un element refuse n'est ni consomme ni duplique :
  il reste tirable. Sans element acceptable, la playlist est laissee STRICTEMENT intacte.
- `plan_batch` perd son parametre `defer` : son `draw` recoit desormais un booleen indiquant
  si une video est acceptable pour cet ecran. Plus aucun element n'est consomme par erreur.
- `Playlist::push_back` est supprimee, `order` ne grossit plus, `is_exhausted()` redevient
  fiable.

Lot 2 -- recyclage plutot que noir :
- `rotation::image_recyclable` (fonction pure) choisit une image DEJA VUE de la bibliotheque,
  hors videos, hors bannies, hors illisibles, et hors chemins deja affiches.
- `App::servir_ecrans_affames` remplace les deux appels a `blacken_screens` de
  `apply_batch_on` : un ecran qui ne peut pas etre servi par la playlist rejoue une image deja
  vue. Le noir n'est plus que le dernier recours, quand meme le recyclage ne trouve rien.
- Le recyclage ne touche ni au tirage ni au curseur : le cycle normal n'est pas perturbe.
- Nouveau statut `StatutImagesRecyclees` et trace `recyclage: N ecran(s) servis, M au noir`
  dans le journal, qui permettra de verifier le correctif en production.

La branche "playlist epuisee ET aucune video active" est inchangee : elle continue de noircir
tous les ecrans et d'arreter la rotation.
