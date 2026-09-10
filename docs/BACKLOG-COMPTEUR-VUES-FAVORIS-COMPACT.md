# Backlog — Compacte : compteur `vues/total` figé en profil Favoris

**Statut :** **fait**. Chantier clos.  
**Date d'observation :** 2026-09-09.  
**Date de clôture :** 2026-09-10.  
**Périmètre (à l'ouverture) :** *ne pas coder tant que le chantier n’est pas ouvert.* Cette fiche conserve le constat.  
**Vue :** **compacte**, slot **Favoris** (« Jouer les favoris » coché). Les **autres profils** (réels) sont OK.

## Observation utilisateur

En **vue compacte**, avec le profil **Favoris** actif, le compteur de vues de la bande statut (ex. **`560/569`**) **ne bouge pas** pendant la rotation.

Sur les **autres profils**, le même compteur avance normalement.

Attendu : en Favoris, le numérateur avance au fil des poses, comme sur un profil réel (le dénominateur reste le total du pool Favoris).

## Classement

- Priorité : **moyenne** / lisibilité de la session Favoris (compteur mort alors que ça tourne).
- **Hors périmètre** du sprint cinq-entrées, du libellé slot Profil Favoris ([`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md) — **fait**, autre écart), des séparateurs ` · ` ([`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](BACKLOG-BANDE-STATUT-SEPARATEURS.md)), de l’alignement étendu ([`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](BACKLOG-BANDE-STATUT-ALIGNEMENT.md)), des sursauts `ligne_message`, de la typo puits `M1`/`M2`.
- Ne pas fusionner avec le slot « Favoris » (libellé). Ne pas changer `profil_actif` ni le tray. Ne pas « compenser » en cachant le compteur.

## Contexte code (lecture seule)

- Compacte : `src/ui_bas/compact.rs` — `bande_statut`. `vues` / `total` = somme de `app.media.folder_infos` (`f.vues` / `f.total`). Pas de branche Favoris.
- Étendu : `src/ui_bas/etendu.rs` — `bande_statut` **même** somme. **Non observé** par l’utilisateur ; à recetter au chantier (même source → même gel probable).
- Cache : `rebuild_folder_infos` (`src/main.rs`) : `vues` = chemins de `folder_images` présents dans `media.seen`.
- Mode Favoris : `refresh::calculer_avec` ignore `seen` pour la playlist (`src/refresh.rs`, test `mode_favoris_favori_deja_vu_reste_dans_unseen`) : un favori déjà vu reste jouable. Le compteur UI, lui, **continue** de compter via `seen`. Soupçon : le numérateur reste collé aux favoris déjà dans `seen` (ou au `seen` du profil réel), donc **figé** alors que la rotation Favoris tourne.

## À faire ultérieurement

1. Recetter compacte **et** étendu : Favoris coché vs profil réel, même session, compteur avant/après plusieurs poses.
2. Trancher : bug d’affichage compacte vs compteur `folder_infos`/`seen` inadapté au pool Favoris.
3. Fix minimal du **compteur** (numérateur = vues **dans le cycle Favoris**, dénominateur = taille du pool), sans changer la règle « favori déjà vu reste jouable ».

## Critères d'acceptation (futur)

- Compacte + Favoris : `vues/total` avance à chaque pose (jusqu’au total du pool Favoris).
- Compacte + profil réel : inchangé (déjà OK).
- Étendu : même comportement que compacte pour ce compteur, ou documenté si volontairement différent.
- Slot Profil « Favoris », séparateurs, rotation, `seen` pour l’épuisement des profils réels : sans régression.

## Décision (2026-09-10)

`seen` inchangé (`doit_marquer_vu` reste faux en Favoris). `folder_infos` inchangé (table dossiers / épuisés profil réel). Compteur bande = `favoris::compteur_vues_total` : profil réel = somme `folder_infos` ; Favoris = `playlist.vues_cycle()` / `playlist.len()` (compacte et étendu). Relance playlist en fin de cycle : le numérateur repart de 0.
