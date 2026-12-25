# Backlog — Interface Moderne v2

**Statut :** **codé le 2026-12-24, recette Windows à faire.** Restent le P4 et les vignettes, non commencés.  
**Spec :** [`specs/2026-10-02-interface-moderne-v2.md`](../specs/2026-10-02-interface-moderne-v2.md)  
**Origine :** audit du 2026-09-24. Direction : principes de Dieter Rams et énergie d’un instrument compact, identité propre à Vitral, sans copie de marque.

## État au 2026-12-24

| Lot | État |
|--------|--------|
| Bascule Legacy / Moderne (jalon C) | Codé, testé |
| Choisir puis poser (jalon P) | Codé, testé ; décisions dans la spec |
| Suivant par écran | Codé dans Moderne ; ni tray, ni raccourci, ni pipe local |
| Dessin compact 512 et étendu, clair et sombre | Codé ; à voir sur Windows |
| Recette | À faire : [`RECETTE.md`](../RECETTE.md), section Interface Moderne |
| P4, dossier assigné à un écran | Pas commencé, modèle à trancher |
| Vignettes | Écartées : contraires à « aucune image en RAM » |

Moderne ne devient le défaut d’une installation neuve qu’après la recette et une décision explicite.

La suite de cette fiche décrit l’état d’avant ce lot.

## Deux portes

- **Réflexion** — fermer les trois blocages du jalon P (état après échec, Précédent qui tue une vidéo sans historique, retenue calculable), plus le cas « fichier hors profil ». Ensuite le suivant par écran, ensuite le P4. Aucun de ces trois n’est signé pour le codage.
- **Implémentation** — rejouer le jalon C (bascule Legacy / Moderne) depuis le stash `wip coquille avant recette pause`, sur une branche partie du `main` courant. Les deux coquilles dessinent encore la régie actuelle.

Moderne ne devient le défaut d’une installation neuve que lorsque le jalon P est signé.

## Déjà tranché

- Moderne et Legacy sont deux interfaces sur le même moteur. Ce n’est ni un thème, ni le compact/étendu, ni une version.
- Legacy ne change pas de comportement.
- `--legacy` / `--moderne` sont un forçage de session : ils n’écrivent pas. Le choix durable passe par Paramètres ou le tray.
- « Choisir ce fichier pour cet écran » n’est pas « Suivant cet écran ». Les deux, plus le dossier assigné à un écran, sont prévus pour la V2.

## Code en réserve

Stash `wip coquille avant recette pause` (2026-09-24, base `df44db5`). `main` a avancé depuis : ne pas faire `stash pop` sur la branche courante. Détail des fichiers, des tests et de la recette encore due : la spec, section jalon C.

## Relance

Ouvrir la spec. Choisir une porte. Ne pas mélanger un correctif du moteur de pose avec la coquille.
