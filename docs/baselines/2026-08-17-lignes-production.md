# Etat des lieux des lignes de production (2026-08-17)

> Reference du plafond de 800 lignes pose par `docs/PLAN.md` ("Plafond de 800
> lignes, dette figee"). Mesure avant toute autre tranche du chantier, via
> `tools/count_lignes_production.ps1`, reproductible : `pwsh -File
> tools/count_lignes_production.ps1` depuis la racine du depot.

## Methode

Le plafond porte sur le code de production, a l'exclusion de ce qui suit
`#[cfg(test)]`. Le script exclut chaque item (fonction, module) portant cet
attribut, ou qu'il se trouve dans le fichier - plusieurs fichiers du depot
(`rotation.rs`, `app_media.rs`, `tray.rs`) entrelacent du code de production
et des blocs de tests tout au long du fichier, pas seulement en fin de
fichier ; une simple coupe "a partir du premier `#[cfg(test)]`" aurait
sous-compte la production de ces fichiers-la.

Verification manuelle du script sur le cas le plus difficile
(`src/rotation.rs`, 10 blocs `#[cfg(test)]` repartis sur 835 lignes) :
production mesuree 273 lignes, recoupee ligne a ligne avec les bornes des dix
blocs - exact.

## Points chauds identifies par le plan

| Fichier | Lignes totales | Lignes de test exclues | **Lignes de production** | Chiffre du plan (etat des lieux a la redaction) | Ecart |
|---|---:|---:|---:|---:|---:|
| `src/tray.rs` | 2277 | 594 | **1683** | 1679 | +4 |
| `src/app_media.rs` | 1727 | 328 | **1399** | 1394 | +5 |
| `src/app_update.rs` | 1086 | 64 | **1022** | 1022 | 0 |
| `src/main.rs` | 1023 | 19 | **1004** | 1005 | -1 |

Les chiffres du plan avaient ete etablis a quelques lignes pres (ecarts de -1
a +5) ; les valeurs ci-dessus, produites par un outil reproductible et
versionne, deviennent la reference de suivi pour les tranches suivantes.
`docs/PLAN.md` n'est pas modifie par cette tranche : les quatre fichiers
restent au-dessus du plafond de 800 lignes et suivent le decoupage prevu par
le plan (Phases 14, 16, 18, 19).

Aucun autre fichier du depot ne depasse 800 lignes. Les plus proches du seuil
sont `src/ui_bas.rs` (784) et `src/ui_parametres.rs` (719) : conformes, sans
module de test (`0` ligne exclue), a surveiller lors des tranches de
destylisation (Phases 4 et 9) sous la regle de dette figee.

## Decompte complet (44 fichiers, tri decroissant sur lignes de production)

```
Fichier                    LignesTotal  LignesTest(exclues)  LignesProduction
-----------------------------------------------------------------------------
src/tray.rs                       2277                 594              1683
src/app_media.rs                  1727                 328              1399
src/app_update.rs                 1086                  64              1022
src/main.rs                       1023                  19              1004
src/ui_bas.rs                      784                   0               784
src/ui_parametres.rs               719                   0               719
src/video.rs                      1058                 444               614
src/ds/widgets.rs                  665                  93               572
src/ui_central.rs                  556                   0               556
src/workerw.rs                     632                 140               492
src/i18n/mod.rs                    608                 167               441
src/ui.rs                          341                   0               341
src/window.rs                      614                 285               329
src/extinction.rs                  371                  55               316
src/rotation.rs                    835                 562               273
src/refresh.rs                     603                 344               259
src/ds/tokens.rs                   255                   2               253
src/hotkeys.rs                     284                  48               236
src/profil.rs                      572                 344               228
src/config.rs                     1171                 958               213
src/scanner.rs                     577                 385               192
src/i18n/es.rs                     173                   0               173
src/i18n/pt.rs                     173                   0               173
src/i18n/fr.rs                     173                   0               173
src/i18n/en.rs                     172                   0               172
src/i18n/hi.rs                     172                   0               172
src/wallpaper.rs                   188                  19               169
src/i18n/zh.rs                     167                   0               167
src/historique.rs                  511                 345               166
src/instance.rs                    153                   0               153
src/favoris.rs                     410                 265               145
src/paths.rs                       316                 173               143
src/ds/icons.rs                    217                  79               138
src/diag.rs                        234                 106               128
src/startup.rs                     114                   0               114
src/plein_ecran.rs                 257                 151               106
src/mpv_integrite.rs               204                 100               104
src/shellops.rs                    139                  35               104
src/folders.rs                     288                 192                96
src/amorce.rs                      250                 160                90
src/sonde_plein_ecran.rs            80                   0                80
src/state.rs                       512                 444                68
src/ds/layouts.rs                   25                   0                25
src/ds/mod.rs                       17                   0                17
-----------------------------------------------------------------------------
TOTAL                             21703                6901             14802
```

`src/config.rs` et `src/state.rs` incluent deja les tests de compatibilite
persistee ajoutes par cette meme tranche (Phase 1) : leurs lignes de
production (213 et 68) sont inchangees par cet ajout, seul le compte de
lignes de test augmente - conforme a la regle de dette figee, qui ne porte
que sur la production.

## Regle de dette figee (rappel)

Tout fichier de production deja au-dessus de 800 lignes, touche par une
phase, doit finir cette phase avec un nombre de lignes de production
inferieur ou egal a celui consigne ici a son entree dans la phase. Cette
mesure sert de point zero pour appliquer cette regle a partir de la Phase 2.
