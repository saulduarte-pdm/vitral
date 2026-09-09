# Backlog — Extraire les méthodes d’`App` par domaine

**Statut :** **pas fait** (sauf domaine tray déjà extrait). Priorité moyenne, hors sprint.  
**Date :** 2026-09-07.  
**Amont :** P2.4 audit — `887650f` (`refactor: scinder InterfaceState en sous-états`).  
**Périmètre :** *ne pas coder tant que le chantier n’est pas ouvert.* Suite du motif tray, un domaine par commit.

## Observation

P2.4 a éclaté `InterfaceState` en `TrayState` / `HotkeyState` / `FenetreState` et sorti `hide_to_tray` / `show_from_tray` de `impl App` vers des fonctions libres (`app_update::fenetre`) qui mutent le sous-état concerné.

Le hub `App` porte encore le reste des méthodes (audit : ~66). Les sous-états **revue**, **profils**, **hotkeys**, **fenêtre** existent déjà ; les méthodes vivent toujours sur `impl App`.

## Motif à répéter (déjà prouvé)

1. Le sous-état porte les mutations qui ne concernent que lui (`TrayState::fermer_flyout`, `FenetreState::marquer_masquee`).
2. L’orchestration qui touche plusieurs blocs devient une **fonction libre** `fn foo(app: &mut App, …)` dans le module du domaine — plus une méthode d’`App`.
3. Un domaine par commit. Filet : `cargo test --locked` + clippy `-D warnings` + plafond 800.
4. Pas de changement de comportement.

## Déjà fait (ne pas refaire)

| Domaine | Sous-état | Fonctions libres |
|---|---|---|
| Tray / masquage fenêtre | `TrayState`, `FenetreState` | `hide_to_tray`, `show_from_tray` (`app_update/fenetre.rs`) ; flyout sur `TrayState` |

## À faire ultérieurement (ordre proposé)

Un lot = un domaine. S’arrêter si un lot force à toucher trois blocs à la fois : laisser la méthode sur `App`.

| # | Domaine | Sous-état déjà là | Méthodes encore sur `impl App` | Destination probable |
|---|---|---|---|---|
| 1 | Hotkeys | `HotkeyState` | `reapply_hotkeys`, `handle_hotkey` (`main.rs`) | Fonctions libres à côté de `dispatcher_raccourcis` (`app_update/tray.rs` ou `fenetre.rs`) |
| 2 | Revue | `ReviewState` | `compute_review_dims`, `review_duration` (`main.rs`) ; `fermer_revue` (`app_review.rs`) | `app_review.rs` — libres, prenant `ReviewState` (+ `media` seulement si le COM dims/durée l’exige) |
| 3 | Profils | `ProfilsState` | `basculer_profil`, `basculer_favoris`, `changer_source_historique` (`app_profils.rs`) | Libres dans `app_profils.rs` |
| 4 | Fenêtre restante | `FenetreState` | `action_basculer_vue`, `action_fermer_parametres` (`main.rs`) | `app_update/fenetre.rs` (même fichier que hide/show) |

## Hors périmètre de cette fiche

- **Media** (`action_next`, `ban`, `kill_all_videos`, `apply_batch_on`, …) : déjà regroupé sous `app_media/*` + `MediaState`. Extraire vers des libres est un chantier **L** à part (beaucoup d’orchestration config/state/rotation).
- **Peinture UI** (`ui_panneau_bas`, `ui_page_parametres`, `ui_gestion_dossiers`, …) : besoin de tout `App`. Laisser en `impl App`.
- **`App::new` / `persist`** : constructeur et I/O, restent sur `App`.
- **`action_quitter` / `action_blackout`** : coupent rotation + médias + fenêtre d’un coup. Wrappers minces acceptables ; ne pas forcer un sous-état unique.
- Chantier cinq-entrées (P1–P4 **clos** / livrés ; P5 nettoyage publication), P3 audit (ports OS, Dependabot, installeur).

## Critère d’acceptation (futur, par lot)

- Zéro régression : `cargo test --locked` vert, même nombre d’échecs qu’avant le lot (0).
- Le domaine extrait n’ajoute plus de méthode sur `impl App`.
- Clippy `-D warnings` et plafond 800 inchangés.
- Recette manuelle du domaine touché seulement (hotkey Afficher/masquer ; ouvrir/fermer revue ; changer de profil ; bascule compact/étendu).

## Relance

Quand ce backlog passe en chantier : partir de `887650f` / `docs/superpowers/plans/2026-09-07-audit-corrections.md` Task 8. Premier lot = **hotkeys** (`reapply_hotkeys`, `handle_hotkey`). Spec audit : `docs/specs/2026-09-07-audit-qualite.md` problème 2.
