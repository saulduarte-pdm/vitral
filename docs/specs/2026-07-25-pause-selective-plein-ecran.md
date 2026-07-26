
# Pause Sélective par Écran (Mode Performance)

**Date:** 2026-07-25

## Problème

Lorsqu'une application est utilisée en plein écran (jeu, film, présentation), la rotation des fonds d'écran en arrière-plan peut consommer inutilement des ressources système (CPU/GPU) et potentiellement causer des distractions. Une pause globale n'est pas idéale pour les configurations multi-écrans, car elle pénalise les écrans non affectés.

## Solution proposée

Implémenter un mode "Performance" qui met en pause la rotation de manière sélective et automatique.

1.  **Détection par écran :** Le système doit détecter lorsqu'une fenêtre passe en mode plein écran sur un moniteur spécifique.
2.  **Pause ciblée :** Lorsque le plein écran est détecté sur un moniteur, la rotation du fond d'écran (image ou vidéo) est mise en pause **uniquement sur ce moniteur**.
3.  **Continuité sur les autres écrans :** Les autres moniteurs, non affectés par l'application en plein écran, continuent leur rotation normalement.
4.  **Reprise automatique :** Dès que l'application quitte le mode plein écran, la rotation sur le moniteur concerné reprend automatiquement.
5.  **Configuration :** Cette fonctionnalité sera une option activable/désactivable dans la page des paramètres.

## Critères d'acceptation

- [ ] Une option "Mettre en pause si une app est en plein écran" est disponible dans les paramètres et activée par défaut.
- [ ] Si une application passe en plein écran sur l'écran 1, le fond d'écran de l'écran 1 se fige.
- [ ] Pendant ce temps, les fonds d'écran des écrans 2 et 3 (s'ils existent) continuent leur rotation.
- [ ] Lorsque l'application sur l'écran 1 quitte le mode plein écran, la rotation du fond d'écran sur l'écran 1 reprend.
- [ ] Si la fonctionnalité est désactivée dans les paramètres, aucune pause n'a lieu.
