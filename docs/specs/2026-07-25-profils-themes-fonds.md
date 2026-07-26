
# Gestion de Profils/Thèmes de fonds d'écran

**Date:** 2026-07-25

## Problème

L'utilisateur peut souhaiter afficher différents types de fonds d'écran en fonction du contexte (par exemple, des images professionnelles pour le travail, des vidéos de paysages pour la détente). Actuellement, pour changer d'ambiance, l'utilisateur doit manuellement modifier la liste des dossiers sources dans les paramètres, ce qui est fastidieux.

## Solution proposée

Introduire un système de "Profils". Un profil est un ensemble nommé de dossiers sources. L'application permet de créer, gérer et basculer entre ces profils.

1.  **Gestion des profils :** Dans la page des paramètres, une nouvelle section permettra de :
    *   Créer un nouveau profil en lui donnant un nom.
    *   Associer une liste de dossiers à chaque profil.
    *   Supprimer des profils.

2.  **Changement de profil :** Le menu de l'icône de la barre des tâches (tray) inclura un nouveau sous-menu "Profils". Ce sous-menu listera tous les profils créés et indiquera le profil actif. Cliquer sur un autre profil le rendra actif.

## Critères d'acceptation

- [ ] La page des paramètres contient une interface pour créer un profil avec un nom et une liste de dossiers.
- [ ] La page des paramètres permet de modifier et supprimer les profils existants.
- [ ] Le menu tray affiche un sous-menu "Profils" avec la liste des profils disponibles.
- [ ] Le profil actif est clairement identifié dans le menu.
- [ ] En changeant de profil, la rotation des fonds d'écran commence immédiatement à utiliser les dossiers du nouveau profil.
- [ ] Le profil actif est sauvegardé et rechargé au démarrage de l'application.
