# Backlog — Veille d'écran : Vitral est l'écran de veille, images d'amorce

**Statut :** **recette Windows OK** (2026-10-04, `feat/veille-ecran-phase1`, commit `59cc342`). Phases 1 et 2 : plein écran, aperçu, gel, STOP. PR [#35](https://github.com/saulduarte-pdm/vitral/pull/35) fusionnée le 2026-10-04 (merge `177dc37`).  
**Plan :** [`superpowers/plans/2026-10-02-veille-ecran.md`](../superpowers/plans/2026-10-02-veille-ecran.md).  
**Date d'observation :** 2026-09-24. Précision 2026-09-24 : ce n'est pas un produit supplémentaire. Cadrage 2026-10-02. Code 2026-10-03.  
**Périmètre :** Vitral s'affiche comme écran de veille Windows, avec les images d'amorce. L'utilisateur l'active par une case dans les paramètres Vitral.

## Observation utilisateur

Beaucoup de gens, surtout sur **portable**, laissent l'écran passer en veille. Vitral pose déjà les fonds en usage normal. Depuis le 2026-10-03, la veille Windows peut montrer l'amorce.

Pendant cette veille, afficher les images **déjà préparées pour le prochain démarrage** (le bloc « Prochain démarrage », amorce), une par écran.

## Classement

- Priorité d'origine : **basse** / même produit. Pas un produit à part.
- Besoin cadré le 2026-10-02. Branche `feat/veille-ecran-phase1` ouverte ensuite ; le code des deux phases est dans `src/screensaver/`.
- **Hors** pause sélective plein écran (déjà là : une app plein écran met la rotation en pause).
- **Hors** réécriture du STOP. Le STOP reste la couverture noire réversible. S'il est en cours, la veille ne s'installe pas.
- L'amorce affichée à l'arrêt est **livrée** ([`BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md`](BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md)). Cette fiche ne la réouvre pas : la veille **réutilise** ces chemins.

## Décisions (2026-10-02)

- Vitral **est** l'écran de veille Windows. L'écran reste allumé et montre les images jusqu'au mouvement. Ce n'est pas seulement une préparation du fond pour le réveil.
- Une case dans les paramètres Vitral (bande système, à côté de « Lancer au démarrage ») active l'image de veille. Décochée par défaut. Cochée, Vitral se désigne comme écran de veille Windows. Décochée, il se retire seulement s'il est l'écran de veille actuel. Pas d'inscription silencieuse à l'installation.
- Le délai, la sortie (souris, clavier) et la case « Au réveil, demander l'ouverture de session » restent ceux de Windows.
- Pas de réglage Vitral dans le panneau de veille Windows : le contenu est fixé, le délai est celui de Windows. La case est dans Vitral.
- Ce qui s'affiche est **toujours l'amorce** : une image par écran, celles du prochain démarrage. Pas un tirage nouveau, pas le média déjà à l'écran.
- L'amorce s'affiche même si Vitral est fermé. Si une instance tourne, la vidéo en cours se met en pause et la minuterie gèle. Au mouvement : même vidéo, même position, temps restant identique. L'amorce n'est qu'un cache, elle n'est pas consommée.
- S'il n'y a **aucune** image utilisable, la veille se ferme tout de suite. Le bureau reste tel quel.
- Si l'amorce ne couvre pas tous les écrans, ceux qui ont une image la montrent. Les autres restent noirs et couverts jusqu'au mouvement.
- Si le STOP est en cours, la veille ne s'installe pas. L'écran reste noir.

## Code (2026-10-03)

- Amorce : `state::State::amorce`, calcul `src/amorce.rs`, affichage à l'arrêt `src/ui_bas/amorce_ui.rs`. Images seulement. `lot_utilisable` associe les chemins encore là aux écrans et s'arrête quand il n'y a plus d'image : un lot plus court que la liste d'écrans est déjà valide.
- Veille : `src/screensaver/` (`session::run`, registre `HKCU\Control Panel\Desktop`, peinture GDI+ dans `paint.rs`). La case est `Case::EcranDeVeille` dans `src/ui_parametres/systeme.rs`. Le `.scr` est une copie du binaire, produite par `tools/rustc_wrapper_bin.rs`.
- Instance ouverte : pipe `\\.\pipe\vitral-veille-v1` (`host.rs`). STOP refuse le cache ; sinon gel puis reprise (`signal.rs`). La veille lit `state.json` sans l'écrire (`read_state.rs`).
