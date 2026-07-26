
# Pause réelle depuis le menu tray

**Date:** 2026-07-25

## Problème

Actuellement, le bouton "Pause/Reprendre" dans le menu de l'icône de la barre des tâches (tray) ne met pas réellement l'application en pause. Il arrête la rotation en cours, ce qui a le même effet que le bouton "Arrêter". Ce comportement est redondant et ne correspond pas à l'attente de l'utilisateur qui souhaite suspendre temporairement l'application.

## Solution proposée

Modifier le comportement du bouton "Pause/Reprendre" pour qu'il agisse comme une véritable pause :

1.  **Mise en Pause :**
    *   La vidéo (ou l'image) en cours de lecture est mise en pause à sa position actuelle.
    *   Le minuteur de rotation pour le prochain média est suspendu.
    *   L'étiquette du bouton dans le menu devient "Reprendre".

2.  **Reprise :**
    *   La lecture de la vidéo reprend là où elle s'était arrêtée.
    *   Le minuteur de rotation est réactivé.
    *   L'étiquette du bouton redevient "Pause".

## Critères d'acceptation

- [ ] En cliquant sur "Pause", la vidéo en cours de lecture se fige.
- [ ] En cliquant sur "Pause", le décompte avant le prochain fond d'écran est interrompu.
- [ ] Après avoir cliqué sur "Pause", le libellé du menu est "Reprendre".
- [ ] En cliquant sur "Reprendre", la lecture de la vidéo continue depuis son point d'arrêt.
- [ ] En cliquant sur "Reprendre", le décompte pour le prochain fond d'écran redémarre.
