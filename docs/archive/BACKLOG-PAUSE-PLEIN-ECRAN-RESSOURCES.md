# Backlog — Plein écran : geler chaque écran couvert, relancer à la réduction

**Statut :** **livré en recette** le 2026-09-24 sur `feat/pause-plein-ecran-tous-ecrans`. L’écran couvert se fige, sa vidéo aussi. L’autre continue.  
**Date d'observation :** 2026-09-24.  
**Périmètre :** chaque écran qui a une fenêtre ou un logiciel en plein écran (jeu, film, présentation, appli). But : ne plus dépenser CPU / GPU / décodage sur ces écrans-là.

## Décision

Dès qu’une fenêtre couvre la **zone de travail** d’un écran (plein écran, ou fenêtre maximisée : la barre des tâches peut rester visible), la rotation de **cet** écran s’arrête.

Ça vaut pour **tous** les écrans concernés en même temps. Deux jeux, ou un film et une appli, chacun sur son moniteur : les deux rotations se coupent. Un écran sans plein écran continue.

La rotation de l’écran **repart** dès que la fenêtre est **réduite** (elle ne couvre plus le moniteur) ou **rabaissée** (minimisée, ou plus au-dessus du fond).

Pas d’arrêt global de Vitral : seuls les écrans couverts sont gelés.

## Déjà en place

Spec d’origine [`specs/2026-07-25-pause-selective-plein-ecran.md`](specs/2026-07-25-pause-selective-plein-ecran.md). Option activée par défaut (`Config::pause_plein_ecran`).

Le gel porte maintenant **chaque** moniteur couvert :

- `ecrans_plein_ecran` est un `Vec<usize>` (`src/app_rotation.rs`).
- La sonde énumère les fenêtres visibles non minimisées et retient chaque moniteur dont la zone de travail est couverte (`src/sonde_plein_ecran.rs`, `plein_ecran::ecrans_couverts`).
- Ces écrans sortent du tick (`apply_batch_on`) et leur vidéo est mise en pause (`pause_video_sync`).
- Un écran absent de la liste continue. La liste se vide pour un écran dès que plus aucune fenêtre éligible ne le couvre (fenêtre réduite ou minimisée).
- Ignorés : bureau, barres des tâches, hôte vidéo Vitral, calque `Cua.AgentCursorOverlay`, `TextInputHost.exe`.

Recette du 2026-09-24 : pause vue sur l’écran 1, vidéos en pause, l’autre écran continue.
