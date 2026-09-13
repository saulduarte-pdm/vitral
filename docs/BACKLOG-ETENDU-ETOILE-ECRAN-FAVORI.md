# Backlog — Étendu : étoile d’état devant Écran 1 / Écran 2

**Statut :** ouvert (constat, pas de patch).  
**Date d'observation :** 2026-09-12.  
**Périmètre :** **vue étendue** uniquement. Compacte **ne change pas**. Pas de patch tant que le chantier n’est pas ouvert.

## Observation utilisateur

En **étendu**, pour savoir si le fond **actuellement posé** sur un écran est déjà un favori, il faut lire la rangée d’actions (Bannir, **Ajouter aux favoris** / **Retirer des favoris**, timers). Ça marche, mais c’est trop d’étapes pour une info qui est **devant les yeux**.

Attendu : un **indicateur**, pas un second bouton. Devant le libellé de **chaque** écran (Écran 1, Écran 2, …) :

- le fond courant **est** un favori → l’**étoile** (même glyphe que l’action favori) est visible ;
- la rotation pose un non-favori → **plus d’étoile**.

Rejeté par l’utilisateur : une seule étoile en haut, à l’opposé du titre Vitral — ça ne dit pas **quel** écran.

Ce n’est **pas** le slot « Jouer les favoris » / profil virtuel Favoris ([`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md)). Ici : **ce fichier-là**, sur **cet écran-là**, est-il dans la liste favoris.

## Décision produit (à appliquer plus tard)

- Étoile **par écran**, collée au libellé (icône moniteur + numéro), **avant** le cluster Bannir / favori / seeks.
- Présence = état. Absence = pas favori. Pas d’étoile « éteinte » en permanence si ça recopie le bouton d’action.
- Le bouton d’action **Reste** (ajouter / retirer + tooltip). L’étoile du libellé **n’est pas cliquable** (sinon deux cibles pour la même bascule).
- Écran noir / pas de fond : pas d’étoile.

## Contexte code (ne pas patcher maintenant)

- Rangée étendue (et aussi compacte, **hors chantier**) : `src/ui_bas/prolonger.rs`. Libellé actuel : `label_slot` avec `Monitor {n} :` (~L89–95) — **aucun** glyphe favori.
- L’état existe déjà pour le bouton : `deja_favori` via `favoris::est_favori(&app.state.favoris, path)` du `current_batch` (~L161–163). Bouton Star doré si favori, contour sinon (~L177–204).
- Source de vérité : `crate::favoris::est_favori`, pas `config.favoris_actif`.
- Revue ouverte (`src/ui_bas/revue.rs`, `review_label` → « Écran N -- … ») : **hors de cette fiche** tant qu’on n’a pas le même constat sur la revue.

## Classement

- Priorité : **moyenne** / workflow « est-ce déjà un favori ? » sans décoder la rangée d’actions. L’utilisateur le classe comme information de session importante.
- **Hors** campagne ACP. **Hors** compacte (`M1` / puits : étoile d’action déjà là).
- Ne pas fusionner avec le libellé profil Favoris, le compteur vues Favoris, ni le tray.

## Critères d'acceptation (quand on le fera)

- Étendu, 2 écrans : favori posé sur l’écran 1 seulement → étoile devant **1**, pas devant **2**.
- Rotation : le fond de l’écran 1 n’est plus un favori → l’étoile devant **1** disparaît **sans** clic.
- Clic « Ajouter aux favoris » / « Retirer des favoris » : l’étoile du libellé suit au frame suivant.
- Compacte, tray, revue, `favoris_actif`, liste Paramètres Favoris : inchangés.
- Recette : `target\release\vitral.exe` recompilé de **ce** dépôt, pas un `vitral-nouveau.exe` ni un worktree `vitral-ui-*`.
