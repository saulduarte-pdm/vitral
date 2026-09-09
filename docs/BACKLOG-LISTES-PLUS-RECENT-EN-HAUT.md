# Backlog — Listes : plus récent en haut (sauf dossiers)

**Statut :** livré (affichage). Recette manuelle 2 écrans encore utile (en-cours en tête vs trop-plein « vue » : autre fiche).  
**Date d'observation :** 2026-09-08.  
**Périmètre :** affichage livré ; recette manuelle restante (2 écrans, en-cours en tête). Constat + règle produit.  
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

Le trop-plein de lignes « vue » entre deux « en cours » est **une autre fiche** : [`BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`](BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md). Ne pas fusionner : ici on vérifie l’**ordre** (récent → ancien) ; là-bas, le **nombre** de vues et le second « en cours » qui tombe en bas.

## Surfaces à recetter (checklist)

Ouvrir chaque liste, noter ce qui est en **première ligne visible** sans scroller.

| Surface | Attendu | Soupçon actuel |
|---|---|---|
| Paramètres → **Bannis** | Dernier ban en haut | `ordre_bans` trie **alphabétique** (`folders.rs`) |
| Paramètres → **Favoris** | Dernier favori en haut | Ordre du `Vec` d’insertion, pas un tri chrono explicite |
| Table session **TOUT** | En-cours en tête, puis plus récent → plus ancien | `pousser` insère déjà en tête ; recette vs fiche vues/en-cours |
| Table session **BANNIS** / **FAVORIS** | Même règle chrono que l’onglet Paramètres correspondant | À vérifier (filtre sur le journal, pas `ordre_bans`) |
| Paramètres → **Dossiers** | Alpha (Nom) si c’est le tri choisi | Exception volontaire |
| Bloc **Prochain démarrage** / amorce | Après / sous les en-cours, pas à la place du haut de l’historique | OK si « derrière » |

Autres listes scrollables trouvées au passage (journal, profils, etc.) : même question — événement ? → chrono ; catalogue ? → alpha.

## Classement

- Priorité : **moyenne** / lisibilité à l’ouverture. Pas un bug de rotation.
- **Hors périmètre** du trop-plein « vue » ([`BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`](BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md)), des raccourcis fav/ban, du flash ~1 s après ban/fav.
- Ne pas « corriger » le timer ni `plan_batch` dans ce chantier.

## Contexte code (lecture seule)

- Bannis UI : `src/ui_parametres/bannis.rs` — `ordre_bans`.
- Tri actuel : `src/folders.rs` `ordre_bans` — alpha insensible à la casse sur le chemin ; les tests figent cet ordre.
- Dossiers : `ordre_dossiers` + `FolderSort` dans `src/ui_central.rs`.
- Favoris UI : `src/ui_parametres/favoris.rs` — itère `state.favoris` tel quel.
- Session : `src/historique_session.rs` — `entrees[0]` = plus récent ; table `src/ui_bas/etendu.rs`.

Si on inverse les bannis : décider si `banned` en JSON est déjà « dernier push = plus récent » (alors **inverser l’affichage**, plus un tri alpha), ou s’il faut un horodatage. Ne pas inventer de dates en recette.

## À faire ultérieurement

1. Recette seule : ouvrir Bannis après un ban frais → première ligne = ce fichier. Sinon, noter l’ordre (alpha vs chrono).
2. Même geste Favoris, table TOUT / BANNIS / FAVORIS, dossiers (alpha).
3. Patch **affichage** seulement si un écart est confirmé. Garder les indices réels pour Debannir / Retirer (`ordre_bans` existe pour ça).
4. Recette 2 écrans : deux « en cours » en haut ; amorce derrière.

## Critère d'acceptation (futur)

- Bannis : dernier banni visible **sans scroller** ; les anciens plus bas.
- Favoris : même convention.
- Historique : en-cours en tête ; le scroll descend vers le passé.
- Dossiers : toujours navigables par **nom** (pas un dump chrono).
- Debannir / retirer favori / ouvrir : toujours la **bonne** ligne (indices, pas un tri qui décale les actions).

## Relance

Quand ce backlog passe en chantier : `src/ui_parametres/bannis.rs`, `src/folders.rs` (`ordre_bans`), `src/ui_parametres/favoris.rs`, table `etendu.rs`. Recette d’abord. Relire `docs/UI.md` (table session + Paramètres).
