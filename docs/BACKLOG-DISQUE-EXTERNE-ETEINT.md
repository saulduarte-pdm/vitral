# Backlog — Disque externe éteint (dossiers et favoris)

**Statut :** **clos** (2026-09-25). Recette bonne. Pas de code : le silence quand le disque est éteint et qu’il reste des images internes est accepté.  
**Date d'observation :** 2026-09-24. Recette close 2026-09-25.  
**Périmètre :** un disque USB déjà ajouté dans les dossiers, avec des images et des favoris dessus. Le disque est lent (vieux disque), le ralentissement quand il est allumé est accepté. Le sujet est **le disque éteint**.

## Attendu produit

Vitral ne plante pas. Le dossier et les favoris qui pointent vers ce disque restent en config.

- Le disque est absent, d’autres sources internes ont encore des images : on continue avec celles-là. **Décision recette :** pas de message dédié. L’absence reste silencieuse.
- Plus aucune image accessible (interne compris, ou favoris qui ne pointent que vers le disque éteint) : message dossier vide / aucune image. Pas une erreur technique, pas un crash. **Vu.**

Les favoris et l’historique (vues, bans, illisibles) de ce disque **restent** pour le prochain allumage. On ne les purge pas parce que la racine est momentanément absente.

## Recette

1. Dossiers internes + dossier sur le disque USB, favoris sur des images du disque. Disque allumé : la rotation les prend. **Fait (2026-09-25).**
2. Éteindre le disque, relancer ou Rafraîchir. **Fait.**
3. Pas de plantage, les dossiers internes tournent. **Fait : aucune erreur, seules les images internes tournent.** Silence accepté.
4. Plus rien en interne, disque éteint : **fait — erreur dossier vide.** Rotation arrêtée, pas de plantage.
5. Rallumer le disque, Rafraîchir : **fait.** Le disque est lent, il faut attendre la latence, puis ça fonctionne. Dossiers et favoris reviennent. Aucun comportement non désiré.

## Déjà en code (confirmé à l’écran le 2026-09-25)

- `scan_folders` ignore un dossier illisible ou inexistant et continue les autres (`src/scanner.rs`, test `scan_ignore_dossier_illisible`).
- Playlist vide → statut `NoImages`, libellé « Aucune image. Clique sur Rafraîchir. » (`TrKey::StatutAucuneImage`).
- Purge : une racine absente (disque débranché) **ne retire pas** bans, vues ni illisibles (`folders::chemins_a_purger`, commentaire dans `refresh::calculer_avec`).

Pas de ligne de statut « ce disque est absent ». Le silence suffit. La latence au rallumage est celle du disque, déjà acceptée.
