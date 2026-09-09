# Backlog — Entrées Vitral dupliquées dans Windows

**Statut :** **clos** (pas de patch tray). Recette 2026-09-09 : **une seule** Vitral dans la zone de notification.  
**Date d’observation :** 2026-09-03. **Clôture :** 2026-09-09.  
**Spec :** [`specs/2026-09-07-tray-entrees-windows.md`](specs/2026-09-07-tray-entrees-windows.md) (tableau Constat).  
**Périmètre :** constat + nettoyage machine. Aucun GUID, aucun changement `src/tray`.

## Décision (2026-09-09)

Lot 1 (cartographie) **fait** le 2026-09-07. Les 4 chemins/clés backlog (debug, deux snapshots `<copie-locale>`, sandbox) avaient déjà été retirés le 2026-09-09. Recette utilisateur le soir : plus qu’**une** version de Vitral → **une** ligne dans Autres icônes. Choix produit : clôturer. Pas de GUID / AUMID.

Si une nouvelle ligne réapparaît, c’est qu’un **autre chemin d’exe** a été lancé (debug, worktree, snapshot). Relire le registre ce jour-là ; ne pas réouvrir un patch tray.

## Observation d’origine (2026-09-03)

Dans Windows 11 :

**Paramètres → Personnalisation → Barre des tâches → Autres icônes de barre d'état système**

cinq lignes portent le nom **Vitral**. Identifiées le 2026-09-07 : une **active** (`target\release`), plus debug, deux snapshots `<copie-locale>`, un cache sandbox Cursor.

Ce n’était **pas** un bug Vitral : Windows une identité par **chemin d’exe**.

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

Les 5 lignes = 5 chemins encore sur disque (release, debug, deux `Apps\<copie-locale>`, sandbox Cursor). Aucun worktree `vitral-ui-*` à cette date. Stratégie : pas de code ; retirer les identités des exe morts.

Clés backlog (2026-09-07), pour archive :

| Chemin | Clé NotifyIconSettings |
|--------|------------------------|
| `target\release\vitral.exe` (à garder tant que c’est l’install) | `<id>` |
| `target\debug\vitral.exe` | `<id>` |
| `Apps\<copie-locale>\2930a92\release\vitral.exe` | `<id>` |
| `Apps\<copie-locale>\2930a92-dossiers\release\vitral.exe` | `<id>` |
| `<cache-local>\…\cargo-target\release\vitral.exe` | `<id>` |

## Relance

Seulement si plusieurs lignes **Vitral** reviennent. Relire le registre, identifier le chemin extra, quitter Vitral, une clé à la fois (`reg export` avant). Ne pas boucler sur toutes les clés « Vitral ». Ne pas poser de GUID « pour voir ».
