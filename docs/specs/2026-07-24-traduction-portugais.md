# Ajout de la langue portugaise (Brésil)

## Contexte

L'application est actuellement disponible en une seule langue. Pour étendre son audience, il est proposé d'ajouter le support pour d'autres langues.

## Proposition

Intégrer le support complet pour la langue portugaise, en ciblant la variante du Brésil (pt-BR), dans toute l'interface de l'application.

## Changements attendus

1.  **Infrastructure de Traduction (i18n) :**
    *   Mettre en place un système permettant de gérer plusieurs langues.
    *   Extraire toutes les chaînes de caractères (textes des menus, boutons, messages, etc.) du code pour les placer dans des fichiers de ressources dédiés.

2.  **Fichiers de Langue :**
    *   Créer un fichier de traduction pour le portugais (pt-BR) contenant l'équivalent de toutes les chaînes de caractères de l'application.

3.  **Sélection de la Langue :**
    *   Ajouter une option dans la page des paramètres pour que l'utilisateur puisse choisir la langue de l'interface.
    *   Le choix de la langue doit être sauvegardé et persister après redémarrage.
    *   Idéalement, au premier lancement, l'application pourrait tenter de détecter la langue du système d'exploitation et s'y adapter automatiquement si le portugais est détecté.
