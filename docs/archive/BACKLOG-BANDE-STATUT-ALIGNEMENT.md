# Backlog — Ligne statut collée en haut de la bande (vue étendue)

**Statut :** **fait**, recette OK 2026-09-09.  
**Date d'observation :** 2026-09-07.  
**fix :** allocation RTL d'abord, cluster gauche left_to_right(Align::Center)  
**Périmètre :** *ne pas coder tant que le chantier n'est pas ouvert.* Cette fiche reste le constat terrain.  
**Vue :** **étendue uniquement.** La vue compacte n’est pas concernée.

## Observation utilisateur

En **vue étendue uniquement**, la ligne de gauche de la bande statut :

`EN LECTURE · profil · N dossiers · vues · épuisés`

est collée **en haut** de la case surface. Un vide visible reste sous le texte. Les boutons de droite (« Vue compacte », engrenage) paraissent mieux centrés dans la même bande.

Attendu : témoin + libellé capitale + synthèse **centrés verticalement** dans la case, au même axe que les boutons.

## Classement

- Priorité : **basse** / polish UI.
- **Hors périmètre** du sprint cinq-entrées (P4 DPI **clos**), de l’audit corrections, et de la **vue compacte** (`src/ui_bas/compact.rs` : ne pas y toucher pour cet écart).
- Écart distinct (ponctuation compacte à l’arrêt) : [`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](BACKLOG-BANDE-STATUT-SEPARATEURS.md) — ne pas fusionner.
- Écart distinct (ligne message / sursauts compacte) : [`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](BACKLOG-LIGNE-MESSAGE-SURSAUTS.md) — ne pas fusionner.
- Écart distinct (slot Profil / Favoris compacte) : [`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md) — ne pas fusionner.
- Écart distinct (typo `M1` / `M2` compacte) : [`BACKLOG-PUITS-LABEL-M-COMPACT.md`](BACKLOG-PUITS-LABEL-M-COMPACT.md) — ne pas fusionner.
- Ne pas toucher maintenant à `COMPACT_W`, `BTN_H_MD`, typo régie, ni à la spec DPI.

## Contexte code (lecture seule)

- Bande étendue : `src/ui_bas/etendu.rs` — `bande_statut` : `ui.horizontal` (défaut, probablement `Align::Min`) pour le témoin / `libelle_capitale` / synthèse ; `Layout::right_to_left(Align::Center)` seulement pour Vue compacte + engrenage.
- Cadre : `bande_surface` → `bande_fill` (`src/ds/widgets.rs`) — fond surface, filet, `inner_margin` 8×6. La hauteur de bande suit les enfants (boutons `BTN_H_MD`), pas un jeton de hauteur fixe.
- Libellé : `libelle_capitale` (`src/ds/regie.rs`) — `FONT_MONO_MICRO`, gras, tracking. Témoin : `TemoinEtat` 7 px.

Piste probable : la rangée gauche n’est pas en `Align::Center`, alors que les boutons `BTN_H_MD` imposent la hauteur de la case. À confirmer en recette, pas à patcher au jugé.

## À faire ultérieurement

1. Centrer verticalement témoin + `EN LECTURE` / `EN PAUSE` / `À L'ARRÊT` / `AUCUNE SOURCE` + synthèse dans la bande surface **étendue**.
2. Ne pas changer la hauteur des boutons ni le padding de `bande_fill` « pour compenser ». Ne pas modifier `compact.rs`.
3. Recette visuelle **étendue** : lecture, pause, arrêt, aucune source. Vérifier que la compacte est inchangée.

## Critère d'acceptation (futur)

- En vue étendue, la ligne statut est **au milieu** de la case, pas collée au bord haut.
- Vue compacte / engrenage restent alignés sur le même axe.
- Vue compacte, Paramètres, transport, puits, tray : sans régression.

## Relance

Quand ce backlog passe en chantier : `src/ui_bas/etendu.rs` (`bande_statut`), `bande_surface` / `bande_fill` dans `src/ds/widgets.rs`. Relire `docs/UI.md` (bande statut) et `docs/DESIGN.md` § Statut. Ne pas ouvrir `compact.rs` pour cet écart.
