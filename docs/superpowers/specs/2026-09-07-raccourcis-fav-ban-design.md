# Design : Raccourcis globaux Favori et Bannir

Date : 2026-09-07. Décisions validées en session (cible **curseur**, combos **G / X**, approche **A**). Livré 2026-09-08.

Spec opérationnelle : [`docs/specs/2026-09-07-raccourcis-fav-ban.md`](../../specs/2026-09-07-raccourcis-fav-ban.md).
Fiche : [`docs/archive/BACKLOG-RACCOURCIS-FAV-BAN.md`](../../archive/BACKLOG-RACCOURCIS-FAV-BAN.md).

## Objectif

Mettre en favori et bannir le fond de **l’écran sous le curseur**, au clavier, fenêtre masquée comprise. Même sémantique toggle que le glyphe / le tray.

## Décisions validées

| Question | Décision |
|---|---|
| Cible | **Écran sous le curseur.** Le tray reste le chemin « un écran nommé ». |
| Combos défaut | **Win+Maj+G** (Favori), **Win+Maj+X** (Bannir). Personnalisables. Pas Win+Maj+S (capture). Pas Win+Maj+F (Bing). Pas Win+Maj+A (astuce Windows). B déjà pris par Revoir précédentes. |
| Approche | **A** — fil fin : deux `HotkeyAction` + hit-test → `basculer_favori_ecran` / `basculer_ban_ecran`. |
| Miss | Curseur hors écran Vitral utilisable, `GetCursorPos` en échec, écran exclu / éteint : **no-op** + log diag. Pas de focus fenêtre (contrairement à la revue). |
| Toggle | Inchangé : déjà favori → retirer ; déjà banni → débannir. |
| Timer / flash | Hors chantier raccourcis. Le ban qui remplace réarme (`ecc13b6`, PR #9). Favori : pas de réarmement. |

## Ciblage

Ne **pas** utiliser `MonitorFromPoint` (ordre GDI ≠ index `IDesktopWallpaper` / puits M1…).

1. `GetCursorPos` → `(x, y)` pixels virtuels.
2. Pour `i` in `0..monitor_count` : `wallpaper::monitor_rect(dw, i)`.
3. Premier rectangle qui contient le point : si `ecran_utilisable(i)` → `Some(i)`, sinon `None`.
4. Aucun rectangle → `None`.

Helper pur testable : `index_ecran_contenant(rects, x, y) -> Option<usize>` (convention Win32 : `left <= x < right`, `top <= y < bottom`).

## Fil

- `Hotkeys` : champs `favorite` / `ban` (`#[serde(default)]` : config ancienne → G / X).
- `HotkeyAction::{Favorite, Ban}`.
- `hotkeys::apply` : deux paires de plus.
- `handle_hotkey` : résoudre l’écran, puis les `basculer_*` existants. **Pas** de `ViewportCommand::Focus`.
- Capture Paramètres : `fenetre.rs` + table `raccourcis.rs` (6 → 8). Libellés : nouvelle clé `ActionFavori` ; réutiliser `BtnBannir`.
- Un seul littéral `Hotkeys { … }` hors `Default` : fixture `src/config.rs` ~L428.

## Hors périmètre

- Tous les écrans, M1 forcé, écran de la fenêtre.
- Fallbacks (voisin le plus proche, toast).
- Changer `basculer_*_ecran`, le timer, le flash ~1 s favori.
- Win+Maj+B (Revoir précédentes).
