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
| 6 | Orange seulement a Demarrer et Arreter | **Satisfait** depuis le lot G du 2026-08-20 ; non satisfait a la redaction (voir erratum) |
| 7 | Corps et boutons a 14, titres a 18, sur tous les ecrans | **Satisfait** depuis les lots 7A et 7B du 2026-08-21 (voir la note) |
| 8 | Bahnschrift sur le seul mot Vitral | **Satisfait** depuis le lot F1/F2 du 2026-08-20 (voir la note) |
| 9 | Rayon unique de 8, aucune pilule | **Satisfait** depuis le lot A du 2026-08-20 (voir la note) |
| 10 | Au plus une icone principale et trois secondaires par ecran | **Satisfait** |
| 11 | Memes commandes, meme ordre, meme ecran qu'en 0.15.1 | **Satisfait** |
| 12 | Tout fichier a au plus 800 lignes de production | **Satisfait** |
| 13 | Empreinte au repos dans l'epaisseur du trait | **Satisfait le 2026-08-23** (voir la note) |
| 14 | Aucun texte tronque ni chevauchement dans les six langues | **Satisfait le 2026-08-21** (voir la note) |

### Pieces a l'appui des criteres satisfaits

- **1.** `cargo test` : 571 passes, 0 echec, 0 ignore (releve du 2026-08-22 ;
  570 au 2026-08-20, avant les lots posterieurs).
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
- **12.** Fichier le plus lourd du depot : `src/main.rs`, 703 lignes de
  production. Aucun fichier au-dessus de 800. (Au 2026-08-20 le plus lourd
  etait `src/ui_parametres.rs`, 766 lignes ; le commit `001700c` du 2026-08-22
  a decoupe `ui_bas` et `ui_parametres` en modules — `ui_bas/mod.rs` 371,
  `revue.rs` 238, `prolonger.rs` 162 ; `ui_parametres/mod.rs` 474,
  `profils.rs` 183, `raccourcis.rs` 131 — tous sous le plafond.)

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
au jour. La reprise design du 2026-08-20 les a traites : les criteres 8 et 9
sont soldes (voir leurs notes ci-dessous), le critere 7 a ete reduit a un
reliquat nomme, puis solde a son tour par les lots 7A et 7B du 2026-08-21.

**Critere 7 — echelle typographique. Solde le 2026-08-21, lots 7A et 7B.**

*Constat d'origine, conserve pour la trace.* Des tailles hors des trois valeurs
autorisees (14, 14, 18) etaient encore consommees par les ecrans :

- `TEXT_SMALL` (13) : `src/ui_bas.rs:569`, `570`, `578`, `585`.
- `STAT_TEXT_SIZE` (16) : `src/ui.rs:326`, `340` ; `src/ui_bas.rs:553`, `626`.
- `TEXT_BTN_FULL` (22) : `src/ds/widgets.rs:309`.
- `TEXT_BODY` (18) employe en corps de texte : `src/ds/widgets.rs:247`.

`docs/DESIGN.md` (zone "Bas de fenetre") annoncait deja cette conversion comme
restant a faire ; elle n'avait pas ete executee.

*Remediation.* Les lots B, C, D et E du 2026-08-20 ont converti ces quatre
consommateurs vers `FONT_BODY`/`FONT_BUTTON`/`FONT_TITLE`. Les constantes
elles-memes subsistent dans `src/ds/tokens.rs`, marquees `#[allow(dead_code)]`
comme leurs voisines (le PRD exclut la chasse au code mort de son perimetre),
mais plus aucun ecran ne les lit.

*Reliquat du 2026-08-20, conserve pour la trace.* Le critere n'etait pas
satisfait pour autant, pour deux raisons distinctes :

- `TextStyle::Small` restait enregistre a `TEXT_SMALL` (13) par `apply_style`
  (`src/ds/tokens.rs:48`). Ce style etait effectivement rendu : par
  `label_elide_px_weak` (`src/ds/widgets.rs:119`, `147`) et — affirmation
  erronee, voir la rectification ci-dessous — par tous les boutons `.small()`
  (`src/ds/widgets.rs:186`, `198` ; `src/ui_central.rs:478` ;
  `src/ui_bas.rs:216`, `229`, `242`). Du texte a 13 px subsistait donc a
  l'ecran.
- Deux tailles litterales `.size(16.0)` restaient dans la carte Prolonger
  (`src/ui_bas.rs:499` et `503`) : la duree de la video en cours et son
  placeholder. Elles n'appartenaient a aucun jeton et etaient hors de l'echelle
  a trois valeurs.

Trancher le sort de `TextStyle::Small` (le ramener a 14, ou l'inscrire comme
quatrieme valeur assumee dans le PRD) etait une decision de design, pas une
conversion mecanique : elle n'a pas ete prise dans la reprise du 2026-08-20.

*Rectification du 2026-08-21 — les boutons `.small()` n'etaient pas concernes.*
Le releve ci-dessus affirmait que les boutons `.small()` rendaient avec
`TextStyle::Small`, donc a 13 px. C'est faux. Dans egui 0.29.1,
`Button::small()` force lui-meme le style du texte a `TextStyle::Body`
(`egui-0.29.1/src/widgets/button.rs:122-124` : `self.text =
Some(text.text_style(TextStyle::Body))`) ; le drapeau `small` ne change ensuite
que le padding vertical. Les six appels `.small()` listes rendaient donc deja a
14 px avant les lots 7A et 7B, et n'ont jamais fait sortir l'interface de
l'echelle. Le seul consommateur reel de `TextStyle::Small` etait
`label_elide_px_weak` — un unique chemin faible, celui du chemin de dossier
sous le nom dans la liste centrale.

*Resolution, lots 7A et 7B du 2026-08-21.* Le critere est desormais satisfait :

- Les deux derniers rendus a 16 px de la carte Prolonger (duree de la video en
  cours et son placeholder, `src/ui_bas.rs`) passent a `FONT_BODY` (lot 7A,
  commit `ffcfabc`). Plus aucune taille litterale hors echelle dans `src/`.
- `TEXT_SMALL` devient un alias de role de `FONT_BODY` (`src/ds/tokens.rs`) :
  la constante subsiste comme nom de role, mais ne porte plus de quatrieme
  valeur. La decision de design laissee ouverte le 2026-08-20 est donc tranchee
  dans le sens du ramenement a 14, pas de la quatrieme valeur assumee.
- `TextStyle::Small` reste enregistre par `apply_style` — l'API publique du
  systeme de design est inchangee — mais rend desormais a 14 px, comme le
  corps.
- Le seul chemin faible concerne, `label_elide_px_weak`, est valide
  visuellement : la hierarchie nom / chemin ne tient plus qu'a la couleur, et
  elle reste lisible. Aucun rognage, aucun chevauchement, aucun defaut de
  defilement.

*Preuves.*

- Invariant `assert_eq!(TEXT_SMALL, FONT_BODY)` dans `src/ds/tokens.rs` (test
  `text_small_est_l_alias_de_role_de_font_body`) : la quatrieme valeur ne peut
  plus etre reintroduite par inadvertance.
- `grep -RIn "size(16\.0)" src` ne retourne aucune ligne.
- `cargo test` : 571 passes, 0 echec, 0 ignore.
- Validation manuelle sur binaire release du 2026-08-21 : themes clair et
  sombre, langues fr, hi et zh, chemins courts, longs, elides et non latins.

**Critere 8 — Bahnschrift. Solde le 2026-08-20, commit `9b7c833`.**

*Constat d'origine, conserve pour la trace.* `docs/DESIGN.md` reserve la famille
d'accent au "seul mot Vitral". Elle etait pourtant aussi appliquee aux libelles
de colonne via `accent_font`, dans le helper `label_slot_accent` de
`src/ds/widgets.rs`, par DEUX consommateurs : `src/ui_bas.rs:429` (carte
Prolonger, libelle "Ecran N") et `src/ui_parametres.rs:103` (carte Theme,
libelle "Theme"). L'emploi legitime etait, et reste, `src/ui_central.rs:121`
(le titre Vitral).

*Correctif.* Le helper layoute desormais avec `egui::FontId::proportional(size)`
au lieu de `accent_font(size)` : les deux libelles passent a la pile
Proportional (Segoe UI Variable, puis la fonte non latine de la langue, puis
Lucide). Rien d'autre ne change - slot de largeur fixe `LABEL_SLOT_W`, dessin
direct, taille `FONT_TITLE`, couleur forte, et compensations verticales 0.15 et
0.55 conservees a l'identique. Le glyphe Lucide Monitor de la carte Prolonger
est inchange : il etait deja rendu par la fonte Lucide en fin de pile,
Bahnschrift ne couvrant pas cette plage.

*Preuve mecanique.* `grep -RIn "accent_font" src` ne retourne plus que deux
lignes : la definition (`src/ds/tokens.rs`) et l'appel du titre
(`src/ui_central.rs:121`). Aucun autre texte de l'interface n'atteint la famille
d'accent.

*Preuve visuelle.* Validation manuelle sur binaire release du 2026-08-20 :
cartes Prolonger et Theme, themes clair et sombre, langues fr, hi et zh. Aucun
debordement du slot de 96 px, aucune difference problematique entre les deux
themes, aucune recalibration verticale necessaire.

**Critere 9 — rayon unique. Solde le 2026-08-20, lot A.**

*Constat d'origine, conserve pour la trace.* `RADIUS_LG` (12) existait toujours
et restait consomme par sept appels de `src/ds/widgets.rs` (lignes 270, 288,
298, 314, 325, 433, 448) et par `src/ui_central.rs:69`. Les deux formes en
pilule identifiees a l'audit du 2026-08-17 avaient bien ete traitees (le
commentaire de `src/ui_bas.rs:598` en atteste), mais le second rayon subsistait.

*Correctif.* Le lot A a converti les huit consommateurs vers `RADIUS` (8), puis
supprime la constante `RADIUS_LG`. Sa suppression EST la garde : aucun second
rayon ne peut etre reintroduit par inadvertance (voir le commentaire de
`src/ds/tokens.rs`, section RADIUS, et l'invariant `btn_heights_ordered` qui
asserte desormais `RADIUS == 8.0`).

*Preuve mecanique.* `grep -RIn "RADIUS_LG\|Rounding::same(12" src` ne retourne
aucune ligne.

### Critere solde apres coup

**Critere 14 — six langues. Satisfait le 2026-08-21.**

*Constat d'origine, conserve pour la trace.* Verification visuelle, non
automatisable en l'etat : l'application doit etre lancee et parcourue dans les
six langues. Troncature et chevauchement sont des proprietes du rendu egui a
l'execution (largeur de glyphes, retour a la ligne, ellipsage) ; aucun test
unitaire ne les observe. Non faite dans la tranche du 2026-08-20.

*Protocole execute.* Passe du 2026-08-21 sur binaire release reconstruit depuis
`d12beb5`, configuration reelle du mainteneur (75 dossiers, 124 bannissements,
3 profils). Les six langues parcourues dans l'ordre Fr, En, Pt, Es, Hi, Zh, le
parcours etant mene entierement dans chaque langue avant de passer a la
suivante. Surfaces couvertes a chaque fois : vue principale (liste des dossiers
et chemins abreges), panneau de filtre ouvert avec sa ComboBox de tri, panneau
bas (section de revue, carte Prolonger avec deux ecrans actifs, badges et
actions compactes), page Parametres (Retour, carte Theme, carte Profils avec
ComboBox depliee, cases a cocher, section Ecrans, liste Raccourcis, liste
Bannissements), rangee de confirmation de retrait ouverte puis annulee, et menu
de la zone de notification. Le menu tray a ete parcouru integralement en hindi,
sous-menus d'historique par ecran et les quatre actions par entree comprises,
et au niveau superieur en chinois ; les libelles exacts en ont ete releves par
UI Automation, que ce menu Win32 natif expose - contrairement a la fenetre
elle-meme, `eframe` etant compile sans `accesskit`.

Mesures faites aux dimensions minimales de design, qui sont aussi les
dimensions par defaut : l'application se redimensionne d'elle-meme a
`WINDOW_MIN_W` (520 inner, 536 outer) en vue etendue, `PARAMS_MIN_W` (560
inner, 576 outer) sur la page Parametres et `COMPACT_W` (400 inner, 416 outer)
en vue compacte. Controle en theme sombre pour les six langues, complete par un
controle en theme clair pour le hindi et le chinois sur la page Parametres et
sa ComboBox.

*Verdict.* Aucun chevauchement, aucun debordement de cadre, de carte ou de
bouton, aucune ellipse non intentionnelle et aucun libelle illisible aux
dimensions minimales supportees. Devanagari et han sont rendus sans tofu,
matras et shirorekha compris. Les six libelles de confirmation de retrait
tiennent dans leur bouton, le plus long etant "Confirmar remocao de tudo".
Deux ellipses observees sont intentionnelles et identiques dans toutes les
langues : l'abregement des chemins dans la liste des dossiers et celui des noms
de fichiers dans l'historique du tray - ce sont des donnees, pas des libelles
d'interface.

*Limite relevee, hors perimetre du critere.* En forcant la fenetre a 480 px
outer, soit sous les planchers documentes ci-dessus, certains libelles de la
page Parametres sont ellipses : le bouton "Definir la touche" de la derniere
ligne de la carte Raccourcis et la colonne "Supprimer" de la carte
Bannissements. Ce rognage se produit aussi en francais, a la meme largeur et
sur les memes libelles ; le chinois y echappe, ses traductions etant plus
courtes. Il ne discrimine donc aucune langue et ne releve pas du critere 14,
qui porte sur un ecart entre langues. Aucune modification de mise en page n'est
realisee dans ce lot.

*Preuves.* Les captures de la passe sont conservees hors du depot et ne sont
pas ajoutees au commit.

### Validation visuelle du decoupage ui_bas / ui_parametres (2026-08-22)

Le commit `001700c` a decoupe `src/ui_bas.rs` et `src/ui_parametres.rs` en
modules (voir la piece du critere 12). Le decoupage ne touche que du code
d'interface, que la suite de tests compile sans jamais l'afficher : conformement
a `CONTRIBUTING.md`, il a donc fait l'objet d'une **validation manuelle** sur
binaire release, en theme et langue habituels, apres ce commit.

| Surface verifiee | Verdict |
|---|---|
| Page Parametres, mode etendu | PASS |
| Page Parametres, mode compact | PASS |
| Panneau bas, mode etendu | PASS |
| Panneau bas, mode compact | PASS |
| Auto-size de Revue au redimensionnement | PASS |
| Filtrage Revue / Prolonger a l'exclusion d'un ecran | PASS |
| Fermeture propre de Vitral et etat Git inchange | PASS |

Couverture : retour et vue etendue, ordre et espacement des huit cartes,
profils (ComboBox, selection, ajout, renommage, suppression, favoris), sept
cases a cocher, ecrans, raccourcis (capture et reinitialisation), bannissements
et defilement, integrite mpv ; demarrer/arreter, les deux rangees de boutons,
revue en cours et historique, seek et libelles, carte Prolonger a un puis
plusieurs ecrans, badges Demarrage / Parametres / Intervalle, quitter et
statut. Aucune modification de comportement observee, aucune oscillation
d'auto-size, et l'etat utilisateur initial a ete restaure en fin de passe.

Cette note porte sur le seul decoupage `001700c`. Elle ne modifie le statut
d'aucun des quatorze criteres, et en particulier ne dit rien du critere 13,
qui reste non verifie (section suivante).

### Critere solde apres coup (suite)

**Critere 13 — empreinte au repos. Satisfait le 2026-08-23.**

*Constat d'origine, conserve pour la trace.* Le protocole de
`docs/baselines/2026-08-17-empreinte-au-repos.md` impose une fenetre de mesure
de dix minutes et une session PowerShell elevee (xperf et `powercfg /energy`
l'exigent). La mesure n'avait pas ete lancee dans la tranche de cloture.

*Passe appariee du 2026-08-23.* Deux mesures de 600 s enchainees dans la MEME
session elevee, machine au repos : S0 a 10:51:15 (`bench/bench-S0-20260823-105115.json`,
rien de lance) puis S2 a 11:02:50 (`bench/bench-S2-20260823-110250.json`,
`--tray`, rotation arretee). C'est l'appariement qui compte : le protocole pose
que les valeurs M1 brutes ne sont pas des seuils absolus et que seul l'ecart
S0 <-> S2 dans une meme session est significatif. La reference du chantier est
donc relue de la meme facon, en couplant le S2 du 2026-07-22 (22:26:33) au S0
de 600 s du meme soir (`bench-S0-20260722-214602.json`, 21:46:02) — les quatre
autres S0 du 2026-07-22 ne durent que 60 s et ne sont pas comparables.

| Ecart S2 moins S0 | 2026-07-22 (reference) | 2026-08-23 (etat livre) |
|---|---:|---:|
| M1 DPC, mediane us/s | +2 431 | **-5 489** |
| M1 DPC, max us/s | +8 447 | **-135 194** |
| M1 Interrupt, mediane us/s | +1 105 | **-3 168** |
| M1 Interrupt, max us/s | +14 825 | **-4 378** |

*Verdict M1.* A la reference, vitral ajoutait +2 431 us/s de latence DPC
mediane au bruit de fond de la machine. Dans la passe du 2026-08-23, S2 mesure
plus BAS que son propre S0 sur les quatre indicateurs. Cela ne signifie
evidemment pas que vitral reduit la latence DPC de la machine : cela signifie
que sa contribution est passee SOUS la variance inter-passes de la machine,
donc sous le plancher de bruit de l'instrument. Le critere 13 — "rester dans
l'epaisseur du trait" — est satisfait sur l'indicateur dimensionnant.

Le releve des modules le confirme independamment : les plus gros contributeurs
DPC des deux passes sont des pilotes de stockage et le noyau (`Wdf01000.sys`
13,3 s cumulees en S0 comme en S2, `storport.sys`, `ntoskrnl.exe`,
`stornvme.sys`). Aucun module lie a vitral ou au fond d'ecran n'y figure.

*Le pic de S0 explique l'ecart negatif du maximum.* Le S0 du 2026-08-23 porte
un maximum DPC de 225 196 us/s a t=459 s, tres au-dessus de toutes les autres
passes du depot (104 045 pour le S0 de reference). Un pilote a travaille
pendant la fenetre S0. C'est pour cela que l'ecart sur le maximum (-135 194)
ne doit PAS etre lu comme une amelioration : c'est le S0 qui est haut, pas le
S2 qui est bas. Seuls les ecarts sur les MEDIANES sont robustes a ce genre
d'evenement isole, et ils vont dans le meme sens.

*Autres indicateurs.*

| Indicateur | Reference 2026-07-22 | 2026-08-23 | Lecture |
|---|---:|---:|---|
| M3 delta CPU sur 600 s | 62,5 ms (0,0104 %) | 125 ms (0,0208 %) | 4 puis 8 pas de compteur |
| M4 delta changements de contexte | 1 555 | 1 569 | +0,9 % |
| M5 threads | 15 -> 9 | 16 -> 10 | +1 |
| M5 handles | 363 -> 352 (net -11) | 372 -> 363 (net -9) | aucune croissance |

M4 est a moins de 1 % de la reference. M5 ne montre aucune croissance de
handles sur la fenetre — les deux passes finissent sous leur valeur de depart.

M3 double en valeur relative, mais la lecture correcte est en pas de compteur :
le compteur de temps CPU de Windows a une granularite d'environ 15,625 ms, et
`62,5 = 4 x 15,625` tandis que `125 = 8 x 15,625`. L'ecart est de quatre pas de
quantification sur dix minutes. C'est precisement la raison pour laquelle la
specification impose une fenetre d'au moins dix minutes ; a ce niveau la
grandeur reste au voisinage du plancher de son instrument, et le protocole pose
par ailleurs que `%CPU` n'est pas dimensionnant sur cible MAO. Consigne comme
une hausse reelle mais non significative, sans effet sur le verdict.

*Limite de la passe : M2 n'a pas pu etre mesuree.* `powercfg /energy` echoue
sur cette machine avec "La bibliotheque du diagnostic de l'efficacite
energetique (energy.dll) n'a pas pu etre chargee", dans les deux passes et bien
que la session soit elevee. M2 avait ete mesuree avec succes le 2026-07-22 et
le 2026-08-21 : c'est donc une regression de l'environnement Windows, pas du
script ni de l'application. La resolution du timer plateforme et la liste des
processus qui la demandent ne sont pas verifiees dans cette passe. M2 n'etant
pas l'indicateur dimensionnant, cela ne suspend pas le verdict, mais la
verification reste a refaire si `energy.dll` redevient chargeable.

*Provenance du binaire mesure.* Le champ `contexte_machine.version_binaire_mesuree`
est vide dans les deux fichiers (le script n'a pas pu lire le chemin du
processus). La provenance est donc etablie par la sequence et non par le
fichier : `target/release/vitral.exe` a ete reconstruit depuis `ec0410e` a
10:35:52 le 2026-08-23, et la passe S2 a demarre a 11:02:50. Noter aussi que
la version declaree dans `Cargo.toml` est restee `0.15.1` pendant tout le
chantier : ce champ n'aurait de toute facon pas permis de distinguer le binaire
d'avant de celui d'apres.

### Mesures ecartees du dossier

Deux fichiers de `bench/` ne doivent pas etre lus comme des pieces du critere 13 :

- `bench/bench-S2-20260821-103425.json` — passe elevee complete du 2026-08-21
  sur un binaire du chantier, restee non consignee jusqu'ici. Elle donne M4 a
  42 624 (71 commutations/s, contre 2,59/s a la reference) et M3 a 0,0547 %
  d'un coeur. Ces valeurs NE SE REPRODUISENT PAS : la passe appariee du
  2026-08-23 donne M4 a 1 569, soit la valeur de reference a 1 % pres, et une
  passe de controle de 300 s le meme jour donnait deja 4,68 commutations/s.
  C'est une aberration d'environ 15x dont la cause n'est pas attribuee ; deux
  candidats non departages, le binaire mesure etant anterieur a `d6ca027` (les
  fuites GDI des menus tray), ou une manipulation du menu tray par l'operateur
  pendant la fenetre de mesure — chaque ouverture de menu reveille la boucle.
  Son M1, en revanche, allait deja dans le sens du verdict.
- `bench/bench-S0-20260823-103840.json` — passe VIDE DE SENS, a ignorer. La
  session n'etait pas elevee, or S0 ne produit que M1 et M2 (M3/M4/M5 sont
  `n/a` faute de processus) : les deux sont `NON_MESURE` et le fichier ne
  contient aucune donnee. La fenetre etait de surcroit polluee, `vitral.exe`
  ayant tourne pendant la moitie de sa duree, ce que S0 interdit par
  definition.

*Fait de conception qui appuie le verdict.* Rotation arretee, l'application ne
programme aucun reveil : `reveil_programme` (`src/app_update/minuterie.rs`) est
gardee par `rotation.running`, et le reveil a 250 ms du filet de z-order
(`src/app_update/videos.rs`) par `!videos.is_empty()`. Aucune boucle de
scrutation n'existe en production. La boucle egui dort donc entierement en S2,
reveillee seulement en cross-thread par le menu tray et les raccourcis, ce qui
est coherent avec les M3 et M4 releves. Corollaire a connaitre : le
commentaire de `sonde_plein_ecran` affirmant qu'elle "tourne
INCONDITIONNELLEMENT" decrit sa place dans la frame, pas sa frequence reelle —
rotation arretee, aucune frame ne tourne pour l'appeler. Sans consequence, il
n'y a alors rien a mettre en pause.

## Suites

Le volet structurel du chantier (blocs de domaine et plafond de 800 lignes) est
solde. Le volet destylisation l'est aussi : la reprise design du 2026-08-20
(lots A, B, C, D, E, G puis F1/F2) a solde les criteres 6, 8 et 9 et reduit le
critere 7 a un reliquat nomme (`TextStyle::Small` a 13, deux `.size(16.0)` dans
la carte Prolonger) ; les lots 7A et 7B du 2026-08-21 ont solde ce reliquat.
Plus aucun critere de destylisation n'est ouvert. Les deux verifications
manuelles sont faites : le critere 14 a ete solde le 2026-08-21 et le critere
13 le 2026-08-23 (voir leurs notes).

**Les quatorze criteres de succes du PRD sont satisfaits. Le chantier de
remise en ordre est clos.**

Deux reserves nommees, aucune bloquante, toutes deux consignees dans la note
du critere 13 : M2 (resolution du timer plateforme) n'a pas pu etre mesuree,
`energy.dll` etant devenu non chargeable sur cette machine ; et M3 est en
hausse de quatre pas de compteur sur dix minutes, une variation reelle mais au
voisinage du plancher de son instrument.
