# Backlog — Image « ratée » (~1 s) après ban ou favori

**Statut :** **livré** pour le **ban qui remplace** (PR [#9](https://github.com/saulduarte-pdm/vitral/pull/9), `ecc13b6`, mergé `493a1a9`). Recette 2026-09-14 : le fond de remplacement tient l’intervalle entier. Favori : timer inchangé (pas de pose).  
**Date d'observation :** 2026-09-07. **Livraison :** 2026-09-14.

## Décision

- **Ban + `EffetBan::Remplacer` :** même règle que Fond suivant — `replace_on_screen` puis `rearm_timer()` (`src/app_media/actions.rs`). Test : `ban_remplacer_rearme_un_intervalle_complet`.
- **Favori :** annotation seule, **pas** de réarmement « par symétrie ».
- La clôture « sans code » du 2026-09-09 (flash plus observé) est **remplacée** : le mécanisme (reliquat de `next_tick`) était toujours dans `main` jusqu’à la PR #9.

## Observation d'origine (2026-09-07)

Pendant la **rotation**, après **bannir** une image **ou** la **mettre en favori**, on pouvait se retrouver avec une image affichée **environ 1 seconde** puis passage à la suivante. Ressenti : on **rate** une image (flash, pas un intervalle complet).

## Classement (archive)

- Priorité à l’ouverture : **basse** / bug ressenti rotation.
- **Hors périmètre** du sprint cinq-entrées, de l’alignement bande statut, de l’audit corrections, des raccourcis fav/ban ([`BACKLOG-RACCOURCIS-FAV-BAN.md`](BACKLOG-RACCOURCIS-FAV-BAN.md)).

## Contexte code

- Minuterie : `src/app_update/minuterie.rs` — si `next_tick` est échu → `apply_next()` + `rearm_timer()`.
- Rearm : `src/app_media/sessions.rs` — `next_tick = now + interval_secs`. Appelé par fond suivant / précédent, bascule, refresh, **et** par ban+remplacer.
- Ban (puits / tray) : `basculer_ban_ecran` → `ban` → `EffetBan::Remplacer` → `replace_on_screen` puis `rearm_timer()`.
- Favori : `basculer_favori_ecran` — annotation + persist, **pas** de remplacement, **pas** de `rearm_timer`.

Piste restante si un flash revient **au favori** : voisinage de tick (clic pile quand `next_tick` est dû), pas un oubli de pose.

## Relance

Seulement si le flash revient **après favori** (ou après un ban qui ne remplace pas). Alors : `diagnostic.log` (favori / `apply_next`), puis spec. Ne pas réarmer le favori sans preuve.
