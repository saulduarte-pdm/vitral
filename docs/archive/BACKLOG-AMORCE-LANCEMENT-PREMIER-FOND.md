# Backlog — Lancement lent du premier fond & liste d'amorce

**Statut :** lot 1 **livré** (2026-09-07, `a54ee0c`). Lot 2 (logs délai) **pas fait**, seulement si le ressenti reste mauvais.  
**Date d'observation :** 2026-09-04.  
**Spec :** [`specs/2026-09-07-liste-amorce-premier-fond.md`](../specs/2026-09-07-liste-amorce-premier-fond.md).  
**Voir aussi :** inventaire code dormant — [`BACKLOG-CODE-DORMANT.md`](BACKLOG-CODE-DORMANT.md).

## Observation utilisateur

Le **lancement de la première image** est perçu comme **long** au démarrage.

Auparavant, l'interface affichait la **liste des 2 images/vidéos sélectionnées pour le prochain démarrage** (une par écran actif). Cette visibilité devrait être **réactivée** : elle rassure sur ce qui va être posé et aide à comprendre l'attente avant le premier fond.

## Classement

- Lot 1 : **fait**. Lot 2 : optionnel, seulement si le délai reste gênant avec la liste visible.
- Ne pas modifier la logique de pose, le scan, ni l'amorce persistée.

## Contexte code (lecture seule)

Chantier **livré** côté moteur **et** UI (lot 1) :

- Spec : `docs/archive/specs/2026-08-16-amorce-persistee-premiers-fonds.md`
- Champ persisté : `state::State::amorce` (`src/state.rs`) — prochains médias qu'aurait posés la rotation (un par écran ; images seulement en amorce, pas les vidéos).
- Calcul : `src/amorce.rs` (`calculer`, `lot_utilisable`).
- Pose au démarrage : `src/app_update/bascule.rs` (amorce posée avant la fin du scan quand les chemins existent encore).

Le problème d'origine (scan ~2 s avant le premier fond si l'utilisateur clique tout de suite sur Démarrer) est documenté dans la spec moteur. L'amorce réduit l'attente côté pose. La liste « Prochain démarrage » (`src/ui_bas/amorce_ui.rs`) est visible à l'arrêt.

## Fait (lot 1)

- Affichage compact **et** étendu, à l'arrêt, des chemins d'amorce posables (images seulement, badge IMG, `M{n}`).
- Le bloc disparaît dès que la rotation tourne.

## Pas fait (lot 2, optionnel)

1. **Vérifier** le délai perçu seulement si, **avec** la liste visible, le premier fond reste trop long (scan, pose COM, amorce vide).
2. **Ne pas** réintroduire de décodage d'images pour des miniatures.

## Critère d'acceptation (lot 1 — tenu)

- À l'arrêt, l'utilisateur voit **quels médias** seront posés en premier.
- Lot 2 : le premier fond n'est pas plus lent qu'aujourd'hui ; logs seulement si le ressenti reste mauvais.

## Relance

Lot 2 seulement si le ressenti délai reste mauvais : spec § Lot 2, `diag::log`, sans changer la pose.
