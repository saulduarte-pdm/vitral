# Design : Fond suivant reprend l’historique

Date : 2026-09-07. Décisions validées en session (approche **A**, tick = historique).

Spec opérationnelle : [`docs/specs/2026-09-07-rotation-precedent-suivant.md`](../../specs/2026-09-07-rotation-precedent-suivant.md).
Fiche : [`docs/archive/BACKLOG-ROTATION-PRECEDENT-SUIVANT.md`](../../archive/BACKLOG-ROTATION-PRECEDENT-SUIVANT.md).

## Objectif

Après un ou plusieurs **Fond précédent**, **Fond suivant** (bouton, tray, Win+Maj+N) **et le tick** reposent le lot qu’on vient de quitter, jusqu’au présent. Hors recul, le suivant reste un tirage neuf.

## Décisions validées

| Question | Décision |
|---|---|
| Approche | **A** — `apply_next` bidirectionnel + snapshot du présent. Pas de pile unique, pas de pile navigateur. |
| Tick pendant un recul | **Même règle** que Fond suivant : avance dans l’historique, puis tirage neuf une fois `recul_index == 0`. |
| Où brancher | Uniquement `apply_next`. `apply_batch_on` reste un tirage neuf et remet le curseur à 0. |
| Présent quitté | N’est pas dans `historique`. Au **premier** Previous réussi (`recul_index == 0` et lot non vide), cloner `current_batch` → `lot_avant_recul` (session, jamais persisté). |
| Pose | Même séquence que `apply_previous` : `kill_all_videos`, `poser_media(..., false)`, filtre `ecran_utilisable`. |
| i18n | **Pas de nouvelle clé.** Toast `StatutFondsPrecedentsReappliques` pour un pas d’historique. |
| Ban / favori / amorce | Hors chantier. |
| Fin de vidéo | `apply_batch_on(Some(&liberes))` inchangé : tirage neuf sur les écrans libérés, curseur à 0. |

## Données

`HistoriqueState` (`src/app_historique.rs`) :

- `recul_index` — inchangé. `0` = on affiche le présent.
- `lot_avant_recul: Vec<PathBuf>` — clone de `current_batch` au premier recul réussi. Jamais dans `state.json`. **Ne pas le vider** dans `apply_next` (il sert encore quand `recul_index` redescend à 0). Seul `apply_batch_on` le vide.

Constructeurs explicites à étendre : `src/main.rs`, `src/app_bootstrap.rs`. `HistoriqueState::default()` (tests) suffit si le champ dérive `Default`.

## Comportement

**Fond précédent** (`apply_previous`), avant `poser_media` :

1. Calculer le lot (`lot_depuis_historique` + `ecran_utilisable`). Si vide : inchangé (avertissement, pas de snapshot, pas d’incrément).
2. Si `recul_index == 0` : `lot_avant_recul = current_batch.clone()`.
3. Pose actuelle, puis `recul_index += 1`.
4. Les Previous suivants **ne** réécrivent **pas** le snapshot.

**Fond suivant** (`apply_next`) :

Après *n* Previous, l’écran montre `historique[n-1]` et `recul_index == n` (déjà testé).

- Si `recul_index == 0` : `apply_batch_on(None)` inchangé.
- Sinon : `recul_index -= 1`, puis
  - si `recul_index == 0` : poser `lot_avant_recul` (chemins vides omis) ;
  - si `recul_index >= 1` : poser `lot_depuis_historique(historique, recul_index - 1)`.

Exemple : C à l’écran, pile `[B, A]`. Previous → B, snapshot C, `recul=1`. Previous → A, `recul=2`. Suivant → B, `recul=1`. Suivant → C, `recul=0`. Suivant → tirage neuf.

**`apply_batch_on`** : première ligne inchangée `recul_index = 0`, et **vider** `lot_avant_recul`.

## Hors périmètre

- Refactor pile unique / forward stack.
- Nouvelle clé i18n, UI, tray.
- Ban, favori, amorce, playlist, `HISTORIQUE_MAX` (reste 5).
- Changement de topologie pendant un recul au-delà du filtre `ecran_utilisable`.
- Coder sur `fix/diag-flash-apres-ban` : branche `feat/rotation-precedent-suivant` depuis `main`.
