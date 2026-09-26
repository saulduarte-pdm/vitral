# Backlog — Suivant par écran (ne pas avancer les deux d'un coup)

**Statut :** **futur**. Axe de réflexion, gros chantier probable. Pas de code, pas de spec.  
**Date d'observation :** 2026-09-24.  
**Périmètre :** transport manuel. Le tick automatique n'est pas le sujet.

## Observation utilisateur

Le **suivant global** avance **tous** les écrans. Gênant dès qu'un écran porte une **vidéo** qu'on veut garder et qu'on veut seulement changer l'image de l'autre : il faut **virer les deux**.

Attendu ressenti : pouvoir **bouger un écran** et laisser l'autre en place.

Le geste global peut rester (il est cohérent). Ce qui manque, c'est un suivant **ciblé**.

## Classement

- Priorité : **basse** / idée future. Effort estimé **large** (playlist, pose, historique, tray, raccourcis, peut-être ACP).
- **Cousin** du P4 gelé le 2026-07-02 ([`specs/2026-07-02-backlog.md`](specs/2026-07-02-backlog.md)) : assigner des dossiers à un écran, ou figer un écran pendant que les autres tournent. Ici le besoin est plus étroit : **un suivant manuel sur un seul écran**, sans modèle de dossiers par écran.
- **Hors** précédent / suivant d'historique global ([`BACKLOG-ROTATION-PRECEDENT-SUIVANT.md`](BACKLOG-ROTATION-PRECEDENT-SUIVANT.md), livré) : cette fiche ne remet pas en cause le recul de pile.
- Ne pas fusionner avec la fin de vidéo, qui remplace déjà **un** écran (`apply_batch_on(Some(&liberes))`).

## Contexte code (lecture seule, 2026-09-24)

- Clic ▶▶, tray, raccourci : `action_next` (`src/app_media/actions.rs`) appelle `kill_all_videos()` **puis** `apply_next()`. La vidéo de l'autre écran est donc arrêtée avant le tirage.
- Le **tick** passe par `apply_next` / `apply_batch_on` **sans** ce kill. `apply_batch_on` (`src/app_media/lot.rs`) exclut déjà les écrans qui portent une vidéo encore active (commentaire « P4 partiel »). Ce n'est pas un suivant manuel par écran : c'est « ne pas couper une vidéo au tick ».
- `plan_batch` (`src/rotation.rs`) tire **un média par écran du sous-ensemble** qu'on lui donne. Le moteur sait restreindre le lot ; le geste utilisateur, lui, est global.
