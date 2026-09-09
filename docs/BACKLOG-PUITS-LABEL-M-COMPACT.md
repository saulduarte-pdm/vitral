# Backlog — Compacte : M1 / M2 même taille et police que l’étendu

**Statut :** **fait**. Correction code et documentation (vue compacte uniquement) ; recette visuelle runtime **OK** (2026-09-09).  
**Date d'observation :** 2026-09-08.  
**Date de clôture :** 2026-09-09.  
**Périmètre :** vue **compacte uniquement**. L’étendu **ne change pas** (toutes variantes).

## Décision produit (confirmée)

- Compacte **M1–M9** : `FONT_CHRONO` (15.0), monospace, strong.
- Compacte **M10+** : repli automatique `FONT_MONO_MICRO` (10.5), monospace, strong. Raison : en `FONT_CHRONO`, `M10+` mesure 27 px vs slot **22 px** (`PUITS_ECRAN_W`) et clipperait (**+5 px**). Pas d’élargissement de `PUITS_ECRAN_W`, pas de troncature volontaire.
- Étendu (serré / en lecture, arrêté, non serré, 1 ou plusieurs colonnes) : **inchangé**.

## Observation utilisateur (historique)

En **vue compacte**, les libellés de puits `M1`, `M2`, … étaient plus petits / d’une autre police que les mêmes libellés en **vue étendue**.

## Classement

- Priorité : **basse** / cohérence typo puits.
- **Hors périmètre** du sprint cinq-entrées, des séparateurs compacte ([`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](BACKLOG-BANDE-STATUT-SEPARATEURS.md)), de l’alignement étendu ([`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](BACKLOG-BANDE-STATUT-ALIGNEMENT.md)), des sursauts `ligne_message` ([`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](BACKLOG-LIGNE-MESSAGE-SURSAUTS.md)), du slot Profil Favoris ([`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md)), des raccourcis fav/ban ([`BACKLOG-RACCOURCIS-FAV-BAN.md`](BACKLOG-RACCOURCIS-FAV-BAN.md)).
- Ne pas fusionner. Ne pas retoucher `etendu.rs` pour *cet* écart. Ne pas élargir `PUITS_ECRAN_W`.
- Clipping possible de **M10+ en étendu serré** (`running && serre`, toujours `FONT_CHRONO`) : **hors scope**, **non résolu**.

## Contexte code

Même helper `libelle_moniteur_puits` (`src/ui_bas/compact.rs`) : `RichText` `M{n}`, `.strong()`, `.monospace()`, slot `PUITS_ECRAN_W` × `TRANSPORT_H`. Seule la **taille** change selon l’appelant.

- `FONT_CHRONO` (**15.0**) : étendu en lecture, ligne unique serrée (`running && serre`) — **inchangé**.
- Branche `!(running && serre)` : appel **partagé**. L’étendu (1 écran, 2 colonnes à l’arrêt, non serré) reste `FONT_MONO_MICRO`. La compacte se dissocie via `app.config.compact` + `taille_libelle_puits_compacte` (M1–M9 `FONT_CHRONO`, M10+ `FONT_MONO_MICRO`).

Mesure `egui::Context` vs slot **22 px** :

| Libellé | `FONT_CHRONO` | vs slot |
|---|---:|---|
| `M1` à `M9` | 18 px | tient (marge 4 px) |
| `M10+` | 27 px | clipperait (**+5 px**) → repli compacte `FONT_MONO_MICRO` |

## Critère d'acceptation

- Compacte M9 : `FONT_CHRONO` ; compacte M10 : `FONT_MONO_MICRO`.
- Étendu : mêmes polices qu’avant (serré lecture = `FONT_CHRONO` ; autres variantes = `FONT_MONO_MICRO`).
- Chrono, badge, actions, seeks, `PUITS_ECRAN_W`, `TRANSPORT_H` : sans régression.

## Vérifications

- **Code :** `cargo check` et test de seuil `taille_libelle_puits_compacte` (M9 / M10) OK.
- **Documentation :** `docs/UI.md` décrit le même seuil compacte et le repli M10+ (slot 22 px, sans élargissement ni troncature) ; étendu inchangé.
- **Recette visuelle runtime :** **OK** (2026-09-09).

## Hors scope (rappel)

Le repli M10+ ne s’applique **pas** à l’étendu serré. Un clipping M10+ y reste possible ; ce n’est **pas** traité ici.
