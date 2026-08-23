# Design System — Vitral

> **Erratum 2026-08-23 (console de régie).** Le CTA n'est plus l'orange `#FD723B` :
> rouge **oxyde** (`#D8624A` graphite / ardoise, `#B84A31` papier). `RADIUS` = **2** px.
> Trois peaux : **Graphite** (sombre), **Papier** (clair — thème Light), **Ardoise**
> (sombre froid). Voir `src/ds/palette.rs` et la spec
> `docs/superpowers/specs/2026-08-23-console-regie-design.md`.

> Rédigé pour le chantier de remise en ordre (`docs/PRD.md`, `docs/PLAN.md`). Décisions
> visuelles déjà figées par le PRD et par l'utilisateur ; ce document les rend exécutables
> en définissant précisément les zones de l'interface, leurs fichiers, leurs composants,
> et en actant l'état réel du code (audit sur disque, pas sur maquette).

## Product Context

- **Quoi** : rotation discrète de fonds d'écran multi-écran, en tâche de fond, à côté
  d'une session de production audio.
- **Pour qui** : un musicien sur station Windows 11 multi-écran (utilisateur final, quelques
  secondes d'usage par jour) et un mainteneur qui développe en binôme avec des agents de
  codage (US-11 à US-16 du PRD).
- **Espace** : outil système Windows 11, registre PowerToys / Paramètres — jamais une
  landing page ou une app grand public.
- **Type** : application de fond (tray) avec fenêtre native egui, pas de navigateur, pas
  de framework web.
- **Memorable thing** : *« Vitral a l'air choisi, pas généré »* — l'écart que le chantier
  corrige est précisément celui-là (orange/violet sans hiérarchie, échelle typographique à
  six paliers, formes en pilule).

## Aesthetic Direction

- **Direction** : Industrial/Utilitarian — la fonction prime, la densité de contrôle est
  élevée, la palette est sourde avec un seul accent chromatique vif réservé à l'action
  critique (Démarrer/Arrêter). Pas de Fluent Design complet : aucun acrylique, aucun
  glassmorphism, aucun dégradé — l'app reste plate et opaque comme les Paramètres Windows,
  pas comme une carte Fluent décorative.
- **Décoration** : minimale. La hiérarchie se lit par la taille (18/14), le poids et la
  couleur de rôle, jamais par de l'ornement.
- **Mood** : sobre, dense, silencieux — un outil qui ne réclame jamais l'attention pendant
  une session audio.
- **Références** : PowerToys, Paramètres Windows 11 (déjà nommées par le PRD ; aucune
  recherche web nécessaire, toutes les décisions de palette/typo/forme sont figées en amont
  de cette session).

## Typography

Décisions figées, déjà portées par les jetons `FONT_BODY`/`FONT_BUTTON`/`FONT_TITLE`
introduits en Phase 2 (`src/ds/tokens.rs`) :

- **Corps et boutons** : Segoe UI Variable (repli Segoe UI, chargée depuis
  `C:\Windows\Fonts\`, silencieuse si absente) — 14 px.
- **Titres** : même famille, 18 px.
- **Accent** : Bahnschrift (repli Segoe UI Semibold) — réservée au **seul titre « Vitral »**,
  et à rien d'autre. Unique point de consommation : l'appel `accent_font` de
  `src/ui_central.rs:121` (voir zone « Zone centrale » ci-dessous). Les libellés « Écran N »
  et « Thème », qui l'employaient encore via `label_slot_accent`, sont passés à la pile
  proportionnelle le 2026-08-20 (commit `9b7c833`) ; le helper, devenu `label_slot`, n'a
  plus aucun lien avec la famille d'accent.
- **Échelle** : trois valeurs, pas une de plus (`FONT_BODY`=14, `FONT_BUTTON`=14,
  `FONT_TITLE`=18). Depuis les lots 7A et 7B du 2026-08-21, les rendus actifs n'utilisent
  plus que ces trois tailles : les dernières tailles littérales (16) ont été converties, et
  `TEXT_SMALL` est devenu un alias de rôle de `FONT_BODY`, si bien que `TextStyle::Small`
  rend lui aussi à 14. Les échelles intermédiaires (22, 26, 20, 24 — respectivement
  `TEXT_BTN_FULL`, `TEXT_BTN_XL`, `TEXT_LABEL_LG`, `TEXT_LABEL_XL`) subsistent comme
  constantes marquées `#[allow(dead_code)]`, mais plus aucun écran ne les lit.
- **Langues non latines** : Nirmala (hindi), Microsoft YaHei (chinois) chargées à la
  demande, inchangées par ce chantier.

## Color

> **Erratum 2026-08-23.** CTA = oxyde, plus `#FD723B`. `RADIUS` 2. Trois peaux
> Graphite / Papier / Ardoise (Papier = Light). Les hex ci-dessous décrivent
> l'audit d'origine ; la source de vérité courante est `Palette` (`src/ds/palette.rs`).

- **Approche** : restrained — quatre jetons de rôle, jamais par teinte (`src/ds/tokens.rs`,
  Phase 2) :

| Jeton | Valeur | Rôle |
|---|---|---|
| `BG` | `#0A0A0A` | Fond de fenêtre et de panneau |
| `SURFACE_1` | `#1C1C1C` | Surface, premier palier (introduit Phase 2, pas encore consommé) |
| `SURFACE_2` (= `SURFACE`) | `#2E2E2E` | Surface, second palier — cartes, boutons neutres |
| `ACCENT` | `#AE72F8` | Sélection, focus, liens, actions utilitaires |
| `CTA` (= `PRIMARY`) | `#FD723B` | **Uniquement** Démarrer/Arrêter, 4 nuances d'état |
| `AMBER` (nouveau, décidé 2026-08-17) | `#EAB308` | Avertissement / vide — remplace `COLOR_WARNING`/`COLOR_EMPTY`, jamais confondu avec `CTA` |

- **Règle des deux couleurs** (rappel PRD) : l'orange n'apparaît **nulle part ailleurs**
  que sur Démarrer/Arrêter. Le violet couvre tout le reste de l'interactif.

- **Constat d'audit, tranché** : `COLOR_WARNING` et `COLOR_EMPTY`
  (`src/ds/tokens.rs:76-77`, `#EA582C` / rgb(234, 88, 12)) sont **également orange** et sont
  utilisés dans `src/ui_central.rs` (lignes 197, 458, 494, 503) pour signaler un dossier
  vide ou une image illisible. Tel quel, ceci viole la règle des deux couleurs et le
  critère de succès 6 du PRD (« l'orange n'apparaît qu'aux emplacements Démarrer et
  Arrêter »). **Décision validée (2026-08-17)** : nouveau jeton sémantique `AMBER`
  `#EAB308`, distinct de `CTA` `#FD723B` — `COLOR_WARNING`/`COLOR_EMPTY` migrent vers
  `AMBER` et sortent de la famille orange de marque. `CTA` reste strictement réservé à
  Démarrer/Arrêter. Cette conversion est un changement de code (`src/ds/tokens.rs`,
  `src/ui_central.rs`), donc hors périmètre de cette session `/design` ; portée par la
  Phase 5 (zone centrale, seule consommatrice actuelle), voir `docs/PLAN.md`. `COLOR_ERROR`
  (rouge `#DC2626`) n'a pas ce problème, aucune action nécessaire.
  **Résolu (2026-08-21)** : le constat ci-dessus est conservé pour la trace et ne décrit
  plus l'état du code. `src/ui_central.rs` consomme `AMBER` pour le dossier épuisé et le
  dossier vide ; le dernier emploi illégitime de l'orange de marque, le bouton « Ajouter
  un dossier » peint en `PRIMARY`, est passé à `ACCENT` au lot G du 2026-08-20. Le
  critère de succès 6 est satisfait — voir `docs/baselines/2026-08-20-cloture-chantier.md`,
  section « Erratum du 2026-08-20 - critère 6 ».

- **Sémantique restante** : `COLOR_ERROR` (rouge, erreurs bloquantes), `AMBER`
  (avertissement / vide). Ni l'un ni l'autre ne sont le violet ou l'orange de marque — ce
  sont des couleurs de statut, catégorie à part.

- **Thème** : clair/sombre/auto conservé (US-7), réglage global non touché par ce chantier.
  Ce document et l'audit portent sur le thème sombre (`BG`/`SURFACE_*` cités ci-dessus) : le
  thème clair existe déjà dans `apply_style` (réglages communs aux deux thèmes) et n'est pas
  concerné par les 19 occurrences littérales du PRD.

## Spacing & Shape

- **Rayon** : unique, 8 px (`RADIUS`), déjà appliqué par le style global (Phase 2). Aucune
  forme en pilule ne doit subsister — voir le double constat ci-dessous.
- **Espacement** : non modifié par ce chantier (hors périmètre explicite du PRD :
  « aucune augmentation d'espacement ou de marge »).
- **Dimensions** : suivent la réduction typographique de ~30 % en Phase 9 (compaction),
  hors périmètre de cette session.

### Constat d'audit — deux pilules, pas une

La session précédente avait identifié *« le seul composant pilule est le sélecteur de
thème »* — audit incomplet, corrigé ici après lecture de `src/ui_bas/` :

1. **Sélecteur de thème** (`pill_selected` / `segmented_track`, `src/ds/widgets.rs:543-570`)
   — rayon `RADIUS_LG` (12), consommé uniquement par la carte Thème de
   `src/ui_parametres/mod.rs`. **Relève de la Phase 3 (ossature)**, voir zone ci-dessous.
2. **Badges « Démarrage » et « Intervalle »** (closure locale `pilule`,
   `src/ui_bas/mod.rs:217-226`, commentaire du code : *« chaque titre vit dans SA pilule
   grise »*) — même rayon `RADIUS_LG`, motif de code différent (fermeture inline, pas
   `pill_selected`). **Relève de la Phase 4 (bas de fenêtre)**, pas de la Phase 3 : ce
   chantier de design ne les touche pas, mais la Phase 4 devra les traiter pour que le
   critère de succès 9 du PRD (« aucune forme en pilule ne subsiste ») soit vrai
   globalement, pas seulement dans l'ossature.

**Résolu (2026-08-20, lot A).** Le constat ci-dessus est conservé pour la trace. Les deux
formes en pilule ont été traitées et la constante `RADIUS_LG` a été **supprimée** : ses
huit consommateurs sont passés à `RADIUS` (8), et sa suppression tient lieu de garde —
aucun second rayon ne peut être réintroduit par inadvertance. `grep -RIn "RADIUS_LG" src`
ne retourne aucune ligne. Le critère de succès 9 est satisfait.

## Motion

Non concerné par ce chantier : le PRD n'exige aucun changement d'animation, et
`docs/PLAN.md` ne prévoit aucune tranche motion. `egui` anime déjà les transitions
standard (hover, focus) sans configuration additionnelle ; rien à documenter ici.

## Zones de l'interface

Cinq zones, chacune avec ses fichiers, ses composants, sa règle typographique et sa phase
`docs/PLAN.md` associée. Périmètre défini par **où le composant s'affiche à l'écran**, pas
par le fichier Rust où la fonction est déclarée (certains helpers de `src/ui.rs` sont
définis à part mais rendus dans une autre zone — noté explicitement ci-dessous).

### 1. Ossature (fenêtre + sélecteur de thème) — Phase 3 [périmètre validé 2026-08-17]

- **Fichiers** : `src/ui_parametres/mod.rs` (uniquement les lignes ~30-156 : bouton Retour /
  Vue étendue, carte Thème) ; `src/ds/widgets.rs` (`pill_selected`, `segmented_track`,
  fonctions consommées exclusivement par cette carte).
- **Composants** : bouton Retour (`Icon::ArrowLeft`), bouton Vue étendue en mode compact
  (`Icon::Maximize2`), sélecteur de thème à 3 options (Clair/Sombre/Auto).
- **Typographie** (livré) : bouton Retour/Vue étendue passé de `TEXT_BTN_FULL` (22) à
  `FONT_BUTTON` (14) ; libellé « Thème » passé de `TEXT_LABEL_XL` (24) à `FONT_TITLE` (18).
- **Rayon** (livré) : `pill_selected`/`segmented_track` passés de `RADIUS_LG` (12, forme
  pilule) à `RADIUS` (8) ; `RADIUS_LG` n'existe plus.
- **Couleur** : déjà conforme — `ACCENT` uniquement, aucun `CTA`/orange dans cette zone,
  aucune couleur littérale.
- **Icônes** : 2 (`ArrowLeft`, `Maximize2`) — sous le quota (1 principale + 3 secondaires).
  Rien à retirer.
- **Reste hors périmètre de cette zone** (voir zone 4) : profils, 7 cases à cocher, écrans,
  raccourcis, bannissements, intégrité mpv — contenu de `ui_parametres/`, pas ossature.

### 2. Bas de fenêtre — Phase 4

- **Fichier** : `src/ui_bas/` en entier (`mod.rs`, `revue.rs`, `prolonger.rs`), plus deux
  fonctions de `src/ui.rs` (`ui_actions_destructives_compact`, `ui_champ_intervalle`) :
  définies dans `ui.rs` mais rendues à l'intérieur du panneau bas, donc visuellement dans
  cette zone.
- **Composants** : Démarrer/Arrêter (`CTA`, pleine largeur), Fond précédent/suivant,
  Historique/Revoir en cours, carte Revue détaillée (scrollable), carte Prolonger
  (+1/+10 par écran actif), ligne Démarrage | Paramètres | Intervalle (avec ses deux
  badges pilule, voir constat ci-dessus), Quitter (étendu et compact), Réinitialiser le
  cycle.
- **Typographie** (livré) : les corps/boutons qui étaient en `TEXT_BODY` (18),
  `TEXT_SMALL` (13) ou en tailles ad hoc (16, 22) sont convertis vers
  `FONT_BODY`/`FONT_BUTTON` (14) et `FONT_TITLE` (18). Les deux derniers `.size(16.0)` de
  la carte Prolonger sont passés à `FONT_BODY` au lot 7A du 2026-08-21 ;
  `grep -RIn "size(16\.0)" src` ne retourne aucune ligne.
- **Icônes identifiées** : `Square`/`Play` (cta), `SkipBack`, `SkipForward`, `History`,
  `Eye`, `Trash2`, `Ban`, `FolderOpen`, `X` (revue ouverte), `Monitor` (label écran),
  `Settings`, `Power`, `LogOut` (×2, compact et étendu), `RotateCcw`. Bitmaps `+1`/`+10`/
  reset comptent au quota (règle PRD). **Dépasse largement 1+3 si cumulé sur tous les
  états** (revue ouverte ou non) — la Phase 8 devra trancher lesquelles deviennent
  libellé seul ; ce document ne tranche pas à la place de cette phase, il signale le
  volume.
- **Rayon** : badges Démarrage/Intervalle à traiter (voir constat pilule ci-dessus).

### 3. Zone centrale — Phase 5

- **Fichier** : `src/ui_central.rs`, plus `ui_selecteur_langue` (défini dans `src/ui.rs`,
  rendu dans les deux en-têtes — compact et étendu — de cette zone).
- **Composants** : titre « Vitral » (Bahnschrift, **seul emploi autorisé** de cette
  police), vignette icône applicative, bouton Vue étendue (compact) / toolbar dossiers
  (étendu), sélecteur de langue (drapeau + popup), liste dossiers scrollable, chips de
  statut.
- **Typographie** : le titre « Vitral » garde Bahnschrift (taille dynamique calculée,
  `TITRE_BASE`=44, inchangée par ce chantier — c'est une taille calculée, pas un jeton de
  l'échelle à trois valeurs). Le reste de la zone (toolbar, liste, chips) suit
  `FONT_BODY`/`FONT_TITLE`.
- **Icônes identifiées** : `Maximize2`, `FolderPlus`, `RefreshCw`, `X`, `Filter`,
  `Trash2`, `RotateCcw`, `Minimize2`, `Folder` — 9 icônes selon état, également au-dessus
  du quota, même remarque qu'en zone 2 (tranché en Phase 8).
- **Couleur** : contient `COLOR_WARNING`/`COLOR_EMPTY` orange — voir le constat d'audit
  « écart à corriger » plus haut. Cette zone est la seule consommatrice actuelle de ces
  deux jetons.

### 4. Paramètres (contenu, hors ossature) — Phase 8 [assignée 2026-08-17]

- **Fichier** : `src/ui_parametres/`, tout sauf les lignes 30-156 de `mod.rs` couvertes
  par la zone Ossature : cartes Profils, 7 cases à cocher, Écrans, Raccourcis, Bannissements,
  Intégrité mpv.
- **Composants** : ComboBox profil, boutons Nouveau/Renommer/Supprimer, cases à cocher,
  liste de raccourcis clavier, liste de bannissements, statut d'intégrité mpv.
- **Typographie** (livré) : l'échelle intermédiaire (`TEXT_BTN_FULL`, tailles par
  défaut) a été convertie vers `FONT_BODY`/`FONT_BUTTON` (14) et `FONT_TITLE` (18) par la
  Phase 8 (`docs/PLAN.md`, « Paramètres — contenu, et quota d'icônes par écran »), fusionnée
  avec le quota d'icônes plutôt que d'ajouter une 20e tranche : les deux volets touchent le
  même balayage de tous les écrans.
- **Couleur** : aucune couleur littérale, aucune forme pilule dans cette portion — la
  Phase 8 le vérifie plutôt que de le corriger.
- **Icônes** : `Keyboard`, `RotateCcw`, `Trash2`, `Undo2`, `FolderOpen` — auditées par le
  quota de la Phase 8 comme les autres zones.

### 5. Zone de notification (tray) — Phase 7

- **Fichiers** : `src/tray/` (hors quota d'icônes par décision PRD explicite — US-10). Le
  fichier unique `src/tray.rs` audité en 2026-08-17 a été découpé par la Phase 18 en neuf
  modules — `mod`, `construction`, `menus`, `etat`, `evenements`, `icones`, `specs_ecrans`,
  `specs_historique`, `specs_profils` — tous sous le plafond de 800 lignes de production
  (mesure `tools/count_lignes_production.ps1` du 2026-08-21 : le plus lourd est
  `src/tray/menus.rs`, 347 lignes).
- **Composants** : menu contextuel Win32 natif (HMENU), pas de rendu `egui` — les jetons
  `ds::*` ne s'y appliquent pas directement (le menu suit le thème système Windows, pas la
  palette Vitral).
- **Constat d'audit (2026-08-17, conservé pour la trace)** : aucune couleur littérale
  trouvée dans `tray.rs` (grep `COLORREF`/`RGB(`/bitmaps sans résultat). Le PRD mentionne
  « 2 occurrences » dans cette zone lors de l'audit initial (2026-07-23, archivé) — ne
  correspondait déjà plus à l'état du code : soit ces occurrences avaient été nettoyées
  avant ce chantier, soit elles étaient hors de `tray.rs`. **Tranché** : la Phase 7 a été
  close sans modification de code (voir le journal de décisions ci-dessous), et le critère
  de succès 5 est satisfait — les seules occurrences de `from_rgb`/`from_rgba` restantes
  dans la zone sont les bitmaps d'icônes de `src/tray/icones.rs`, qui sont des images et
  non des couleurs d'écran.
- **Bitmaps** : hors quota d'icônes (décision PRD explicite, US-10 inchangée).

## Decisions Log

| Date | Décision | Rationale |
|------|----------|-----------|
| 2026-08-17 | Création initiale de `docs/DESIGN.md` | `/design` — formaliser la direction déjà figée par le PRD/l'utilisateur et définir précisément les 5 zones avant la reprise des tranches visuelles (Phase 3+), bloquées depuis la session précédente faute de définition écrite de « l'ossature ». |
| 2026-08-17 | Ossature = navigation + sélecteur de thème de `ui_parametres.rs`, pas `ui.rs` | Les fonctions de `ui.rs` (sélecteur de langue, actions destructives compactes, champ intervalle) sont définies à part mais rendues dans d'autres zones (centrale, bas) ; le périmètre est fixé par le lieu de rendu, pas par le fichier Rust. |
| 2026-08-17 | Correction d'audit : deux pilules, pas une | Le badge Démarrage/Intervalle de `ui_bas.rs` est aussi une forme pilule (`RADIUS_LG`, commentaire code explicite), distincte du sélecteur de thème ; assignée à la Phase 4, pas à la Phase 3. |
| 2026-08-17 | Validation : ossature = navigation Retour/Vue étendue + carte Thème de `ui_parametres.rs` | Confirmé par le mainteneur, périmètre Phase 3 figé. |
| 2026-08-17 | Validation : badges Démarrage/Intervalle = Phase 4 | Confirmé par le mainteneur. |
| 2026-08-17 | Jeton `AMBER` `#EAB308` ajouté, remplace `COLOR_WARNING`/`COLOR_EMPTY` | Actuellement identiques à `CTA` en teinte, utilisés hors Démarrer/Arrêter (`ui_central.rs`) : violait la règle des deux couleurs et le critère de succès 6 du PRD. `CTA` `#FD723B` reste strictement réservé à Démarrer/Arrêter. Conversion de code confiée à la Phase 5 (zone centrale, seule consommatrice), hors périmètre de cette session `/design`. |
| 2026-08-17 | Phase 8 étendue : « Paramètres — contenu, et quota d'icônes par écran » | Le trou (page Paramètres sans phase de destylisation dédiée) est comblé en fusionnant avec le quota d'icônes plutôt qu'en ajoutant une 20e tranche : les deux volets balaient déjà tous les écrans, Phase 8 restant positionnée après l'ossature (Phase 3) et avant la validation finale (Phase 9). Le plan reste à 19 tranches. Voir `docs/PLAN.md`. |
| 2026-08-17 | Clôture Phase 7 sans modification de code | Audit de `src/tray.rs` (fichier depuis découpé en `src/tray/` par la Phase 18) : menu Win32 natif (HMENU), suit le thème système Windows, aucune couleur littérale ni aucun jeton `egui` (`BG`/`SURFACE_1`/`SURFACE_2`/`ACCENT`/`CTA`/`AMBER`) applicable à ce composant. Toute conversion serait artificielle. Entrées, ids, `TrayAction`, ordre et comportement du menu inchangés. |
| 2026-08-21 | Résolution : critères de succès 6, 7, 8 et 9 soldés | Les constats de ce document décrivaient l'état du code au 2026-08-17 et prescrivaient des conversions aux Phases 3 à 8. Ces conversions ont été menées par la reprise design du 2026-08-20 (lots A, B, C, D, E, G, F1/F2) et par les lots 7A et 7B du 2026-08-21 : échelle à trois valeurs effective (`TEXT_SMALL` devenu alias de rôle de `FONT_BODY`, plus aucune taille littérale hors échelle dans `src/`), Bahnschrift réservée au seul titre « Vitral », `RADIUS_LG` supprimé, orange de marque réservé à Démarrer/Arrêter. Le critère 14 (six langues) a été validé manuellement le 2026-08-21. Les constats d'origine sont conservés pour la trace, assortis d'une résolution datée. Source de vérité sur le statut des quatorze critères : `docs/baselines/2026-08-20-cloture-chantier.md`. Aucune fonctionnalité n'est dégelée : le gel du PRD reste en vigueur. |
