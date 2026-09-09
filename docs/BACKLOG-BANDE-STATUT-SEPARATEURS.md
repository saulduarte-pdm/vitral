# Backlog — Points médians ` · ` manquants dans la bande statut compacte à l’arrêt

**Statut :** **fait**.  
**Date d'observation :** 2026-09-07.  
**Date de clôture :** 2026-09-09.  
**Périmètre (à l'ouverture) :** *ne pas coder tant que le chantier n'est pas ouvert.* Cette fiche conserve le constat terrain.  
**Vue :** **compacte**, surtout **à l’arrêt**. Distinct de l’alignement vertical étendu ([`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](BACKLOG-BANDE-STATUT-ALIGNEMENT.md)).

## Résolution

Séparateur ` · ` préfixé dans la chaîne `comptes` (`bande_statut`, `src/ui_bas/compact.rs`) : widget unique, `item_spacing` et padding inchangés. Recette manuelle 2026-09-09 (arrêt / lecture / pause / aucune source / étendu inchangé) validée par l’utilisateur.

## Observation utilisateur

Capture vue compacte **à l’arrêt** : témoin gris, puis

`À L'ARRÊT 75 dossiers · 25510/42251`

avec **Profil** à droite, et le bloc « Prochain démarrage » en dessous.

Entre le libellé statut et « N dossiers », il n’y a qu’une **espace**. L’utilisateur demande le **même** point médian ` · ` **aux mêmes places** que quand c’est **EN LECTURE**.

Attendu (rythme de la synthèse lecture / fiche étendue) :

`À L'ARRÊT · 75 dossiers · 25510/42251`

(et, en lecture : `EN LECTURE · …` au même rythme).

## Classement

- Priorité : **basse** / polish UI (ponctuation).
- **Hors périmètre** du sprint cinq-entrées, de l’audit corrections, de l’**alignement vertical** étendu ([`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](BACKLOG-BANDE-STATUT-ALIGNEMENT.md) : centrage dans la case, pas les ` · `), des sursauts `ligne_message` ([`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](BACKLOG-LIGNE-MESSAGE-SURSAUTS.md)), et du slot Profil Favoris compacte ([`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md)).
- Ne pas fusionner les deux fiches. Ne pas toucher `COMPACT_W`, typo régie, ni la spec DPI.

## Contexte code (lecture seule)

- Compacte : `src/ui_bas/compact.rs` — `bande_statut`. Témoin (`TemoinEtat`) + `libelle_capitale` (statut), puis si sources présentes un second widget `comptes` = `"{n} dossiers · {vues}/{total}"`. Le ` · ` interne (dossiers / vues) est **déjà** là. **Aucun** ` · ` entre le libellé et `comptes` : deux widgets, espacement egui seulement.
- Cet assemblage **ne change pas** selon lecture / pause / arrêt. Si EN LECTURE compacte a déjà l’air « à points », c’est le ` · ` interne de `comptes`, pas un séparateur après le statut. À l’ouverture : recetter **les trois états** compacte, pas seulement l’arrêt.
- Étendu : `src/ui_bas/etendu.rs` — `bande_statut`. Même schéma (libellé, puis `synthese` qui commence par le profil) : `{profil} · {n} dossiers · {vues}/{total} vues · {n} épuisés`. La fiche d’alignement note le rythme `EN LECTURE · profil · N dossiers · vues · épuisés`.
- Témoin : présent à l’arrêt (gris / `Eteint`) comme en lecture (oxide). **Pas** l’écart de la capture.

## À faire ultérieurement

1. Poser un ` · ` **entre** le libellé capitale (`À L'ARRÊT` / `EN LECTURE` / `EN PAUSE`) et le fragment « N dossiers », en vue **compacte**, pour coller au rythme lecture.
2. Recetter compacte : arrêt, lecture, pause, aucune source. Vérifier étendu inchangé (autre fiche pour le centrage).
3. Ne pas « compenser » en changeant `item_spacing` global de la rangée ni le padding de `bande_fill`.

## Critère d'acceptation (futur)

- Vue compacte à l’arrêt : `À L'ARRÊT · N dossiers · vues/total` (points médians aux mêmes places qu’en lecture).
- EN LECTURE / EN PAUSE compacte : même ponctuation.
- Alignement vertical étendu, transport, puits, « Prochain démarrage », tray : sans régression.

## Relance

Quand ce backlog passe en chantier : `src/ui_bas/compact.rs` (`bande_statut`, format `comptes` vs widget statut). Relire `docs/UI.md` (bande statut). Ne pas ouvrir `etendu.rs` pour *cet* écart (centrage = fiche alignement).
