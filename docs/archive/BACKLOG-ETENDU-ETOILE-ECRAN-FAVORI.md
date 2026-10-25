# Backlog — Tray : étoile d’état devant Écran 1 / Écran 2

**Statut :** **fait** (2026-09-14, PR [#14](https://github.com/saulduarte-pdm/vitral/pull/14), recette OK).  
**Date d'observation :** 2026-09-12 ; **périmètre corrigé** 2026-09-14.

## Correction

La fiche d’origine visait la **vue étendue** de la fenêtre. C’était un malentendu : l’étoile d’action y est **déjà** allumée quand le fond courant est un favori (idem compacte `M1` / `M2`). Rien à ajouter dans la fenêtre.

Le besoin réel est le **menu tray** : il faut ouvrir le sous-menu Écran N pour lire « Ajouter / Retirer des favoris ». Indicateur, pas un second bouton.

## Décision produit

- Devant **Écran 1** / **Écran 2** (titre du sous-menu Win32) : étoile Unicode `★` (U+2605) seulement si le fond courant de **cet** écran est un favori.
- Source : `EtatEcran.deja_favori` (`favoris::est_favori`), pas `config.favoris_actif`.
- Écran noir (`nom` vide) : pas d’étoile. Le titre n’est pas cliquable (sous-menu).
- Rejeté : une seule étoile à côté du titre Vitral.
- Hors périmètre : compacte, vue étendue fenêtre, revue, mode « Jouer les favoris », ACP, PR #13.

## Critères d'acceptation

- 2 écrans, favori seulement sur 1 → `★ Écran 1`, `Écran 2`.
- Rotation vers un non-favori → l’étoile disparaît sans clic (le menu se reconstruit via `set_ecrans`).
- Ajouter / Retirer des favoris → l’étoile du titre suit au prochain rafraîchissement.
- Écran noir : pas d’étoile.

## Relance

Ne pas rouvrir : l’étoile tray devant Écran N est dans `main`.
