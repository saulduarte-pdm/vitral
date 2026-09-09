# Backlog — Historique : trop de « vue » entre les « en cours »

**Statut :** **pas fait**, hors sprint.  
**Date d'observation :** 2026-09-08.  
**Périmètre :** *ne pas coder tant que le chantier n'est pas ouvert.* Cette fiche reste le constat terrain.  
**Vue :** table session **étendue**, filtre **TOUT** (pas Favoris / Bannis / Journal).

## Observation utilisateur

2 écrans. En regardant l’historique **entre les lignes « en cours »** :

- Il y a **trop de lignes « vue »** (ex. **4** au lieu de **2**).
- Attendu : à chaque rotation « complète », **autant de nouvelles poses que d’écrans** (ici 2). Les deux fonds **actuellement affichés** restent **en tête** (ou groupés en haut). Entre deux paires « en cours », seulement la paire précédente en « vue ».
- Constat : un « en cours » en haut, **un autre « en cours » tout en bas**. Les « vue » s’accumulent **entre** les deux.

Soupçon utilisateur : soit le **tri / marquage** de la table, soit le moteur **prend plus d’images qu’il n’y a d’écrans** à chaque tick de rotation.

## Classement

- Priorité : **moyenne** / lisibilité de la session + doute sur la taille des lots.
- **Hors périmètre** des raccourcis fav/ban ([`BACKLOG-RACCOURCIS-FAV-BAN.md`](BACKLOG-RACCOURCIS-FAV-BAN.md)), du flash ~1 s après ban/fav ([`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md)), du slot Profil Favoris compacte, des séparateurs / alignement bande statut, de la convention **plus récent en haut** sur toutes les listes ([`BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md`](BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md) — ordre chrono vs trop-plein de « vue » : ne pas fusionner).
- Ne pas fusionner avec le précédent/suivant (`lot_avant_recul`) tant que le constat n’est pas tranché.
- Ne pas « corriger » le timer dans ce chantier.

## Deux hypothèses (à trancher en recette, pas au jugé)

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

Le journal du 2026-09-08 (binaire bureau) montre bien l’alternance 2 écrans / 1 écran / `lot vide` tant que les vidéos jouent — cohérent avec H1+H2 **ensemble**, pas encore tranché.

## Contexte code (lecture seule)

- Table : `src/ui_bas/etendu.rs` — `table_historique` → `composer_lignes` (filtre TOUT = `lignes_session`) → `ligne_table` (`en_cours`, colonne VUE).
- Session : `src/historique_session.rs` — `pousser` / `entrees[0]` = plus récent.
- Pose : `src/app_media/pose.rs` — `pousser` après pose réussie.
- Lots : `src/app_media/lot.rs` — `apply_batch_on`, `ecrans_du_lot`, log `lot applique: N ecran(s) [restrict=…]`.
- Tirage : `src/rotation.rs` — `plan_batch` (un chemin par écran du sous-ensemble).

## À faire ultérieurement

1. Recette 2 écrans, filtre TOUT, rotation avec **une vidéo longue + des images** : noter l’ordre des « en cours » / « vue » et coller 20 lignes de `diagnostic.log` (`lot applique`).
2. Recette images seules, même intervalle : si les 2 « en cours » restent **en tête** et qu’il n’y a que **2 vue** entre deux paires → H1 (vidéo / lots partiels). Si le trop-plein reste → creuser H2.
3. Ne changer ni `plan_batch` ni `en_cours` tant que la recette n’a pas choisi H1 ou H2 (ou les deux).

## Critère d'acceptation (futur)

- 2 écrans, images : les deux fonds affichés = les deux « en cours » **en haut** ; entre deux rotations complètes, **2** lignes « vue » (pas 4+).
- Vidéo longue sur un écran : comportement **décidé** (épingler les « en cours », ou documenter que l’autre écran continue de journaliser au-dessus) — pas le flou actuel.
- Pas deux « en cours » orphelins (haut + bas) pour le même écran sans règle claire.
- Raccourcis, ban/fav, précédent/suivant : sans régression.

## Relance

Quand ce backlog passe en chantier : `src/ui_bas/etendu.rs` (`ligne_table`, `en_cours`), `src/historique_session.rs`, `src/app_media/lot.rs` (`apply_batch_on` / `restrict`). Relire `docs/UI.md` (table session). Recette d’abord, pas de patch au jugé.
