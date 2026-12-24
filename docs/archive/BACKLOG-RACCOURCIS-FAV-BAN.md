# Backlog — Raccourcis globaux Favori et Bannir

**Statut :** **livré**, recette OK 2026-09-08 (Win+Maj+G favori, Win+Maj+X bannir).  
**Date :** 2026-09-07.  
**Spec :** [`specs/2026-09-07-raccourcis-fav-ban.md`](../specs/2026-09-07-raccourcis-fav-ban.md) (curseur, Win+Maj+G / X, fil fin).

## Observation utilisateur

Pouvoir **mettre en favori** et **bannir** le fond courant **au clavier**, comme les autres actions globales (fond suivant, pause, revue), sans ouvrir la fenêtre ni le tray.

Aujourd’hui : étoile et ban existent dans les **puits**, le **tray** (par écran) et la **table session**. Aucun `HotkeyAction` pour ces deux gestes.

## Classement

- Priorité : **moyenne** / ergonomie Daily.
- **Hors périmètre** du flash ~1 s après ban/fav ([`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md)) : ne pas « corriger » le timer dans ce chantier.
- Ne pas réutiliser Win+Maj+B (déjà **Revoir précédentes**).

## Contexte code (lecture seule)

- Six actions globales : `Hotkeys` / `HotkeyAction` (`src/config.rs`, `src/hotkeys.rs`). Enregistrement dans `hotkeys::apply`. Dispatch : `dispatcher_raccourcis` → `handle_hotkey`.
- Paramètres → Raccourcis : table de **6** lignes (`src/ui_parametres/raccourcis.rs`). Capture identique à prévoir pour les deux nouvelles.
- Ban / favori live : `basculer_ban_ecran` / `basculer_favori_ecran` (`src/app_media/actions.rs`) — **un écran**. Tray : `src/app_update/tray.rs`. Puits : `src/ui_bas/puits.rs`.
- Défauts actuels (`docs/UI.md`) : Win+Maj+V / B / N / P / Espace / W. Migration configs anciennes : tests dans `src/config.rs` (`hotkeys_anciens_sans_previous_ni_window_migrent_vers_defaut`).

## Tranché (2026-09-07)

1. **Cible :** écran sous le curseur (index `IDesktopWallpaper`). Tray = écran nommé.
2. **Défauts :** Win+Maj+G (Favori), Win+Maj+X (Bannir). Win+Maj+F = recherche visuelle Bing ; Win+Maj+A = astuce Windows.
3. **Toggle :** identique au glyphe / tray.

## Critère d'acceptation

- Deux raccourcis globaux, y compris fenêtre masquée : l’écran sous le curseur.
- Combos éditables ; conflit signalé comme aujourd’hui.
- Pause, suivant/précédent, revue, tray par écran : sans régression.

## Relance

Chantier clos (branche mergée dans `main`). Ne pas ré-ouvrir cible / combos. Flash après ban qui remplace : livré PR #9. Favori : fiche [`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md).
