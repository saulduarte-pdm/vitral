# Backlog — Extraire les méthodes d’`App` par domaine

**Statut :** **fait** (clos 2026-09-10).  
**Date :** 2026-09-07 (ouverture) ; clôture 2026-09-10.  
**Amont :** P2.4 audit — `887650f` (`refactor: scinder InterfaceState en sous-états`).  
**Commits :** tray/fenêtre initiaux (Task 8 audit) ; `7d1d070` (hotkeys) ; `cfe62e9` (revue) ; `579b4f1` (fenêtre restante).

## Observation

P2.4 a éclaté `InterfaceState` en `TrayState` / `HotkeyState` / `FenetreState`. Les lots 1–4 ont regroupé les méthodes des domaines **hotkeys**, **revue**, **profils** et **fenêtre** dans leurs modules (`app_update/tray.rs`, `app_review.rs`, `app_profils.rs`, `app_update/fenetre.rs`), en `impl App` étendu. `hide_to_tray` / `show_from_tray` / `action_basculer_vue` restent dans `main.rs` (orchestration multi-bloc).

## Motif appliqué

1. Le sous-état porte les mutations qui ne concernent que lui (`TrayState::fermer_flyout`, `FenetreState::marquer_masquee`).
2. L’orchestration multi-bloc reste sur `main.rs` ou en fonctions libres du module (`dispatcher_tray`, `dispatcher_raccourcis`).
3. Un domaine par commit. Filet : `cargo test --locked` + clippy `-D warnings` + plafond 800.
4. Pas de changement de comportement.

## Livré (ne pas refaire)

| # | Domaine | Module | Méthodes |
|---|---|---|---|
| — | Tray / flyout | `app_update/tray.rs`, `TrayState` | `dispatcher_tray`, `reapply_hotkeys` ; flyout sur `TrayState` |
| — | Masquage fenêtre | `main.rs` | `hide_to_tray`, `show_from_tray` |
| 1 | Hotkeys | `app_update/tray.rs`, `main.rs` | `reapply_hotkeys` ; `handle_hotkey` |
| 2 | Revue | `app_review.rs` | `fermer_revue`, `compute_review_dims`, `review_duration` |
| 3 | Profils (structure) | `app_profils.rs` | `basculer_profil`, `basculer_favoris`, `changer_source_historique` — déjà dans ce module depuis la Phase 19 ; **pas** l’affichage « Favoris » en bande statut |
| 4 | Fenêtre restante | `app_update/fenetre.rs`, `main.rs` | `appliquer_mode_fenetre`, `action_ouvrir_parametres`, `action_fermer_parametres` ; `action_basculer_vue` |

## Ne pas confondre

L’affichage **« Favoris »** dans le slot Profil de la bande statut **compacte** quand « Jouer les favoris » est coché n’est **pas** le lot 3 ci-dessus : c’est un écart UI distinct, **déjà clos** (`d3129d2`, recette 2026-09-09) — voir [`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md). Le lot 3 de cette fiche ne concernait que le **rattachement code** des trois méthodes profils dans `app_profils.rs`, sans changement d’affichage.

## Hors périmètre de cette fiche

- **Media** (`action_next`, `ban`, `kill_all_videos`, `apply_batch_on`, …) : déjà regroupé sous `app_media/*` + `MediaState`. Extraire vers des libres est un chantier **L** à part (beaucoup d’orchestration config/state/rotation).
- **Peinture UI** (`ui_panneau_bas`, `ui_page_parametres`, `ui_gestion_dossiers`, …) : besoin de tout `App`. Laisser en `impl App`.
- **`App::new` / `persist`** : constructeur et I/O, restent sur `App`.
- **`action_quitter` / `action_blackout`** : coupent rotation + médias + fenêtre d’un coup. Wrappers minces acceptables ; ne pas forcer un sous-état unique.
- Chantier cinq-entrées (P1–P5 **clos** / livrés), P3 audit (ports OS, Dependabot, installeur).

## Critères d’acceptation — validés

- `cargo test --locked` vert après chaque lot (806 tests au dernier relevé).
- Méthodes regroupées par module de domaine ; `main.rs` allégé pour hotkeys et revue.
- Clippy `-D warnings` et plafond 800 inchangés.
- Recette manuelle par lot : hotkey Afficher/masquer ; ouvrir/fermer revue ; changer de profil ; bascule compact/étendu.
