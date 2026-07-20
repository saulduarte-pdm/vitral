# P1-3 — Ancrage tray et clamp multi-ecran

Date : 2026-07-20. Chantier issu du backlog d'audit (`vitral_audit_synthesis.md`,
priorite P0/P1 numero 3 : « Corriger l'ancrage tray multi-ecran sur les
configurations avec barre des taches secondaire »).

## Constat verifie sur le code le 2026-07-20

`src/window.rs:143`, `work_area_rect()` appelle `SystemParametersInfoW(SPI_GETWORKAREA)`.
Cet appel renvoie TOUJOURS la zone de travail de l'ecran PRIMAIRE, exprimee en
pixels physiques du bureau virtuel. C'est l'unique source de rectangle de tout
le positionnement de la fenetre : `src/app_update.rs:350` l'appelle une fois par
frame et le rectangle alimente ensuite trois consommateurs.

| Consommateur | Emplacement | Effet du bug |
|---|---|---|
| `ui_panneau_central` (`list_max_h`) | `app_update.rs:356` | Hauteur max de liste calculee sur l'ecran primaire meme si la fenetre est ailleurs. |
| Ancrage tray | `app_update.rs:420` et `460` | Se cale sur le coin de l'ecran primaire. Correct tant que la zone de notification est sur le primaire, faux des qu'elle ne l'est pas. |
| Clamp apres auto-resize | `app_update.rs:428` et `482` | **Bug principal** : une fenetre posee par l'utilisateur sur un ecran secondaire est ramenee de force dans la zone de travail de l'ecran primaire des qu'un auto-resize se produit (depli/repli d'une section, ouverture ou fermeture de la revue, bascule compact/etendu). La fenetre saute d'ecran toute seule. |

Point important pour le cadrage : la logique PURE est deja correcte.
`clamp_pos_to_work_area` prend `work_left/top/right/bottom` et
`tray_anchor_pos_from_rect` prend `work_right/bottom` ; ces fonctions
fonctionnent deja avec un rectangle dont l'origine n'est pas (0,0), donc avec un
ecran secondaire. **Seule la SOURCE du rectangle est fausse.** Le chantier
consiste a fournir le bon rectangle, pas a refaire les calculs.

## Decision de comportement

Deux rectangles distincts, la ou il n'y en avait qu'un :

1. **Rectangle d'ancrage tray** = zone de travail de l'ecran qui porte la zone de
   notification, trouve via `FindWindowW("Shell_TrayWnd")` puis
   `MonitorFromWindow(MONITOR_DEFAULTTOPRIMARY)` puis `GetMonitorInfoW().rcWork`.
   Justification : la fenetre ouverte depuis le tray doit apparaitre au coin de
   l'ecran ou l'utilisateur vient de cliquer sur l'icone. Rechercher la fenetre
   du tray plutot que supposer « primaire » rend le code correct meme sur les
   topologies ou le shell place la zone de notification ailleurs.

2. **Rectangle courant de la fenetre** = zone de travail de l'ecran qui contient
   la fenetre, trouve via `MonitorFromPoint(MONITOR_DEFAULTTONEAREST)` sur le
   centre de la fenetre converti en pixels physiques. Sert au clamp et a
   `list_max_h`. Justification : une fenetre deplacee par l'utilisateur sur un
   ecran secondaire doit y RESTER quand elle se redimensionne. C'est le bug
   visible corrige par ce chantier.

Fallback dans les deux cas : si la recherche de moniteur echoue,
`SPI_GETWORKAREA` (comportement actuel). Aucune regression possible sur une
configuration mono-ecran, ou les deux chemins renvoient le meme rectangle.

## Hors perimetre (assume et documente)

Le DPI mixte (ecrans a facteurs d'echelle differents) n'est PAS traite. Le code
convertit physique vers logique avec le `ppp` unique du contexte egui ; sur deux
ecrans a 100% et 150%, la conversion reste approximative. Ce chantier fait
passer le comportement de « toujours faux hors ecran primaire » a « correct a
echelle homogene, approximatif a echelle mixte », ce qui est le gain recherche.
Le DPI par moniteur relevera d'un chantier separe s'il se manifeste a l'usage.

## Livrables

1. `src/window.rs` : deux fonctions Win32 de recherche de moniteur, plus un
   helper pur `rect_en_logique(rect, ppp) -> (i32, i32, i32, i32)` qui factorise
   les quatre divisions/arrondis repetes six fois dans `app_update.rs`.
2. `src/app_update.rs` : cablage des deux rectangles sur leurs consommateurs
   respectifs.
3. Tests unitaires purs sur `rect_en_logique`, plus des cas de `clamp` et
   d'ancrage sur un rectangle d'ecran secondaire (origine non nulle) qui
   documentent le comportement attendu.
4. Note dans `CHANGELOG.md`.

## Verification manuelle (non automatisable)

- Mono-ecran : aucun changement visible, la fenetre s'ancre toujours au coin
  bas-droit au-dessus du tray.
- Deux ecrans : deplacer la fenetre sur l'ecran secondaire, ouvrir puis fermer
  la revue. La fenetre doit rester sur l'ecran secondaire.
- Deux ecrans : masquer la fenetre puis la rouvrir depuis l'icone du tray. Elle
  doit revenir au coin de l'ecran qui porte le tray.
