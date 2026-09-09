# Backlog — Compacte : M1 / M2 même taille et police que l’étendu

**Statut :** **pas fait**, hors sprint.  
**Date d'observation :** 2026-09-08.  
**Périmètre :** *ne pas coder tant que le chantier n'est pas ouvert.* Cette fiche reste le constat terrain.  
**Vue :** **compacte uniquement** pour le changement. L’étendu **ne change pas** (c’est la référence).

## Observation utilisateur

En **vue compacte**, les libellés de puits `M1`, `M2`, … sont plus petits / d’une autre police que les mêmes libellés en **vue étendue**.

Attendu **compacte** : même **taille** et même **police** que l’étendu (référence : étendu en lecture, ligne unique serrée).

Attendu **étendu** : inchangé.

## Classement

- Priorité : **basse** / cohérence typo puits.
- **Hors périmètre** du sprint cinq-entrées, des séparateurs compacte ([`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](BACKLOG-BANDE-STATUT-SEPARATEURS.md)), de l’alignement étendu ([`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](BACKLOG-BANDE-STATUT-ALIGNEMENT.md)), des sursauts `ligne_message` ([`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](BACKLOG-LIGNE-MESSAGE-SURSAUTS.md)), du slot Profil Favoris ([`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md)), des raccourcis fav/ban ([`BACKLOG-RACCOURCIS-FAV-BAN.md`](BACKLOG-RACCOURCIS-FAV-BAN.md)).
- Ne pas fusionner. Ne pas retoucher `etendu.rs` pour *cet* écart. Ne pas élargir `PUITS_ECRAN_W` sans recette (l’étendu serre garde déjà le slot 22 px avec la plus grande police).

## Contexte code (lecture seule)

Même helper `libelle_moniteur_puits` (`src/ui_bas/compact.rs`) : `RichText` `M{n}`, `.strong()`, `.monospace()`, slot `PUITS_ECRAN_W` × `TRANSPORT_H`. Seule la **taille** change selon l’appelant.

- Compacte (et étendu non serré) : `FONT_MONO_MICRO` (**10.5**).
- Étendu en lecture, ligne unique serrée (`running && serre`) : `FONT_CHRONO` (**15.0**).

Référence produit = le second appel.

## À faire ultérieurement

1. Dans `compact.rs` seulement : l’appel compact de `libelle_moniteur_puits` passe à `FONT_CHRONO` (comme l’étendu serre).
2. Recette compacte : `M1` / `M2` visuellement alignés sur l’étendu. Recette étendu : inchangé.
3. Slot 22 px : si le glyphe clippe en compacte, recette dédiée — ne pas élargir au jugé.

## Critère d'acceptation (futur)

- Compacte : `M1`, `M2`, … en `FONT_CHRONO` monospace gras, comme l’étendu serre.
- Étendu : inchangé.
- Chrono, badge, actions, seeks : sans régression.

## Relance

Quand ce backlog passe en chantier : `src/ui_bas/compact.rs` (`libelle_moniteur_puits`, appel compact). Relire `docs/UI.md` (puits). Ne pas ouvrir `etendu.rs` pour cet écart.
