# Backlog — Image très courte juste après une vidéo

**Statut :** **livré**. Recette OK **2026-09-26**.  
**Date d'observation :** 2026-09-24. **Clôture :** 2026-09-26.

## Résolution

Même mécanisme que le flash ~1 s après ban+remplacer ([`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md)) : le `next_tick` continue pendant la vidéo ; l’image tirée à la **fin** de vidéo ne doit pas vivre que le reliquat.

- **Correctif :** après `apply_batch_on(Some(&liberes))` en fin de vidéo, appeler `rearm_timer()` (`src/app_update/videos.rs`).
- **Cousin corbeille :** même règle documentée dans `recycle` (`src/app_media/actions.rs`, commit `4a3d598`).

## Observation d'origine (archive)

Quand une **vidéo s’arrête**, l’**image suivante** pouvait durer environ **une seconde** puis une image suivante tenait l’intervalle complet (ex. 5 s). Chemin typique : **vidéo → image ~1 s → image 5 s**.

Hypothèse confirmée : reliquat de `next_tick` armé pendant la lecture, pas un tirage « volontairement » court.

## Classement (archive)

- Priorité à l’ouverture : **basse** / bug ressenti rotation.
- **Hors** suivant manuel par écran ([`BACKLOG-SUIVANT-PAR-ECRAN.md`](BACKLOG-SUIVANT-PAR-ECRAN.md)).
- **Hors** pause plein écran ([`BACKLOG-PAUSE-PLEIN-ECRAN-RESSOURCES.md`](BACKLOG-PAUSE-PLEIN-ECRAN-RESSOURCES.md)).

## Relance

Seulement si le ressenti revient (vidéo courte vs longue, multi-écrans, pause en cours). Alors : `diagnostic.log` autour de `video terminee` / `lot applique`, vérifier que `rearm_timer` est toujours appelé sur ce chemin.
