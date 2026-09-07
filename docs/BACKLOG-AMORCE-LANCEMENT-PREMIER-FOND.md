# Backlog — Lancement lent du premier fond & liste d'amorce

**Statut :** ouvert, priorité basse, hors sprint courant.  
**Date d'observation :** 2026-09-04.  
**Spec d'implémentation :** [`specs/2026-09-07-liste-amorce-premier-fond.md`](specs/2026-09-07-liste-amorce-premier-fond.md) — prête, à ouvrir explicitement.  
**Périmètre :** *ne pas coder tant que le chantier n'est pas ouvert.* Cette fiche reste le constat terrain.  
**Voir aussi :** inventaire global du code dormant — [`BACKLOG-CODE-DORMANT.md`](BACKLOG-CODE-DORMANT.md).

## Observation utilisateur

Le **lancement de la première image** est perçu comme **long** au démarrage.

Auparavant, l'interface affichait la **liste des 2 images/vidéos sélectionnées pour le prochain démarrage** (une par écran actif). Cette visibilité devrait être **réactivée** : elle rassure sur ce qui va être posé et aide à comprendre l'attente avant le premier fond.

## Classement

- Priorité : **basse** / backlog futur.
- **Hors périmètre** du travail UI / tray en cours.
- Ne pas modifier maintenant la logique de pose, le scan, ni l'amorce persistée.

## Contexte code (lecture seule)

Chantier déjà livré côté moteur, sans UI dédiée aujourd'hui :

- Spec : `docs/specs/2026-08-16-amorce-persistee-premiers-fonds.md`
- Champ persisté : `state::State::amorce` (`src/state.rs`) — prochains médias qu'aurait posés la rotation (un par écran ; images seulement en amorce, pas les vidéos).
- Calcul : `src/amorce.rs` (`calculer`, `lot_utilisable`).
- Pose au démarrage : `src/app_update/bascule.rs` (amorce posée avant la fin du scan quand les chemins existent encore).

Le problème d'origine (scan ~2 s avant le premier fond si l'utilisateur clique tout de suite sur Démarrer) est documenté dans la spec ; l'amorce réduit l'attente côté pose, mais le **ressenti** reste dégradé sans retour visuel dans l'UI.

## À faire ultérieurement

1. **Réafficher** dans la console (compact et/ou étendu) les chemins ou libellés des médias d'amorce pour le prochain démarrage — typiquement **2 entrées** en configuration bi-écran (IMG/VID par ligne, cohérent avec les puits).
2. **Vérifier** si le délai perçu vient encore du scan, de la pose COM, ou d'un cas où l'amorce est vide / ignorée (fichier absent, vidéo exclue de l'amorce).
3. **Ne pas** réintroduire de décodage d'images dans l'app pour des miniatures (cf. P2 abandonné dans `docs/specs/2026-07-02-backlog.md`) sauf décision explicite.

## Critère d'acceptation (futur)

- Avant ou pendant le démarrage, l'utilisateur voit **quels médias** seront posés en premier (alignés sur `state.amorce` et le nombre d'écrans).
- Le premier fond apparaît au moins aussi vite qu'aujourd'hui ; idéalement le libellé réduit l'impression d'attente.
- Aucune régression sur rotation, amorce persistée, scan de fond, tray, ni préférences.

## Relance

Quand ce backlog passe en chantier : suivre [`specs/2026-09-07-liste-amorce-premier-fond.md`](specs/2026-09-07-liste-amorce-premier-fond.md). Relire aussi la spec moteur `2026-08-16-amorce-persistee-premiers-fonds.md`, `src/amorce.rs`, `src/app_update/bascule.rs`, et le bandeau statut / puits dans `docs/UI.md`.
