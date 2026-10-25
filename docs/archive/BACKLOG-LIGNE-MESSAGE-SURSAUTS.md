# Backlog — Sursauts de la vue compacte (ligne message trop brève)

**Statut :** **fait**.  
**Date d'observation :** 2026-09-07.  
**Date de clôture :** 2026-09-09.  

**Complément 2026-09-14 :** le saut de hauteur compacte restant (AFFICHER / épuisement = rangée sous la bande) est clos par overlay dans la bande statut. Spec : [`superpowers/specs/2026-09-14-compact-overlay-bande-statut-design.md`](../superpowers/specs/2026-09-14-compact-overlay-bande-statut-design.md). Toujours pas de hauteur morte ni de `COMPACT_W` figé.

**Périmètre (à l'ouverture) :** *ne pas coder tant que le chantier n'est pas ouvert.* Cette fiche conserve le constat et la règle produit.  
**Vue :** **surtout compacte** (hauteur au contenu). L’étendu occupe la zone de travail : pas le même sursaut de fenêtre, mais la même ligne s’affiche encore.

## Résolution

`ligne_message` n’affiche plus que le résultat d’un geste ou une panne. Scan, recyclage, « N images à voir », « N écrans détectés », « seules des vidéos », « dernières images » et « fond appliqué » passent par `Statut::journaliser`. Hold TTL : un AFFICHER non-Erreur n’est pas écrasé par un `poser` de routine (tout-retirer / reset cycle). Favori : `App::basculer_favori` (écran, tray, table étendue, Paramètres). Une `Erreur` perce `cycle_epuise` jusqu’à expiration du TTL. Pas de hauteur morte ni de `COMPACT_W` figé. Contrat dans [`UI.md`](../UI.md) (compact : overlay dans la bande ; étendu : rangée sous la bande).

## Observation utilisateur

En **vue compacte**, des messages apparaissent sous la bande statut puis **disparaissent trop vite pour être lus**. Chaque apparition / disparition **fait sauter** la fenêtre (hauteur qui suit le contenu).

Attendu :

- **N’afficher** un message que s’il est le **résultat d’une action utilisateur** (ban, favori, précédent vide, cycle réinitialisé, profil, démarrage auto, etc.) **ou** une **panne** (erreur de pose, sauvegarde, corbeille, mpv, stock vraiment en échec).
- **Sinon** : ne rien dessiner. Stocker dans le **journal** (bande HISTORIQUE) et, pour une panne, dans `diagnostic.log` comme aujourd’hui.

## Classement

- Priorité : **moyenne** / confort compact (layout, pas un bug de rotation).
- **Hors périmètre** du sprint cinq-entrées, de l’alignement bande statut ([`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](BACKLOG-BANDE-STATUT-ALIGNEMENT.md)), des séparateurs ` · ` ([`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](BACKLOG-BANDE-STATUT-SEPARATEURS.md)), du flash image après ban/fav ([`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md)).
- Ne pas fusionner : ici c’est `ligne_message` + auto-size compact, pas la ponctuation ni le centrage de la bande.
- Ne pas « compenser » en figeant `COMPACT_W`, un padding, ou une hauteur morte sous la bande statut.

## Contexte code (lecture seule)

- Widget : `src/ui_bas/mod.rs` — `ligne_message`. Hauteur **0** si rien de vivant ; sinon `SPACING_XS` + `ligne_statut`. Compact : `src/ui_bas/compact.rs` `poser` (juste sous `bande_statut`). Étendu : `etendu.rs` `poser_central`.
- TTL : `src/app_interface.rs` — Info 3 s, avertissement 5 s, erreur 8 s. Un message **remplace** le précédent. `visible_a` → `None` = plus de ligne.
- Compact **auto-size** : `src/app_update/mise_en_page.rs` — `compact_h` suit `central_used_h`. Une ligne qui apparaît / part redimensionne la fenêtre (sursaut). L’étendu a une hauteur de zone de travail, constante.
- Déjà dans le bon sens : `statut_lot_applique` (`src/app_media/lot.rs`) **n’affiche plus** « Fonds appliqués » : `diag::log` + `None`. `Statut::journaliser` existe pour les événements **sans** ligne de statut (intégrité mpv).
- Encore affichés en **Info** hors geste (exemples) : « N images à voir » à chaque `appliquer_refresh` (`src/main.rs`), « N écrans détectés » au constructeur, recyclage (`StatutImagesRecyclees`) pendant la rotation, scan / bootstrap.
- Flash déjà documenté (même famille) : `action_tout_retirer` / `action_reset_cycle` (`src/ui.rs`) — le statut métier est **écrasé** par le scan asynchrone « quelques dizaines de ms plus tard ». Commentaire actuel : *voulu, pas de contournement*. À revoir avec cette règle (un résultat d’action doit **rester lisible**).

## À faire ultérieurement

1. Trancher chaque `status.poser` : **afficher** (action user ou panne) vs **`journaliser` seulement**. Inventaire au chantier, pas au jugé maintenant.
2. Rotation / scan / recyclage / « N images à voir » / « N écrans détectés » : journal seuls, **pas** de `ligne_message`.
3. Garder l’affichage pour les pannes (`NiveauStatut::Erreur`, et les avertissements d’échec réel : stock épuisé, aucun favori, mpv, corbeille) et pour le retour d’un geste (ban, débannir, précédent vide, reset cycle, profil, démarrage auto).
4. Recette **compacte** : rotation qui tourne **sans** saut de hauteur ; un ban / une panne **se lit** ; étendu inchangé hors la même règle d’affichage.

## Critère d'acceptation

- Vue compacte en lecture : **pas de sursaut** dû à un message de routine (lot, scan, recyclage).
- Un message à l’écran = action user **ou** panne, et il reste assez longtemps pour être lu (plus de flash écrasé par le scan si c’est un résultat d’action).
- Le reste est dans le JOURNAL (et `diagnostic.log` pour les erreurs).
- Bande statut, transport, puits, tray, étendu : sans régression.

## Relance

Quand ce backlog passe en chantier : `ligne_message`, `Statut::poser` vs `journaliser`, appelants (`lot.rs`, `main.rs` `appliquer_refresh`, `ui.rs`, `actions.rs`, bootstrap). Relire `docs/UI.md` (bande statut / ligne message). Ne pas ouvrir `compact.rs` pour « réserver une hauteur » sans décision produit.
