
# Gestion des Favoris et Profil "Favoris"

**Date:** 2026-07-25

## Problème

Un utilisateur peut voir passer un fond d'écran qu'il apprécie particulièrement et souhaiter le sauvegarder pour le revoir plus tard, sans avoir à le rechercher manuellement dans ses dossiers. Il n'existe pas de moyen simple de "mettre de côté" un média.

## Solution proposée

Intégrer un système de "Favoris" simple et rapide, couplé au système de profils.

1.  **Action "Ajouter aux favoris" :** Une nouvelle option "Ajouter aux favoris" (avec une icône ★) est ajoutée au menu principal de la barre des tâches.
2.  **Liste de Favoris :** Cliquer sur cette option ajoute le chemin du fichier média actuel à une liste de favoris persistante. Si le média est déjà en favori, l'option devient "Retirer des favoris".
3.  **Profil "Favoris" Automatique :** Un profil spécial, non modifiable et non supprimable, nommé "Favoris" est automatiquement créé et listé dans le menu des profils.
4.  **Rotation des Favoris :** Lorsque l'utilisateur active le profil "Favoris", la rotation ne se fera qu'à travers les médias de cette liste.

## Critères d'acceptation

- [ ] Une option "Ajouter aux favoris" est présente dans le menu tray.
- [ ] Cliquer sur cette option ajoute le média actuel à une liste interne de favoris.
- [ ] L'option se transforme en "Retirer des favoris" si le média actuel est déjà dans la liste.
- [ ] Un profil nommé "Favoris" est visible dans le sélecteur de profils.
- [ ] Activer le profil "Favoris" lance une rotation uniquement avec les médias de la liste de favoris.
- [ ] La liste des favoris est sauvegardée et chargée au redémarrage de l'application.
