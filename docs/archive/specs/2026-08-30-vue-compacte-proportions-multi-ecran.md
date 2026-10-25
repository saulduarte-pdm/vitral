# Idée — Proportions de la vue compacte sur écrans de résolutions différentes

Date : 2026-08-30  
Statut : **clos** (2026-09-07) — étirement compact plus observé. Spec [`2026-09-07-vue-compacte-proportions-dpi.md`](../../specs/2026-09-07-vue-compacte-proportions-dpi.md) § Constat.  
Spec d'implémentation : [`2026-09-07-vue-compacte-proportions-dpi.md`](../../specs/2026-09-07-vue-compacte-proportions-dpi.md). Constat terrain et pistes conservés ici.

## Contexte

La vue compacte est calibrée sur un gabarit logique fixe de **480 px** de large
(`COMPACT_W` dans `src/ds/tokens.rs`). Les maquettes et le layout interne
(transport 44 px, marges 12 px, puits, pied) supposent des **proportions
stables** entre largeur et hauteur, quelle que soit la machine.

L'ancrage multi-écran (P1-3, `2026-07-20-p1-3-ancrage-tray-multi-ecran.md`) et
le choix d'écran d'affichage (`2026-08-27-vue-compacte-ecran-affichage.md`) ont
déjà documenté le positionnement ; le **DPI mixte** y est explicitement hors
périmètre (« chantier séparé »).

## Constat terrain (2026-08-30)

Configuration observée :

| Écran | Rôle | Résolution |
|---|---|---|
| 1 | Principal | ~1400p (QHD / 1440p) |
| 2 | Secondaire | 1080p |

Symptôme : lorsque la vue compacte est affichée ou déplacée sur l'écran dont la
résolution (ou l'échelle Windows) diffère de l'écran de référence, l'interface
apparaît **déformée — nettement plus étirée** qu'attendu. Les proportions de la
console de régie ne correspondent plus à celles du gabarit 480.

Comportement attendu par l'utilisateur : **même apparence visuelle** (rapport
largeur/hauteur, taille perçue des contrôles) sur l'écran 1, 2, 3… quel que soit
l'écart de résolution ou de facteur d'échelle Windows par rapport à l'écran où
la vue a été conçue / ouverte initialement.

## Hypothèse technique (à confirmer à l'implémentation)

Le code actuel utilise un **`pixels_per_point` unique** pour tout le contexte
egui (`ctx.pixels_per_point()` dans `mise_en_page.rs`, `window.rs`). Les
conversions physique ↔ logique (`rect_en_logique`, `centre_physique`,
`compensation_ancrage`) s'appuient sur ce PPP au moment du rendu.

Sur configuration **multi-moniteur à échelles hétérogènes** (ex. 100 % sur le
1440p, 125 % ou 150 % sur le 1080p, ou inversement), déplacer la fenêtre compacte
d'un écran à l'autre peut produire :

- une **taille physique** de fenêtre incohérente avec le layout 480 px ;
- un **étirement** des widgets si le viewport ne se recalibre pas correctement au
  changement de moniteur ;
- un décalage entre la largeur logique fixée (`InnerSize` = 480) et la zone de
  travail convertie avec un PPP qui ne reflète plus l'écran courant.

Référence assumée depuis P1-3 : comportement « approximatif à échelle mixte » —
le constat terrain indique que l'écart est **visible et gênant** en usage réel,
pas seulement théorique.

## Décision produit (provisoire)

À l'issue de la refonte UI, la vue compacte doit **conserver ses proportions**
sur tout moniteur connecté. La console ne doit pas paraître étirée horizontalement
ou verticalement par simple changement d'écran ou de résolution.

Critère de succès subjectif : un screenshot de la compacte sur l'écran 1 et sur
l'écran 2 montre la **même géométrie relative** des bandes (statut, transport,
puits, pied), à une échelle physique raisonnablement proche (tolérance liée au
DPI Windows, pas à un layout cassé).

## Pistes d'implémentation (non décidées)

1. **PPP par moniteur** : recalculer `pixels_per_point` (ou l'équivalent winit /
   egui viewport) à chaque changement d'écran détecté via le centre physique de
   `outer_rect`.
2. **Re-ancrage post-move** : forcer un cycle resize + repositionnement quand la
   fenêtre change de moniteur (similaire à `wants_tray_anchor`), pour
   resynchroniser inner/outer et decorations.
3. **Gabarit en unités physiques** : option avancée — dériver la largeur 480 d'un
   ratio par rapport à la hauteur de zone de travail ou à un DPI de référence ;
   à évaluer seulement si (1) et (2) insuffisants, car risque de casser le
   design tokenisé.
4. **Tests manuels matrice** : 1080p / 1440p / 4K × 100 % / 125 % / 150 % sur
   chaque combinaison primaire/secondaire.

## Périmètre

| Inclus | Exclu (pour l'instant) |
|---|---|
| Vue **compacte** (480) | Vue étendue (760) — même racine technique possible, mais symptôme rapporté sur compact |
| Multi-moniteur, résolutions et échelles Windows différentes | Choix de l'écran d'affichage (spec séparée `2026-08-27-…`) |
| Proportions et taille perçue cohérentes | Refonte des tokens ou du layout (prérequis : redesign A1 stabilisé) |

## Liens code

- Gabarit : `src/ds/tokens.rs` (`COMPACT_W`, `largeur_fenetre_console`)
- Auto-resize / clamp : `src/app_update/mise_en_page.rs`
- Conversions DPI : `src/window.rs` (`rect_en_logique`, `centre_physique`,
  `compensation_ancrage`, `bordure_invisible`)
- Pin écran fenêtre : `config.ecran_fenetre`, `src/ui_parametres/ecrans.rs`

## Dépendances

- **Bloquant produit** : refonte UI console (A1, `SYNTHÈSE-DESIGN.md`) — ne pas
  patcher le layout actuel si la géométrie 480 va être revue.
- **Lié** : `2026-08-27-vue-compacte-ecran-affichage.md` (où afficher) ;
  `2026-07-20-p1-3-ancrage-tray-multi-ecran.md` (DPI mixte hors périmètre initial).

## Vérification manuelle (quand implémenté)

1. Ouvrir la compacte sur l'écran principal (1440p) — référence visuelle.
2. Déplacer ou épingler sur l'écran secondaire (1080p) — **aucun étirement**
   visible des boutons carrés, du transport ou des bandes puits.
3. Masquer / rouvrir depuis le tray sur chaque écran — proportions identiques.
4. Changer l'échelle Windows d'un seul moniteur (125 % ↔ 100 %) — pas de
   déformation persistante après stabilisation.
5. Trois écrans ou plus : même critère sur chaque index Vitral.

## Suite

- [ ] Reproduire avec captures d'écran + valeurs `pixels_per_point` loguées par
      moniteur (diagnostic avant code).
- [ ] Intégrer au plan post-redesign (phase dédiée ou lot avec écran d'affichage
      compact).
- [ ] Mettre à jour `docs/DESIGN.md` § accessibilité / DPI une fois le comportement
      cible fixé.
