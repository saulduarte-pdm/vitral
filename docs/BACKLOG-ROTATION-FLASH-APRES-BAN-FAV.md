# Backlog — Image « ratée » (~1 s) après ban ou favori

**Statut :** **pas fait**, à creuser, hors sprint.  
**Date d'observation :** 2026-09-07.  
**Périmètre :** *ne pas coder tant que le chantier n'est pas ouvert.* Diagnostic d’abord. Pas de patch timer / pose au jugé.

## Observation utilisateur

Pendant la **rotation**, après **bannir** une image **ou** la **mettre en favori**, on peut se retrouver avec une image affichée **environ 1 seconde** puis passage à la suivante. Ressenti : on **rate** une image (flash, pas un intervalle complet).

À confirmer : images seulement ou aussi vidéos ; un écran ou tout le lot ; puits / table / tray / revue.

## Classement

- Priorité : **basse** / bug ressenti rotation. **À investiguer** avant tout correctif.
- **Hors périmètre** du sprint cinq-entrées, de l’alignement bande statut, de l’audit corrections, des raccourcis fav/ban ([`BACKLOG-RACCOURCIS-FAV-BAN.md`](BACKLOG-RACCOURCIS-FAV-BAN.md)).
- Ne pas toucher maintenant à `interval_secs`, `apply_batch_on`, ni au timer « pour voir ».

## Contexte code (lecture seule)

- Minuterie : `src/app_update/minuterie.rs` — si `next_tick` est échu → `apply_next()` + `rearm_timer()`.
- Rearm : `src/app_media/sessions.rs` — `next_tick = now + interval_secs`. Appelé par fond suivant / précédent, bascule, refresh, **pas** par ban/favori.
- Ban (puits / tray) : `basculer_ban_ecran` → `ban` → `EffetBan::Remplacer` → `replace_on_screen` (`src/app_media/pose.rs`). Pose un **nouveau** fond sur cet écran. **Ne réarme pas** le timer.
- Favori : `basculer_favori_ecran` — commentaire explicite : annotation seule, **pas** de remplacement, **pas** de kill vidéo. `persist_state` seulement.

Pistes à classer au diagnostic (aucune n’est tranchée) :

1. **Ban + timer non réarmé (forte pour le ban)** : le remplacement s’affiche, `next_tick` d’origine reste ; s’il tombe ~1 s plus tard, `apply_next` zappe le fond tout juste posé.
2. **Clic proche du tick** : ban ou fav coïncide avec un `next_tick` déjà dû → flash indépendant de l’action, attribué au geste.
3. **Favori** : le code ne pose pas. Soit le même voisinage de tick, soit un autre chemin (mode playlist favoris, table session, revue) encore non identifié.

## À faire ultérieurement

1. Reproduire avec `target/release/diagnostic.log` : horodatage ban / favori / `apply_next` / `replace_on_screen` / `rearm_timer`.
2. Mesurer l’écart `now` vs `next_tick` au moment du clic.
3. Trancher image vs vidéo, puits vs tray vs table.
4. Seulement ensuite : spec + correctif (ex. réarmer après `replace_on_screen` **si** le constat le justifie). Ne pas réarmer le favori « par symétrie » sans preuve.

## Critère d'acceptation (futur)

- Après ban ou favori, le fond visible a **au moins un intervalle complet** (sauf fond suivant / précédent explicite).
- On ne « rate » plus une image en flash ~1 s.
- Pause, plein écran, tray, amorce, multi-écran : sans régression.

## Relance

`src/app_media/actions.rs` (`ban`, `basculer_favori_ecran`), `replace_on_screen`, `rearm_timer`, `minuterie.rs`. Logs : `target/release/diagnostic.log`.
