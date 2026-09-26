# Backlog — Disque externe éteint (dossiers et favoris)

**Statut :** **clos** (décision produit, **pas de patch**). Recette OK **2026-09-25**, confirmée **2026-09-26**.  
**Date d'observation :** 2026-09-24. **Clôture :** 2026-09-25.

## Résolution

Comportement actuel **accepté** tel quel : pas de message « disque absent », pas de purge des favoris / historique quand la racine USB est momentanément inaccessible.

- Disque éteint + images **internes** encore disponibles → rotation sur les internes uniquement, **silence** (pas d’erreur technique).
- Plus aucune image accessible → statut dossier vide / aucune image, rotation arrêtée, **pas de crash**.
- Disque rallumé + **Rafraîchir** → dossiers et favoris reviennent ; latence du vieux disque acceptée.

## Attendu produit (retenu)

Vitral ne plante pas. Le dossier et les favoris qui pointent vers ce disque restent en config.

Les favoris et l’historique (vues, bans, illisibles) de ce disque **restent** pour le prochain allumage. On ne les purge pas parce que la racine est momentanément absente.

## Déjà en code (confirmé à l’écran)

- `scan_folders` ignore un dossier illisible ou inexistant et continue les autres (`src/scanner.rs`, test `scan_ignore_dossier_illisible`).
- Playlist vide → statut `NoImages`, libellé « Aucune image. Clique sur Rafraîchir. » (`TrKey::StatutAucuneImage`).
- Purge : une racine absente (disque débranché) **ne retire pas** bans, vues ni illisibles (`folders::chemins_a_purger`, commentaire dans `refresh::calculer_avec`).

Pas de ligne de statut « ce disque est absent ». Le silence suffit.

## Recette (archive)

1. Dossiers internes + USB, favoris sur le disque — disque allumé : rotation OK.
2. Disque éteint, relancer ou Rafraîchir : pas de plantage, internes seuls — silence OK.
3. Plus rien en interne, disque éteint : erreur dossier vide, pas de plantage.
4. Rallumer, Rafraîchir : latence puis retour normal dossiers + favoris.

## Relance

Seulement si un plantage, une purge intempestive des favoris, ou un besoin produit d’avertir explicitement (« disque X absent »). Alors : nouvelle fiche, pas rouvrir ce chantier sans décision.
