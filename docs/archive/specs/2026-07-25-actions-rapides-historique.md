
# Actions Rapides dans le Menu Historique

**Date:** 2026-07-25

**Dépend de :** `2026-07-25-historique-etendu-tray.md`

## Problème

Le menu de l'historique est actuellement passif : il ne permet que de ré-afficher un ancien média. Pour effectuer une autre action (bannir, mettre en favori), l'utilisateur doit attendre que le média réapparaisse ou le trouver manuellement sur son disque, ce qui est inefficace.

## Solution proposée

Enrichir le menu de l'historique pour le rendre interactif. Chaque média listé dans l'historique deviendra un sous-menu proposant plusieurs actions.

1.  **Sous-menu d'Actions :** En survolant un nom de fichier dans le menu "Précédent", un nouveau sous-menu apparaît.
2.  **Actions Disponibles :** Ce sous-menu contiendra des actions contextuelles :
    *   **Afficher :** Comportement actuel, affiche le média.
    *   **Ajouter aux favoris / Retirer des favoris :** Interagit avec le système de favoris.
    *   **Bannir :** Ajoute le fichier à la liste des médias bannis.
    *   **Ouvrir l'emplacement du fichier :** Lance l'explorateur de fichiers du système et sélectionne le fichier.

## Critères d'acceptation

- [ ] Survoler un item dans le menu de l'historique ouvre un sous-menu d'actions.
- [ ] L'action "Afficher" dans ce sous-menu fonctionne et affiche le média sélectionné.
- [ ] L'action "Bannir" retire le média de la rotation future et l'ajoute à la liste des bannis.
- [ ] L'action "Ajouter/Retirer des favoris" met à jour la liste des favoris.
- [ ] L'action "Ouvrir l'emplacement du fichier" ouvre une fenêtre de l'explorateur de fichiers au bon endroit.
