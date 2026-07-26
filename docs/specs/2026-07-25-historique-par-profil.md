
# Historique de Lecture par Profil

**Date:** 2026-07-25

**Dépend de :** `2026-07-25-profils-themes-fonds.md`, `2026-07-25-historique-etendu-tray.md`

## Problème

Avec l'introduction des profils, l'historique de lecture global perd de sa pertinence. Si un utilisateur est dans son profil "Travail", il n'est pas intéressé par l'historique des fonds d'écran de son profil "Détente", et vice-versa. Le mélange des contextes rend la fonctionnalité moins utile.

## Solution proposée

Rendre l'historique de lecture spécifique à chaque profil.

1.  **Historique Scindé :** Chaque profil possédera sa propre liste d'historique (contenant les 5-10 derniers médias affichés dans ce profil).
2.  **Affichage Contextuel :** Le sous-menu "Précédent" dans la barre des tâches affichera l'historique correspondant au profil actuellement actif.
3.  **Persistance :** L'historique de chaque profil sera sauvegardé et rechargé au démarrage de l'application.

## Critères d'acceptation

- [ ] Quand le "Profil A" est actif, le menu de l'historique n'affiche que les derniers médias vus sous ce profil.
- [ ] Après avoir basculé sur le "Profil B", le menu de l'historique se met à jour et n'affiche que les médias vus sous le "Profil B".
- [ ] L'historique de chaque profil est indépendant et n'est pas affecté par la navigation dans les autres profils.
- [ ] Au redémarrage de l'application, les historiques de tous les profils sont correctement restaurés.
