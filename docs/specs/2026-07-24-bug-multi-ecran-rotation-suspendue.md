# Bug: La rotation est suspendue sur un écran secondaire pendant la lecture d'une vidéo longue

## Description du problème

Lorsqu'une vidéo longue est lue sur un écran, le deuxième écran suspend sa rotation de contenu et affiche un écran noir.

**Mise à jour critique :** Même après la fin de la vidéo, la rotation ne reprend pas automatiquement. L'écran reste bloqué et il est nécessaire de forcer manuellement le changement (par exemple, via "Next Wallpaper") pour relancer la rotation.

## Comportement attendu

La rotation de contenu sur le deuxième écran doit se poursuivre sans interruption, même si une vidéo (longue ou courte) est en cours de lecture sur un autre écran. Les deux processus doivent être indépendants.
