# Backlog — Historique : trop de « vue » entre les « en cours »

**Statut :** **clos** (pas de code). Le ressenti 2 écrans est suffisamment corrigé par l’ordre « plus récent en haut » ; H1/H2 non tranchés, **pas de patch moteur**.  
**Date d'observation :** 2026-09-08. **Clôture :** 2026-09-09.  
**Vue :** table session **étendue**, filtre **TOUT** (pas Favoris / Bannis / Journal).

## Décision (2026-09-09)

Chantier ouvert, recette utilisateur : 2 écrans, le problème est **nettement moins prononcé** qu’au constat du 8. Choix produit : **A** — assez bon, on clôt.

Cause retenue pour le « en cours » en bas : surtout un **problème d’ordre**, déjà livré le 2026-09-09 ([`BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md`](BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md) — table TOUT : en-cours en tête, puis chrono). Pas de changement à `plan_batch`, `en_cours`, `pousser`, ni au timer.

H1 (vidéo longue / lots d’un écran) et H2 (trop de poses) restent des **mécanismes possibles** si le trop-plein de « vue » revient en recette images-seules ou vidéo. Pas de nouvelle fiche tant que ça ne gêne pas.

## Observation d’origine (2026-09-08)

2 écrans. En regardant l’historique **entre les lignes « en cours »** :

- Il y a **trop de lignes « vue »** (ex. **4** au lieu de **2**).
- Attendu : à chaque rotation « complète », **autant de nouvelles poses que d’écrans** (ici 2). Les deux fonds **actuellement affichés** restent **en tête** (ou groupés en haut). Entre deux paires « en cours », seulement la paire précédente en « vue ».
- Constat : un « en cours » en haut, **un autre « en cours » tout en bas**. Les « vue » s’accumulent **entre** les deux.

Soupçon utilisateur : soit le **tri / marquage** de la table, soit le moteur **prend plus d’images qu’il n’y a d’écrans** à chaque tick de rotation.

## Classement (archive)

- Priorité à l’ouverture : **moyenne** / lisibilité de la session + doute sur la taille des lots.
- **Hors périmètre** des raccourcis fav/ban, du flash ~1 s après ban/fav, du slot Profil Favoris compacte, des séparateurs / alignement bande statut, du précédent/suivant (`lot_avant_recul`), du timer.

## Deux hypothèses (non tranchées — archive)

### H1 — Affichage / tri

- Journal de session : `HistoriqueSession::pousser` insère en **tête** (`index 0` = plus récent), **sans dédup**. Chaque pose réussie = une ligne.
- « En cours » n’est **pas** « les N premières lignes ». C’est : cette ligne a le **même chemin** que `current_batch[écran]` (`ligne_table` dans `src/ui_bas/etendu.rs`).
- Conséquence plausible : une **vidéo longue** sur M1 reste « en cours » ; M2 continue de tourner toutes les N secondes → ses nouvelles lignes s’empilent **au-dessus** ; la ligne M1 « en cours » **descend**. Entre les deux : autant de « vue » que de ticks M2. Un second « en cours » **en bas** de la zone visible.
- Même fichier reposé plus tard : **deux** lignes « en cours » (ancienne + nouvelle), si le chemin est encore le fond courant.

### H2 — Lots plus gros (ou plus fréquents) que le nombre d’écrans

- `plan_batch` vise **un média par écran du lot** (`screens`), pas plus.
- Mais `apply_batch_on` **exclut** les écrans dont une vidéo tourne encore, et peut poser un lot de **1** écran. Fin de vidéo : `restrict=Some([i])` puis souvent un autre tick `restrict=None` (vu dans `diagnostic.log` : `lot applique: 1 ecran(s)`).
- Chaque pose réussie appelle `session.pousser` (`src/app_media/pose.rs`). Un tick à 1 écran **ajoute une ligne** sans faire descendre l’autre « en cours ».
- `next_batch` / playlist : à vérifier seulement si H1 ne suffit pas ; ne pas y toucher en premier.

Le journal du 2026-09-08 (binaire bureau) montre bien l’alternance 2 écrans / 1 écran / `lot vide` tant que les vidéos jouent — cohérent avec H1+H2 **ensemble**, pas tranché.

## Contexte code (lecture seule)

- Table : `src/ui_bas/etendu.rs` — `table_historique` → `composer_lignes` (filtre TOUT = `lignes_session`) → `ligne_table` (`en_cours`, colonne VUE).
- Session : `src/historique_session.rs` — `pousser` / `entrees[0]` = plus récent.
- Pose : `src/app_media/pose.rs` — `pousser` après pose réussie.
- Lots : `src/app_media/lot.rs` — `apply_batch_on`, `ecrans_du_lot`, log `lot applique: N ecran(s) [restrict=…]`.
- Tirage : `src/rotation.rs` — `plan_batch` (un chemin par écran du sous-ensemble).
