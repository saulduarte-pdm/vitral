# Spécification : Gestion de l'extinction de Windows

- **Date** : 2026-07-26
- **Statut** : Proposition
- **Auteur** : Gemini (sur la base de la demande utilisateur)

---

## 1. Objectif

Permettre à l'application Vitral de se fermer de manière propre et automatique lorsque l'utilisateur lance la procédure d'arrêt, de redémarrage ou de fermeture de session de Windows. Cela évite à l'utilisateur de devoir fermer manuellement l'application et prévient les messages de Windows indiquant qu'une application empêche l'extinction.

## 2. Comportement Détaillé

### 2.1. Détection de l'extinction de Windows

Vitral doit écouter les messages système de Windows qui signalent une fin de session imminente (ex: `WM_QUERYENDSESSION`).

### 2.2. Comportement conditionnel

Un nouveau paramètre dans l'application contrôlera le comportement à adopter.

- **Si la fonctionnalité est activée (case cochée) :**
  - À la réception du signal d'extinction de Windows, Vitral doit immédiatement lancer sa routine de nettoyage.
  - La routine de nettoyage consiste à **restaurer les écrans à leur état d'origine** (retirer la vidéo ou l'image de fond d'écran et afficher un fond noir ou le fond d'écran par défaut de l'utilisateur).
  - Une fois le nettoyage terminé, Vitral s'arrête et informe Windows qu'il peut continuer le processus d'extinction. Aucune sauvegarde d'état (comme la position de lecture) n'est effectuée.

- **Si la fonctionnalité est désactivée (case non cochée) :**
  - Vitral ignore le signal d'extinction et reste actif.
  - Le comportement actuel est conservé : Windows affichera probablement un message demandant à l'utilisateur de forcer la fermeture de Vitral.

## 3. Modifications de l'Interface Utilisateur (UI)

Une nouvelle option doit être ajoutée dans la page des paramètres de Vitral.

- **Élément** : Une case à cocher (checkbox).
- **Emplacement** : À intégrer dans la section principale des paramètres de l'application.
- **Libellé proposé** : `Gérer automatiquement la fermeture de Vitral avec Windows`
- **Valeur par défaut** : La case doit être **cochée** (comportement activé) pour toute nouvelle installation afin d'offrir la meilleure expérience par défaut.

## 4. Périmètre et Exclusions

- **Dans le périmètre :**
  - Implémentation de la détection de fin de session pour **Windows uniquement**.
  - Ajout de la case à cocher dans les paramètres.
  - Exécution de la routine de nettoyage (remise au noir des écrans) avant la fermeture.

- **Hors du périmètre :**
  - Pas de sauvegarde de l'état de l'application (vidéo en cours, favoris, etc.).
  - Cette fonctionnalité ne s'applique **pas à macOS ou Linux**.
  - Le comportement lors d'un arrêt forcé du système (crash, coupure de courant) n'est pas géré.
