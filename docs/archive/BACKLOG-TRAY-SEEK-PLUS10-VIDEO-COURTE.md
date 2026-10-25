# Backlog — Tray : cacher +10 min si la vidéo est trop courte

**Statut :** **fait** (2026-09-17, recette OK : vidéo courte, plus de +10 min dans le tray).  
**Date d'observation :** 2026-09-11.  
**Périmètre :** menu de l’icône tray, sous-menu par écran, item **+10 min** uniquement pour l’instant. Compacte et étendu **ne changent pas**.

## Observation utilisateur

Quand le fond d’un écran est une **vidéo plus courte que 10 minutes**, le **+10** de la vue compacte et de la vue étendue est **grisé** : on ne peut pas le déclencher.

Le **menu tray** (icône zone de notification → écran N → +10 min) **affiche quand même** l’entrée. Un clic **ne no-op pas** : la vidéo **repart à zéro** (exemple : 7 min → on reprend 7 min). Ce n’est pas le comportement attendu.

## Décision produit (à appliquer plus tard)

- Le tray **n’a pas** d’équivalent visuel du bouton grisé Windows/muda.
- Préférence : **ne pas afficher** « +10 min » du tout quand le saut ne tient pas (même règle que `seek_possible` côté UI).
- Ne pas « empêcher le clic » après coup comme unique filet : l’entrée ne doit pas être proposée.

Même écart probable pour **+1 min** (et les reculs en début de fichier) : **hors de cette note** tant qu’on n’a pas le même constat utilisateur.

## Contexte code (ne pas patcher maintenant)

- UI : `etats_ligne_ecran` (`src/ui_bas/prolonger.rs`) → `video::seek_possible(..., 600, duree)` → boutons grisés (`plus10`).
- Tray : `specs_sous_menus_ecrans` (`src/tray/specs_ecrans.rs`) ajoute les quatre seeks dès que `EtatEcran.est_video`, **sans** durée ni position. `EtatEcran` n’embarque ni `pos` ni `duree`.
- Clic : `ActionEcran::Seek(600)` → `seek_video_on` → `VideoSession::seek`. Un saut au-delà de la fin devient un seek **absolu** près de la fin (`seek_target` + marge 10 s) ; le ressenti utilisateur ici est un **redémarrage à zéro**.

## Classement

- Priorité : **basse** / cohérence tray vs compacte-étendu.
- **Hors** campagne ACP (seek mpv déjà hors campagne).
- Ne pas fusionner avec d’autres backlogs tray (entrées Windows, etc.).

## Critère d’acceptation (quand on le fera)

- Vidéo **&lt; 10 min** (ou saut +10 qui ne tiendrait pas) : l’item **+10 min** est **absent** du sous-menu tray de cet écran.
- Vidéo assez longue, assez loin de la fin : l’item est présent et avance comme aujourd’hui.
- Compacte / étendu : inchangés (grisage existant).
- Recette : tray écran 1, vidéo courte, pas de +10 ; pas de replay depuis 0 via cette entrée.
