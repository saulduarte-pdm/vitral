# Spec — Fond suivant reprend l’historique

**Date :** 2026-09-07
**Statut :** **livré** (2026-09-07) — recette OK sur `target\release\vitral.exe` (`acb7420`).
**Fiche amont :** [`BACKLOG-ROTATION-PRECEDENT-SUIVANT.md`](../archive/BACKLOG-ROTATION-PRECEDENT-SUIVANT.md)
**Design :** [`2026-09-07-rotation-precedent-suivant-design.md`](../archive/superpowers/specs/2026-09-07-rotation-precedent-suivant-design.md)

## 0. Décisions prises

| Question | Décision |
|---|---|
| Approche | **A** — `apply_next` bidirectionnel + snapshot `lot_avant_recul`. |
| Tick pendant un recul | **Oui** : même règle que Fond suivant (bouton / tray / Win+Maj+N). |
| `apply_batch_on` | **Intouchable** comme tirage neuf. Remet `recul_index` à 0 **et** vide `lot_avant_recul`. Fin de vidéo (`Some(&liberes)`) sort de l’historique. |
| Présent | N’est pas dans `historique`. Sauvé au **premier** Previous **réussi** seulement. |
| Pose d’un pas d’historique | Copie de `apply_previous` : `kill_all_videos` + `poser_media(..., false)` + `ecran_utilisable`. |
| i18n | Pas de nouvelle clé. `StatutFondsPrecedentsReappliques` pour un pas d’historique. |
| Ban / favori / amorce | Hors périmètre. |

## Problème

`historique[ecran][0]` est le plus récent **évincé**, pas le lot à l’écran. `apply_previous` repose la pile **sans** y pousser le présent (`poser_media(..., false)`). `apply_next` appelle `apply_batch_on`, qui remet `recul_index` à 0 et tire un lot neuf. Après ◀◀, ▶▶ ne peut pas retrouver l’image quittée.

Avant ce chantier, `docs/UI.md` Transport disait : Fond suivant = lot neuf et curseur à zéro. C’est changé.

## Cible

```
C à l’écran, pile [B, A]
◀◀ → B (présent C sauvé)
◀◀ → A
▶▶ → B
▶▶ → C
▶▶ → tirage neuf
```

Même séquence si ▶▶ est le **tick**, le **tray**, ou **Win+Maj+N**.

## Lot unique

### Comportement

**`apply_previous`** — insérer le snapshot **après** le garde « lot vide », **avant** `poser_media` :

1. Lot = `lot_depuis_historique(historique, recul_index)` filtré par `ecran_utilisable`. Vide → statut `StatutAucunFondPrecedent`, return (pas de snapshot, pas d’incrément).
2. Si `recul_index == 0` : `lot_avant_recul = current_batch.clone()`.
3. Sinon : ne pas toucher `lot_avant_recul`.
4. Reste inchangé (`kill_all_videos`, pose, `recul_index += 1`, toast).

**`apply_next`** — ne plus déléguer aveuglément :

```
si recul_index == 0:
    apply_batch_on(None)
sinon:
    recul_index -= 1
    si recul_index == 0:
        lot = paires (ecran, chemin) de lot_avant_recul, chemins vides omis
    sinon:
        lot = lot_depuis_historique(historique, recul_index - 1)
    filtrer ecran_utilisable
    même pose que apply_previous (kill, poser_media false, toast, pas d'incrément — déjà décrémenté)
    ne PAS vider lot_avant_recul ici
```

Après *n* Previous : écran = `historique[n-1]`, `recul_index == n`.
Après décrément à `k >= 1` : reposer `historique[k-1]` = `lot_depuis_historique(..., k - 1)`.
Après décrément à `0` : reposer `lot_avant_recul`.

**`apply_batch_on`** : garder `recul_index = 0` en tête, ajouter `lot_avant_recul.clear()`.

Extraire un helper privé de pose (kill + boucle `poser_media` false + toast) **si** ça évite de dupliquer `apply_previous` ; sinon dupliquer le minimum. Pas de nouveau module.

### Fichiers

- Modifier : `src/app_historique.rs` (`lot_avant_recul` + commentaire `recul_index`)
- Modifier : `src/app_media/lot.rs` (`apply_previous` snapshot, `apply_next` branche, `apply_batch_on` clear, tests)
- Modifier : `src/main.rs`, `src/app_bootstrap.rs` (init du champ)
- Modifier : `docs/UI.md` § Transport (contrat suivant)
- Relire sans modifier : `src/rotation.rs` (`lot_depuis_historique`), `src/app_media/actions.rs` (`action_next` / `action_previous` déjà `apply_next` + `rearm_timer`), `src/app_update/minuterie.rs` (tick → `apply_next`)
- `HistoriqueState::default()` : tests `app_update/tests_support.rs` OK sans touche si `Default`

### Tests (`src/app_media/lot.rs`, même fixtures `preparer_piles` / `fixture_test`)

Le test `apply_batch_on_remet_recul_index_a_zero` **reste** (contrat `apply_batch_on`). Étendre : `lot_avant_recul` vide après `apply_batch_on`.

Ajouter (même style que les tests Previous : `recul_index` + snapshot, **pas** d’assert COM) :

1. **`apply_next_sans_recul_laisse_recul_a_zero`** — `recul_index == 0` avant/après `apply_next`.
2. **`apply_previous_puis_apply_next_revient_recul_zero`** — pile d’un cran + `current_batch` rempli ; Previous → `recul_index == 1` et `lot_avant_recul` égal au présent cloné ; `apply_next` → `recul_index == 0`.
3. **`apply_previous_trois_puis_apply_next_trois_revient_au_present`** — pile 3+ ; 3 Previous (`recul_index == 3`) ; 3 `apply_next` → `recul_index == 0`.
4. **`apply_previous_deuxieme_ne_ecrase_pas_lot_avant_recul`** — snapshot du premier Previous inchangé au deuxième.
5. **`apply_previous_pile_vide_ne_remplit_pas_lot_avant_recul`** — étendre le test pile vide : `lot_avant_recul` reste vide.
6. **`apply_next_au_present_vide_lot_avant_recul`** — après restauration (`recul_index == 0`), un `apply_next` de plus : curseur toujours 0, `lot_avant_recul` vide (`apply_batch_on`).

Filet : `cargo test --locked --lib apply_previous apply_next apply_batch_on_remet lot_depuis_historique`.

Pas de test COM. Recette manuelle : rotation en cours, ◀◀ puis ▶▶ → même image ; ◀◀ ×3 puis ▶▶ ×3 → même pile ; ▶▶ ensuite → neuf ; laisser le tick faire le ▶▶.

### Doc

`docs/UI.md` Transport : remplacer « Fond suivant pose un lot neuf et remet le curseur à zéro » par : tant que l’utilisateur a reculé, Fond suivant (et le tick) avance dans cette pile jusqu’au présent ; hors recul, lot neuf. Retirer la ligne « Écart connu » vers la fiche une fois livré.

## Hors périmètre

- Approches B (pile unique) et C (forward stack).
- Nouvelle clé i18n, chrome, tray.
- `basculer_ban_ecran` / `basculer_favori_ecran`, amorce, `HISTORIQUE_MAX`.
- Coder sur `fix/diag-flash-apres-ban`. Branche : `feat/rotation-precedent-suivant` depuis `main` à jour.

## Critères d'acceptation

- [x] Reculer 1× puis avancer → même lot qu’avant le recul.
- [x] Reculer 3× puis avancer 3× → même pile ; le 4ᵉ suivant est un lot neuf.
- [x] Tick, tray, Win+Maj+N : même règle (`apply_next`). Recette bouton + tick 2026-09-07.
- [x] Hors recul : suivant / tick = lot neuf, comme aujourd’hui.
- [x] Previous à bout de pile : avertissement, curseur inchangé.
- [ ] Ban, favori, amorce, pause, bi-écran Previous : sans régression (pas recettés à part).
- [x] Recette sur `target\release\vitral.exe` recompilé du HEAD (`acb7420`, 2026-09-07).

## Relance

**Livré.** Ne pas ré-exécuter. `src/app_media/lot.rs`, `HistoriqueState::lot_avant_recul`.
