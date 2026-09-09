# Backlog — Image « ratée » (~1 s) après ban ou favori

**Statut :** **clos** (pas de code). Recette 2026-09-09 : plus observé.  
**Date d'observation :** 2026-09-07. **Clôture :** 2026-09-09.  
**Périmètre :** constat conservé. Pas de patch timer / pose.

## Décision (2026-09-09)

Chantier ouvert en diagnostic. Recette utilisateur : **tout ok** — le flash ~1 s après ban ou favori n’est plus ressenti. Choix produit : clôturer **sans** réarmer le timer, **sans** toucher `replace_on_screen`.

Les pistes code (timer non réarmé après ban ; clic proche du tick ; favori sans pose) restent des **mécanismes possibles** si le flash revient. Pas de nouvelle fiche tant que ça ne gêne pas.

## Observation d'origine (2026-09-07)

Pendant la **rotation**, après **bannir** une image **ou** la **mettre en favori**, on pouvait se retrouver avec une image affichée **environ 1 seconde** puis passage à la suivante. Ressenti : on **rate** une image (flash, pas un intervalle complet).

À confirmer à l’époque : images seulement ou aussi vidéos ; un écran ou tout le lot ; puits / table / tray / revue.

## Classement (archive)

- Priorité à l’ouverture : **basse** / bug ressenti rotation.
- **Hors périmètre** du sprint cinq-entrées, de l’alignement bande statut, de l’audit corrections, des raccourcis fav/ban ([`BACKLOG-RACCOURCIS-FAV-BAN.md`](BACKLOG-RACCOURCIS-FAV-BAN.md)).

## Contexte code (lecture seule, inchangé)

- Minuterie : `src/app_update/minuterie.rs` — si `next_tick` est échu → `apply_next()` + `rearm_timer()`.
- Rearm : `src/app_media/sessions.rs` — `next_tick = now + interval_secs`. Appelé par fond suivant / précédent, bascule, refresh, **pas** par ban/favori.
- Ban (puits / tray) : `basculer_ban_ecran` → `ban` → `EffetBan::Remplacer` → `replace_on_screen` (`src/app_media/pose.rs`). Pose un **nouveau** fond sur cet écran. **Ne réarme pas** le timer.
- Favori : `basculer_favori_ecran` — annotation seule, **pas** de remplacement, **pas** de kill vidéo. `persist_state` seulement.

Pistes non tranchées (si ça revient) :

1. **Ban + timer non réarmé** : le remplacement s’affiche, `next_tick` d’origine reste ; s’il tombe ~1 s plus tard, `apply_next` zappe le fond tout juste posé.
2. **Clic proche du tick** : ban ou fav coïncide avec un `next_tick` déjà dû.
3. **Favori** : le code ne pose pas. Soit le même voisinage de tick, soit un autre chemin.

## Relance

Seulement si le flash revient. Alors : `diagnostic.log` (ban / favori / `apply_next` / `replace_on_screen` / `rearm_timer`), puis spec. Ne pas réarmer le favori « par symétrie » sans preuve.
