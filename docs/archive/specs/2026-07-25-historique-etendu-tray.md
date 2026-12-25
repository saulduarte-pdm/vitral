
# Historique Étendu dans le Menu Tray

**Date:** 2026-07-25

## Problème

Actuellement, la fonction "Précédent" ne permet de revenir qu'au dernier média affiché. Si un utilisateur apprécie un fond d'écran apparu il y a plusieurs rotations, il n'a aucun moyen simple de le retrouver et de le réafficher.

## Solution proposée

Transformer le bouton "Précédent" du menu tray en un sous-menu dynamique listant les derniers fonds d'écran affichés.

1.  **Maintien de l'historique :** L'application conservera une liste des 5 (ou un nombre configurable) derniers médias uniques affichés.
2.  **Sous-menu "Précédent" :** Dans le menu tray, l'item "Précédent" affichera une flèche pour indiquer la présence d'un sous-menu.
3.  **Liste des médias :** Ce sous-menu listera les médias de l'historique par leur nom de fichier. Le plus récent sera en haut de la liste.
4.  **Sélection :** En cliquant sur un nom de fichier dans le sous-menu, ce média sera immédiatement affiché comme fond d'écran. La rotation normale sera temporairement suspendue pour permettre à l'utilisateur de profiter du média choisi.

## Critères d'acceptation

- [ ] L'item de menu "Précédent" est maintenant un sous-menu.
- [ ] Le sous-menu liste les 5 derniers noms de fichiers de fonds d'écran uniques.
- [ ] Cliquer sur un item du sous-menu change le fond d'écran pour ce média.
- [ ] L'historique est correctement mis à jour à chaque nouvelle rotation.
- [ ] La liste dans le sous-menu ne contient pas de doublons consécutifs.
