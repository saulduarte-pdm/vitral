# Backlog — Image très courte juste après une vidéo

**Statut :** **futur**. À investiguer. Pas de code, pas de spec.  
**Date d'observation :** 2026-09-24.  
**Périmètre :** rotation automatique. Une vidéo se termine, l’image qui suit ne tient pas l’intervalle.

## Observation utilisateur

Quand une **vidéo s’arrête**, l’**image suivante** est extrêmement courte. Avec un délai de **cinq secondes**, le ressenti est : la vidéo, puis une image **environ une seconde**, puis une nouvelle image qui, elle, tient les **cinq secondes**.

Chemin typique : **vidéo → image ~1 s → image 5 s**.

Hypothèse à vérifier : le délai est **déjà en train de s’écouler pendant la vidéo** (l’image suivante serait choisie ou le `next_tick` armé en arrière-plan sur l’intervalle). Au retour sur une image, il ne resterait qu’un reliquat (~1 s), puis le tick suivant pose un intervalle complet.

Piste nommée par l’utilisateur : **la sélection** (tirage / pose de l’image au moment où la vidéo finit), pas un délai d’affichage volontairement plus court.

## Classement

- Priorité : **basse** / bug ressenti rotation, à investiguer avant tout correctif.
- **Cousin** du flash ~1 s après ban+remplacer ([`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md), livré) : là, le reliquat de `next_tick` était la cause, et le correctif était `rearm_timer()` au remplacement. Ici le déclencheur est la **fin de vidéo**, pas un ban. Ne pas rouvrir la fiche ban/favori.
- **Hors** suivant manuel par écran ([`BACKLOG-SUIVANT-PAR-ECRAN.md`](BACKLOG-SUIVANT-PAR-ECRAN.md)).
- **Hors** pause plein écran ([`BACKLOG-PAUSE-PLEIN-ECRAN-RESSOURCES.md`](BACKLOG-PAUSE-PLEIN-ECRAN-RESSOURCES.md)).

## Pistes de lecture (pas un diagnostic)

- Minuterie : `src/app_update/minuterie.rs` — `next_tick` échu → `apply_next()` + `rearm_timer()`.
- Rearm : `src/app_media/sessions.rs` — `next_tick = now + interval_secs`.
- Fin de vidéo : le lot libère **un** écran (`apply_batch_on`), voir le commentaire dans [`BACKLOG-SUIVANT-PAR-ECRAN.md`](BACKLOG-SUIVANT-PAR-ECRAN.md). À vérifier si ce passage **réarme** l’intervalle ou laisse le tick déjà parti pendant la lecture.

## Questions ouvertes

- Le `next_tick` continue-t-il pendant toute la durée de la vidéo, ou est-il réarmé à la fin ?
- L’image « une seconde » est-elle le premier tirage post-vidéo (reliquat), et la suivante un tick normal réarmé ?
- Le même raccourci se produit-il si la vidéo est **plus courte** ou **plus longue** que l’intervalle ?
