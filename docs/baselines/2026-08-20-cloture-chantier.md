# Cloture du chantier de remise en ordre (2026-08-20)

> Livrable de la Phase 19 de `docs/PLAN.md` : verification sur pieces des
> quatorze criteres de succes de `docs/PRD.md` contre l'etat livre, et
> consignation du resultat. Etat verifie : branche `feat/design-parametres`,
> 64 commits depuis `30720fd` (commit de cadrage du chantier).

## Racine sous le plafond

La racine n'est pas passee sous 800 lignes par le seul effet de l'eclatement de
l'etat : apres les Phases 10 a 17, `src/main.rs` restait a 809 lignes de
production, soit 9 de trop. Comme le prevoyait le plan ("si l'eclatement n'a pas
suffi, cette tranche decoupe la racine, elle ne la degonfle pas"), la tranche a
decoupe.

Bloc deplace : les methodes de bascule de la source active
(`basculer_profil`, `basculer_favoris`, `changer_source_historique`), de
`src/main.rs` vers `src/app_profils.rs`, dans un bloc `impl App` place a cote de
l'etat du meme domaine. Aucune signature publique, aucun ordre d'appel et aucun
comportement ne change ; `App::persist` passe de prive a `pub(crate)` parce que
le code deplace l'appelle depuis un autre module.

| Fichier | Avant | Apres |
|---|---:|---:|
| `src/main.rs` | 809 | 703 |
| `src/app_profils.rs` | 38 | 155 |

Mesure par `tools/count_lignes_production.ps1`, le meme outil que la reference
du 2026-08-17.

## Verification des quatorze criteres

| # | Critere | Resultat |
|---|---|---|
| 1 | Suite de tests verte | **Satisfait** |
| 2 | Plus de champ de domaine a plat dans l'etat central | **Satisfait** |
| 3 | Decompte des fonctionnalites documentees identique | **Satisfait** |
| 4 | Config, etat et profils 0.15.1 charges sans perte | **Satisfait** |
| 5 | Aucune couleur litterale dans les ecrans ni le menu tray | **Satisfait** |
| 6 | Orange seulement a Demarrer et Arreter | **Non satisfait a la redaction** (voir erratum du 2026-08-20) |
| 7 | Corps et boutons a 14, titres a 18, sur tous les ecrans | **Non satisfait** |
| 8 | Bahnschrift sur le seul mot Vitral | **Non satisfait** |
| 9 | Rayon unique de 8, aucune pilule | **Non satisfait** |
| 10 | Au plus une icone principale et trois secondaires par ecran | **Satisfait** |
| 11 | Memes commandes, meme ordre, meme ecran qu'en 0.15.1 | **Satisfait** |
| 12 | Tout fichier a au plus 800 lignes de production | **Satisfait** |
| 13 | Empreinte au repos dans l'epaisseur du trait | **Non verifie** |
| 14 | Aucun texte tronque ni chevauchement dans les six langues | **Non verifie** |

### Pieces a l'appui des criteres satisfaits

- **1.** `cargo test` : 570 passes, 0 echec, 0 ignore.
- **2.** `struct App` (`src/main.rs`) ne porte plus que la racine persistee
  (`config`, `config_path`, `state`, `state_path`) et les six blocs de domaine
  (`historique_state`, `review_state`, `profils_state`, `rotation`, `media`,
  `interface`). Les 73 champs plats de depart ont tous ete rattaches.
- **3.** `README.md` et `CHANGELOG.md` sont strictement inchanges depuis le
  commit de cadrage `30720fd` (`git diff 30720fd..HEAD` vide sur ces deux
  fichiers) : aucune entree de fonctionnalite n'a ete retiree.
- **4.** Les six fixtures de `fixtures/persistance-0.15.1/` (trois generations
  de `config.json`, trois de `state.json`) sont chargees par les tests de
  `src/config.rs` et `src/state.rs`, verts dans la suite ci-dessus.
- **5.** Aucun litteral de couleur hors de `src/ds/`. Les seules occurrences de
  `from_rgb`/`from_rgba` restantes sont les bitmaps d'icones du tray
  (`src/tray/icones.rs`) et les `ColorImage` de `src/ui.rs`, qui sont des
  images, pas des couleurs d'ecran.
- **6.** ~~L'orange passe exclusivement par les jetons `PRIMARY` et derives, dont
  la seule consommation hors du systeme de design est l'action Demarrer /
  Arreter.~~ **Conclusion erronee, voir l'erratum ci-dessous.**
- **10, 11.** Etablis et coches par les Phases 8 et 9, non redemontres ici.
- **12.** Fichier le plus lourd du depot : `src/ui_parametres.rs`, 766 lignes de
  production. Aucun fichier au-dessus de 800.

### Erratum du 2026-08-20 - critere 6

**Ancienne conclusion, erronee.** Le critere 6 ("L'orange n'apparait qu'aux
emplacements Demarrer et Arreter") avait ete marque **Satisfait** dans la
premiere redaction de ce document, au motif que la seule consommation de
`PRIMARY` hors du systeme de design etait Demarrer / Arreter.

**Cause exacte.** L'inspection ecran par ecran menee lors du scoping de reprise
a montre que `PRIMARY` atteignait les ecrans par DEUX chemins, pas un :

- `ds::widgets::button_primary_full` -> `src/ui_bas.rs:36`, le bouton
  Demarrer / Arreter : emploi legitime ;
- `ds::widgets::button_primary_sized` (`.fill(PRIMARY)`) -> `src/ui_central.rs`,
  le bouton "Ajouter un dossier" : emploi illegitime, non releve a la premiere
  lecture.

La verification initiale s'etait arretee au constat qu'aucune couleur litterale
ne subsistait hors de `src/ds/` (critere 5) sans remonter la chaine des
appelants de chaque widget peint en `PRIMARY`.

**Ecran touche.** Zone centrale, vue etendue, toolbar 2x2 ligne 1 : le bouton
"Ajouter un dossier" (glyphe `FolderPlus` + libelle, texte blanc) etait rendu en
orange de marque `#FD723B`, a cote de "Rafraichir" en bouton neutre.

**Correctif.** `src/ui_central.rs` appelle desormais `button_utility_sized`
(`.fill(ACCENT)`, violet `#AE72F8`) au lieu de `button_primary_sized`, sans
changer les dimensions, le texte, l'icone, l'action ni la position du bouton.
`button_primary_sized` est conserve et marque `#[allow(dead_code)]` comme ses
voisins : le PRD exclut la chasse au code mort de son perimetre. L'orange est
desormais strictement reserve a Demarrer / Arreter, conformement a la regle des
deux couleurs.

**Date de l'erratum.** 2026-08-20, lot G de la reprise design.

### Ecarts constates

Les criteres 7, 8 et 9 portent sur des conversions typographiques et de rayon
que les Phases 2 a 9 devaient mener ecran par ecran. Le releve montre qu'elles
ne sont pas allees jusqu'au bout. Ce ne sont pas des regressions de la Phase 19 :
ce sont des restes non convertis, consignes ici parce que la cloture les a mis
au jour.

**Critere 7 — echelle typographique.** Des tailles hors des trois valeurs
autorisees (14, 14, 18) sont encore consommees par les ecrans :

- `TEXT_SMALL` (13) : `src/ui_bas.rs:569`, `570`, `578`, `585`.
- `STAT_TEXT_SIZE` (16) : `src/ui.rs:326`, `340` ; `src/ui_bas.rs:553`, `626`.
- `TEXT_BTN_FULL` (22) : `src/ds/widgets.rs:309`.
- `TEXT_BODY` (18) employe en corps de texte : `src/ds/widgets.rs:247`.

`docs/DESIGN.md` (zone "Bas de fenetre") annoncait deja cette conversion comme
restant a faire ; elle n'a pas ete executee.

**Critere 8 — Bahnschrift.** `docs/DESIGN.md` reserve la famille d'accent au
"seul mot Vitral". Elle est aussi appliquee aux libelles de colonne via
`accent_font` dans `src/ds/widgets.rs:32` (`label_slot`), consomme par
`src/ui_bas.rs:429` et `src/ui_parametres.rs:103` (libelles "Ecran N" et
"Theme"). L'emploi legitime est `src/ui_central.rs:121` (le titre Vitral).

**Critere 9 — rayon unique.** `RADIUS_LG` (12) existe toujours et reste
consomme par sept appels de `src/ds/widgets.rs` (lignes 270, 288, 298, 314,
325, 433, 448) et par `src/ui_central.rs:69`. Les deux formes en pilule
identifiees a l'audit du 2026-08-17 ont bien ete traitees (le commentaire de
`src/ui_bas.rs:598` en atteste), mais le second rayon subsiste.

### Criteres non verifies

**Critere 13 — empreinte au repos.** Le protocole de
`docs/baselines/2026-08-17-empreinte-au-repos.md` impose une fenetre de mesure
de dix minutes et une session PowerShell elevee (xperf et `powercfg /energy`
l'exigent). La mesure n'a pas ete lancee dans cette tranche. A executer :
`pwsh -File tools/bench_idle.ps1` en session administrateur, puis comparer a la
reference du 2026-08-17.

**Critere 14 — six langues.** Verification visuelle, non automatisable en
l'etat : l'application doit etre lancee et parcourue dans les six langues. Non
faite dans cette tranche.

## Suites

Le volet structurel du chantier (blocs de domaine et plafond de 800 lignes) est
solde. Le volet destylisation ne l'est pas : trois criteres restent ouverts et
appellent une tranche de reprise sur les Phases 2 a 9, plus deux verifications
manuelles a planifier.
