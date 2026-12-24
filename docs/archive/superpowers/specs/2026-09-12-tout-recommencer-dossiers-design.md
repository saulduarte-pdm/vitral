# Design : Tout recommencer (onglet Dossiers)

Date : 2026-09-12. Décisions validées en session (approche **A**, réponses **A** puis layout **B**).

Antécédents : reset global `action_reset_cycle` (pied étendu + CTA d’épuisement) ; **Recommencer** par dossier ; confirmation in-place **Tout supprimer**.

## Objectif

Depuis l’onglet Dossiers (Paramètres), relancer **toute** la bibliothèque d’un clic confirmé, sans parcourir 70 lignes **Recommencer**, et sans quitter Paramètres pour le pied **Réinitialiser le cycle**.

## Décisions validées

| Question | Décision |
|---|---|
| Sens de « tout » | **A** — Même effet que **Réinitialiser le cycle** : toutes les vues, filtre ignoré. |
| Confirmation | **A** — 2ᵉ rangée Confirmer / Annuler, même schéma que Tout supprimer. |
| Placement | Recette 2026-09-13 : ligne 1 Ajouter \| Rafraîchir \| Filtrer (trois égaux). Ligne 2 : Tout recommencer \| Tout supprimer. (Le Filtrer pleine largeur du cadrage initial était trop isolé.) |
| Disponibilité | **A** — Grisé s’il n’y a aucune image vue, ou aucun dossier. |
| Surfaces | **A** — Onglet Dossiers seulement. Pied, tray, agent inchangés. |
| Branchement | **A** — Réutiliser `action_reset_cycle`. Pas de boucle par dossier. Pas de troisième action métier. |

## Comportement

Toolbar actuelle : 2×2 (Ajouter / Rafraîchir, Filtrer / Tout supprimer), puis rangée de confirmation si Tout supprimer est armé.

Toolbar cible :

1. Ajouter \| Rafraîchir \| Filtrer (trois égaux).
2. Tout recommencer \| Tout supprimer (moitié / moitié).
3. Si une confirmation est armée : Confirmer … \| Annuler (moitié / moitié), **sous** la ligne 2, sans remplacer Filtrer ni les deux « tout ».

**Tout recommencer** est actif seulement s’il y a au moins un dossier **et** au moins une image dans les vues. Sinon grisé ; pas de rangée de confirmation fantôme.

Clic (bouton actif) : arme la confirmation reset, **désarme** la confirmation retrait si elle était ouverte (un seul mode à la fois). Symétrique : cliquer Tout supprimer désarme la confirmation reset.

Confirmer : appelle `action_reset_cycle` (vide vues et illisibles, persiste l’état, `cycle_epuise = false`, scan, statut **Cycle réinitialisé.**). Désarme le drapeau. On **reste** sur l’onglet Dossiers. Les compteurs ligne passent à 0/N après le refresh. Le filtre textuel, s’il est ouvert, n’est pas effacé.

Annuler : désarme seulement le drapeau reset.

Clic Filtrer / Ajouter / Rafraîchir pendant une confirmation : la confirmation **reste** (même règle que Tout supprimer aujourd’hui).

Les **Recommencer** par ligne restent, sans confirmation. Le pied **Réinitialiser le cycle** reste, sans confirmation, hors Paramètres.

## Libellés

| Rôle | FR (source) |
|---|---|
| Bouton | Tout recommencer |
| Confirmer | Confirmer tout recommencer |
| Annuler | Annuler (clé existante) |
| Statut après succès | Cycle réinitialisé. (clé existante) |

Mêmes clés dans toutes les langues déjà servies. Pas d’icône nouvelle.

## États limites

- Liste vide : ligne 3 visible, les deux boutons grisés ; aucune rangée de confirmation.
- Confirmation reset ouverte, puis plus aucune vue (cas rare, scan / autre action) : la rangée se ferme, le bouton se grise.
- Cycle déjà épuisé : bouton actif (il y a des vues) ; c’est le cas d’usage principal.
- Cycle à 80 % : bouton actif ; confirmé, tout repart à zéro (pas seulement les épuisés).

## Hors périmètre

- Tray, pipe agent, raccourci clavier.
- Confirmation au pied ou en vue compacte (D5 inchangée : pas de CTA d’épuisement en compact).
- Reset limité au filtre / aux dossiers épuisés / aux dossiers affichés.
- Changer le comportement de `action_reset_cycle` (illisibles, persistance, scan).
- Refonte générale de la toolbar au-delà des deux lignes d'actions décrites.

## Tests

Fonctions pures du même style que `confirmation_retrait_visible` :

- confirmation reset visible seulement si drapeau armé **et** au moins une vue **et** au moins un dossier ;
- liste vide ou zéro vue : pas de rangée fantôme ;
- bouton considéré actif ssi `n_dossiers > 0` et `n_vues > 0` ;
- armer reset désarme retrait, et l’inverse.

`action_reset_cycle` : déjà le contrat du pied ; les nouveaux appels ne le dupliquent pas. Vérifier que l’appelant reset désarme son drapeau après succès (comme `action_tout_retirer`).

Preuve manuelle : onglet Dossiers, bibliothèque avec vues → clic → confirmer → compteurs à 0 ; bouton grisé ensuite ; Tout supprimer toujours confirmé à part.

Pas de recette tray / agent.

## Notes

Risque UX : deux actions « tout » côte à côte. La confirmation et les libellés distincts (recommencer vs supprimer) mitigent le clic de trop. Pas d’undo au-delà d’un nouveau cycle de rotation.
