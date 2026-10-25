# Backlog — Fond suivant ne revient pas à l’image qu’on vient de quitter

**Statut :** **livré** (2026-09-07, `acb7420` sur `main`). Recette OK.  
**Date d'observation :** 2026-09-07.  
**Spec :** [`specs/2026-09-07-rotation-precedent-suivant.md`](../specs/2026-09-07-rotation-precedent-suivant.md) (approche A, tick = historique).

## Observation utilisateur

On fait **marche arrière** (fond précédent / ◀◀) pour remonter dans l’historique. Puis **avance rapide** (fond suivant / ▶▶) : Vitral **ne revient pas** à l’image où on était. Il en **prend une nouvelle**.

Attendu : après un recul, le suivant reprend le fond qu’on vient de quitter (comme un historique avant / après), pas un tirage neuf.

## Classement

- Priorité : **basse** / changement produit (pas un bug accidentel).
- **Hors périmètre** du sprint cinq-entrées, du flash ban/favori, de l’alignement bande statut.
- Livré : ne pas rouvrir sauf régression.

## Livré

- Snapshot `lot_avant_recul` au premier Previous réussi. `apply_next` (bouton, tick, tray, Win+Maj+N, Démarrer) reprend la pile jusqu’au présent. `apply_batch_on` reste un tirage neuf et vide le snapshot.
- Recette 2026-09-07 : ◀◀ puis ▶▶ → même image ; ×3 puis ×3 → même pile ; suivant ensuite → neuf.

## Relance

**Ne pas ré-exécuter.** Spec + `docs/UI.md` § Transport. Réouvrir seulement si le suivant redevient un tirage neuf pendant un recul.
