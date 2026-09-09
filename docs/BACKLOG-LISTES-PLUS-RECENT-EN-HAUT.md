# Backlog — Listes : plus récent en haut (sauf dossiers)

**Statut :** **livré** (affichage + recette OK 2026-09-09). Trop-plein « vue » entre en-cours : autre fiche.  
**Date d'observation :** 2026-09-08. Recette validée : 2026-09-09.  
**Périmètre :** clos pour ce chantier. Constat + règle produit conservés en archive.  
**Vue :** toutes les listes scrollables (Paramètres et table session).

## Règle

À l’ouverture d’une liste, **le plus récent est en haut**. Descendre = remonter dans le temps.

Exemple : onglet Bannis → en tête, le **dernier banni** ; plus bas, les plus anciens.

Même principe partout où on affiche une **suite d’événements** (ban, favori, historique de session, journal).

## Exception — dossiers

Les **dossiers** ne suivent pas le chrono : un **tri alphabétique** (chemin) est plus lisible pour parcourir des sources. Le sélecteur déjà là (`FolderSort` : Ajout / Nom / Avancement) reste ; ce chantier ne le remplace pas par « dernier ajouté en haut » sauf si la recette dit que Ajout est trompeur.

## Historique (vue étendue)

- En tête : les **deux « en cours »** (autant que d’écrans), parce que ce sont les fonds **actuellement** posés = les plus récents à l’écran.
- Derrière : le reste de la session (vues, etc.).
- Les images **en préparation** (amorce / prochain démarrage) **après** les en-cours, c’est cohérent — ne pas les coller au-dessus.

Le trop-plein de lignes « vue » entre deux « en cours » était **une autre fiche**, **clos** le 2026-09-09 (ressenti 2 écrans OK, pas de patch moteur) : [`BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`](BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md). Ici on a livré l’**ordre** (récent → ancien) ; le « en cours » en bas en découlait surtout.

## Surfaces recettées (2026-09-09)

| Surface | Attendu | Recette |
|---|---|---|
| Paramètres → **Bannis** | Dernier ban en haut | OK |
| Paramètres → **Favoris** | Dernier favori en haut | OK |
| Table session **TOUT** | En-cours en tête, puis plus récent → plus ancien | OK |
| Table session **BANNIS** / **FAVORIS** | Même règle chrono que l’onglet Paramètres correspondant | OK |
| Paramètres → **Dossiers** | Alpha (Nom) si c’est le tri choisi | OK |
| Bloc **Prochain démarrage** / amorce | Après / sous les en-cours, pas à la place du haut de l’historique | OK |

Autres listes scrollables trouvées au passage (journal, profils, etc.) : même question — événement ? → chrono ; catalogue ? → alpha.

## Classement

- Priorité : **moyenne** / lisibilité à l’ouverture. Pas un bug de rotation.
- **Hors périmètre** (à l’époque) du trop-plein « vue » (depuis **clos**, [`BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`](BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md)), des raccourcis fav/ban, du flash ~1 s après ban/fav.
- Ne pas « corriger » le timer ni `plan_batch` dans ce chantier.

## Contexte code (lecture seule)

- Bannis UI : `src/ui_parametres/bannis.rs` — `ordre_bans`.
- Tri actuel : `src/folders.rs` `ordre_bans` — alpha insensible à la casse sur le chemin ; les tests figent cet ordre.
- Dossiers : `ordre_dossiers` + `FolderSort` dans `src/ui_central.rs`.
- Favoris UI : `src/ui_parametres/favoris.rs` — itère `state.favoris` tel quel.
- Session : `src/historique_session.rs` — `entrees[0]` = plus récent ; table `src/ui_bas/etendu.rs`.

Si on inverse les bannis : décider si `banned` en JSON est déjà « dernier push = plus récent » (alors **inverser l’affichage**, plus un tri alpha), ou s’il faut un horodatage. Ne pas inventer de dates en recette.

## Critères d'acceptation (validés 2026-09-09)

- Bannis : dernier banni visible **sans scroller** ; les anciens plus bas.
- Favoris : même convention.
- Historique : en-cours en tête ; le scroll descend vers le passé.
- Dossiers : toujours navigables par **nom** (pas un dump chrono).
- Debannir / retirer favori / ouvrir : toujours la **bonne** ligne (indices, pas un tri qui décale les actions).

## Implémentation

`src/folders.rs` (`ordre_bans`), `src/ui_parametres/favoris.rs`, `src/ui_bas/etendu.rs`. Convention : `docs/UI.md`.
