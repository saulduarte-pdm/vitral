# Backlog — Entrées Vitral dupliquées dans Windows

**Statut :** **clos** (pas de patch tray). Recette 2026-09-09 : **une seule** Vitral dans la zone de notification.  
**Date d’observation :** 2026-09-03. **Clôture :** 2026-09-09.  
**Spec :** le fichier `docs/specs/2026-09-07-tray-entrees-windows.md` n'est plus dans le dépôt. Le constat et la décision sont dans cette fiche.  
**Périmètre :** constat + nettoyage machine. Aucun GUID, aucun changement `src/tray`.

## Décision (2026-09-09)

Lot 1 (cartographie) **fait** le 2026-09-07. Les copies locales en trop avaient déjà été retirées le 2026-09-09. Recette utilisateur le soir : plus qu’**une** version de Vitral → **une** ligne dans Autres icônes. Choix produit : clôturer. Pas de GUID / AUMID.

Si une nouvelle ligne réapparaît, c’est qu’un **autre chemin d’exe** a été lancé (debug, worktree, snapshot). Relire le registre ce jour-là ; ne pas réouvrir un patch tray.

## Observation d’origine (2026-09-03)

Dans Windows 11 :

**Paramètres → Personnalisation → Barre des tâches → Autres icônes de barre d'état système**

cinq lignes portaient le nom **Vitral** : l’exécutable en cours d’usage, plus d’anciennes copies. Ce n’était **pas** un bug Vitral : Windows crée une identité par chemin d’exécutable.

## Classement (archive)

- Diagnostic (origine des 5 lignes) : **fait**.
- Nettoyage des copies mortes : **fait** côté machine (2026-09-09). Recette « une seule ligne » : **OK** le soir.
- **Hors périmètre** du tray / flyout / rotation / GUID.

## Contexte code (lecture seule, inchangé)

- Identité affichée : constante `APP_NAME = "Vitral"` (`src/main.rs`).
- Construction de l’icône tray : `TrayIconBuilder::new()` sans identifiant Windows explicite. Tooltip `"Vitral - …"` (`src/tray/construction.rs`).
- Garde **mono-instance** : mutex `Local\Vitral_SingleInstance` — une instance vivante n’empêche pas Windows de retenir d’anciens chemins.

Windows : `HKCU\Control Panel\NotifyIconSettings`, une clé par chemin. Pas de GUID Shell dans Vitral.

## Diagnostic (fait 2026-09-07)

Cinq exécutables distincts étaient encore enregistrés par Windows. Aucun worktree `vitral-ui-*` à cette date. Stratégie : pas de code ; retirer les identités des exécutables qui ne servent plus. Les chemins et les clés du registre ne sont pas archivés dans ce dépôt.

## Relance

Seulement si plusieurs lignes **Vitral** reviennent. Relire le registre, identifier le chemin extra, quitter Vitral, une clé à la fois (`reg export` avant). Ne pas boucler sur toutes les clés « Vitral ». Ne pas poser de GUID « pour voir ».
