# Backlog — Journal : « session en cours » mange le compteur

**Statut :** **fait** (2026-09-14, `feat/journal-compteur-session-en-cours`).  
**Date d'observation :** 2026-09-13.  
**Périmètre :** livré — suffixe retiré, compteur `N entrées` seul.  
**Vue :** **étendue**, bande d’onglets HISTORIQUE — constat terrain sur l’onglet **JOURNAL** (779 lignes). Le même libellé est dessiné pour **tous** les filtres.

## Observation utilisateur

En **JOURNAL**, dès que le compteur dépasse quelques chiffres (3–5, ici **779**), le texte de droite **mange** la piste d’onglets : `JOURNAL` et `779` se collent (`JOURNAL779`).

Le suffixe **`session en cours`** prend une largeur disproportionnée pour une info déjà donnée par le gros bouton Démarrer / Arrêter en bas. Décision produit : **le suffixe dégage**, pour laisser de la place au compteur **`N entrées`**.

## Classement

- Priorité : **haute** / lisibilité de la bande HISTORIQUE (collision visuelle, pas un polish).
- **Hors périmètre** du sprint cinq-entrées, des listes « plus récent en haut », du trop-plein « vue » / « en cours » (clos), de l’extraction `App` par domaines.
- Ne pas fusionner avec le contenu des lignes JOURNAL (heure / événement) ni avec « Effacer le journal ».
- Ne pas élargir la fenêtre ni réduire les puces TOUT / FAVORIS / … pour « compenser ».

## Contexte code (lecture seule)

- Bande : `src/ui_bas/etendu.rs` — `bande_onglets` : piste d’onglets à gauche ; à droite, `right_to_left`, le bouton Effacer puis un seul `label` :

  `{n} {LabelEntrees} · {LabelSessionEnCours}`

  `n` = `journal().len()` si JOURNAL, sinon `composer_lignes(…).len()`.
- i18n : `TrKey::LabelSessionEnCours` (`src/i18n/*.rs`) — aujourd’hui uniquement ce label.
- Transport bas (Démarrer / Arrêter) : déjà le témoin de session ; pas besoin d’un second libellé dans la bande HISTORIQUE.

Piste probable : en `right_to_left`, le label monospace (compteur + suffixe) + le bouton Effacer **prennent avant** la piste ; à 3+ chiffres le label déborde sur `JOURNAL` (et éventuellement IMAGES). À confirmer en recette, pas à patcher au jugé.

## À faire ultérieurement

1. Retirer **` · session en cours`** (et le `TrKey` s’il n’a plus d’appelant). Garder **`N entrées`**.
2. Recette **JOURNAL** avec un compteur à 1 chiffre, 3 chiffres, 4–5 chiffres : les puces restent lisibles, pas de collage `JOURNAL779`.
3. Recette des autres onglets (TOUT, FAVORIS, …) : même bande, même règle, pas de régression Effacer.

## Critères d'acceptation (futur)

- JOURNAL à 779 (et plus) : piste d’onglets intacte ; compteur `N entrées` visible à droite, **sans** « session en cours ».
- Le bouton Démarrer / Arrêter reste le seul indicateur de session dans cette zone.
- TOUT / FAVORIS / BANNIS / VIDÉOS / IMAGES, Effacer, table : sans régression.

## Relance

Quand ce backlog passe en chantier : `bande_onglets` dans `src/ui_bas/etendu.rs`, nettoyage i18n `LabelSessionEnCours`. Relire `docs/UI.md` (bande HISTORIQUE). Ne pas toucher au moteur de journal ni à `composer_lignes`.
