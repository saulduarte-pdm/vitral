# Backlog — Veille d'écran : y réagir, et y poser les images d'amorce

**Statut :** **futur**. Même produit : Vitral gère aussi l'image quand l'écran est en veille. Pas un produit à part. Pas de code, pas de spec.  
**Date d'observation :** 2026-09-24. Précision 2026-09-24 : ce n'est pas un produit supplémentaire.  
**Périmètre :** la pose d'image de Vitral, étendue au moment où l'écran passe en veille. Portable en priorité ; le besoin n'est pas celui de l'usage courant (bureau, veille d'écran peu utilisée).

## Observation utilisateur

Beaucoup de gens, surtout sur **portable**, laissent l'écran passer en veille. Vitral pose déjà les fonds en usage normal ; il ne gère pas encore l'image à ce moment-là.

Piste liée : pendant cette veille, **afficher deux images** — une par écran — et en particulier **celles déjà préparées pour le prochain démarrage** (le bloc « Prochain démarrage », amorce).

## Classement

- Priorité : **basse** / même produit, plus tard. Pas un produit à part.
- Hors sprint courant. Ne pas ouvrir de branche tant que le besoin n'est pas recadré.
- **Hors** pause sélective plein écran (déjà là : une app plein écran met la rotation en pause).
- **Hors** écran noir / STOP (couverture réversible, pas une veille Windows).
- L'amorce affichée à l'arrêt est **livrée** ([`BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md`](BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md)). Cette fiche ne la réouvre pas : elle demande si ces mêmes chemins peuvent servir **d'image de veille**.

## Questions ouvertes (pas tranchées)

- Vitral **devient** l'écran de veille Windows, ou il **réagit** seulement quand Windows éteint l'écran (pause, ne pas lutter contre la veille, reprendre au réveil) ?
- Les deux images de veille sont-elles **toujours** l'amorce (images seulement, une par écran), ou un tirage à part ?
- Que deviennent une **vidéo en cours** et la minuterie pendant la veille ?

## Contexte code (lecture seule, 2026-09-24)

- Amorce : `state::State::amorce`, calcul `src/amorce.rs`, affichage à l'arrêt `src/ui_bas/amorce_ui.rs`. Images seulement, un chemin par écran actif.
- Aucun branchement veille / écran de veille Windows repéré dans le moteur de pose.
