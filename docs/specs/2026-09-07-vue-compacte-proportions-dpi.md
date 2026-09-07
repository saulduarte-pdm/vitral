# Spec — Proportions de la vue compacte (DPI / résolutions mixtes)

**Date :** 2026-09-07
**Statut :** lot 1 constaté (2026-09-07) ; lot 2 non ouvert
**Idée amont :** [`2026-08-30-vue-compacte-proportions-multi-ecran.md`](2026-08-30-vue-compacte-proportions-multi-ecran.md)
**Lié :** ancrage [`2026-07-20-p1-3-ancrage-tray-multi-ecran.md`](2026-07-20-p1-3-ancrage-tray-multi-ecran.md) (DPI mixte y était hors périmètre) ; pin écran [`2026-08-27-vue-compacte-ecran-affichage.md`](2026-08-27-vue-compacte-ecran-affichage.md) (où afficher, pas comment scaler)
**Prérequis produit :** refonte console **livrée**. Le gabarit `COMPACT_W = 480` est figé. On ne « patche plus une géométrie destinée à changer ».

## 0. Décisions prises

| Question | Décision |
|---|---|
| Symptôme visé | Compact **étirée** (rapport largeur/hauteur cassé) en passant d'un 1440p à un 1080p, ou d'une échelle Windows à une autre. |
| Token 480 | **Intouchable.** On ne dérive pas `COMPACT_W` d'un ratio d'écran. |
| Vue étendue / Paramètres | Hors périmètre (symptôme rapporté sur compact). Même racine DPI possible plus tard. |
| Pin `ecran_fenetre` | Ne pas le fusionner avec ce chantier. |
| Ordre | **Lot 1 diagnostic** (preuves + logs) → lot 2 resync viewport → lot 3 PPP par moniteur **seulement si** le lot 2 échoue sur la matrice. |

## Problème

La compacte est un gabarit logique 480 × hauteur-selon-écrans. Un `pixels_per_point` **unique** (`ctx.pixels_per_point()` dans `mise_en_page.rs` / `window.rs`) sert toutes les conversions physique ↔ logique (`rect_en_logique`, `centre_physique`, `compensation_ancrage`). Sur bi-écran à échelles hétérogènes, déplacer ou ré-ancrer la fenêtre produit un étirement visible des bandes (statut, transport, puits, pied) et des boutons carrés.

Attente : **même géométrie relative** sur chaque moniteur. L'échelle physique peut suivre le DPI Windows ; le layout ne doit pas paraître écrasé ou étiré.

## Lots

### Lot 1 — Reproduire et mesurer (obligatoire, zéro correctif layout)

Sur la machine terrain (1440p primaire + 1080p secondaire, échelles à noter) :

1. Captures : compacte sur écran 1, puis sur écran 2 (déplacement manuel **et** masquer/rouvrir tray).
2. Log ponctuel (derrière `diag::log` ou un flag debug, pas une UI) quand le centre physique change de moniteur :
   - index moniteur Vitral ;
   - `pixels_per_point` ;
   - `outer_rect` / `inner_rect` (logique) ;
   - `work_area` physique du moniteur ;
   - `InnerSize` demandé (`COMPACT_W` × hauteur calculée).
3. Matrice minimale : 1080p / 1440p × 100 % / 125 % (ajouter 150 % / 4K si disponible).

**Livrable :** paragraphe « Constat » en bas de cette spec : étirement **confirmé / infirmé**, et si le PPP reste constant alors que le moniteur change (hypothèse actuelle).

Sans ce paragraphe, **pas de lot 2**.

### Lot 2 — Resynchroniser au changement de moniteur

Si le lot 1 montre un viewport ou une taille inner périmée après le changement d'écran :

- Détecter le changement de moniteur via le centre physique de `outer_rect` (déjà calculé dans `mise_en_page.rs`).
- Armer un cycle analogue à `wants_tray_anchor` : reposer `InnerSize` compact (`largeur_fenetre_console(true, false)` = `COMPACT_W`) + hauteur déjà calculée, puis clamp dans `work_area` du **nouvel** écran (`work_area_rect_pour_point`).
- Tolérance DPI existante : `ANCRAGE_TOLERANCE` / `ancrage_atteint` (`src/window.rs`) — ne pas la durcir sans preuve.
- Ne pas voler le focus, ne pas ré-ancrer au tray si l'utilisateur a déplacé la fenêtre à la main (seulement corriger taille / clamp). Si la fenêtre était ancrée tray, le resync peut réappliquer l'ancrage **de cet écran**.

**Fichiers probables :** `src/app_update/mise_en_page.rs`, `src/window.rs`. Tests purs : détection « moniteur changé » (rect centre A vs B) sans COM.

### Lot 3 — PPP par moniteur (seulement si lot 2 insuffisant)

Recalculer l'échelle egui/winit pour le moniteur qui contient le centre. Risque : egui n'a souvent **qu'un** PPP par viewport. Si le backend ne le permet pas proprement, **arrêter** et documenter la limite dans cette spec plutôt que forcer un scale manuel des widgets (casse les tokens).

Gabarit en unités physiques (piste 3 de l'idée 2026-08-30) : **refusée** dans ce chantier.

## Hors périmètre

- Changer `COMPACT_W`, `TRANSPORT_H`, `BTN_H_MD`, typo régie.
- Vue étendue 760, page Paramètres.
- Choix « écran de la vue compacte » (spec 2026-08-27).
- Lots A–E (focus, palette, puits, seeks, STOP) — déjà sur `main`.
- « Même taille en millimètres » sur tous les écrans (impossible / hors design).

## Critères d'acceptation

- [x] Lot 1 : logs PPP/moniteur écrits dans cette spec (recette visuelle 2026-09-07).
- [ ] Après correctif : boutons carrés et bandes **non étirés** en passant 1440p ↔ 1080p et 100 % ↔ 125 %.
- [ ] Masquer / rouvrir tray sur chaque écran : mêmes proportions.
- [ ] Trois écrans ou plus : même critère sur chaque index Vitral.
- [ ] Ancrage tray, pin `ecran_fenetre`, rotation, flyout : sans régression.
- [ ] Recette sur binaire recompilé du HEAD, pas un `vitral.exe` d'un worktree.

## Relance

Ne pas coder le lot 2 sans le constat du lot 1. Relire `src/window.rs` (`rect_en_logique`, `compensation_ancrage`) et `src/app_update/mise_en_page.rs` (`ppp_courant`, `zone_courante`). Mettre à jour `docs/DESIGN.md` § accessibilité / DPI **après** le comportement cible figé par le lot 2 ou 3.

## Constat (2026-09-07)

Recette sur `target\release\vitral.exe` du HEAD `b0ccd40` (recompilé 13:00). Contrôle visuel utilisateur : **OK**.

- Étirée : **non** (sur la session observée)
- PPP constant entre moniteurs : **oui** — toutes les lignes `dpi compact` ont `ppp=1`. Aucune seconde `work_area` n’est apparue dans le journal (un seul rectangle `(0,0,1920,1032)`, soit 1080p + barre des tâches). Le 1440p de l’idée 2026-08-30 n’est **pas** dans ce journal.
- InnerSize observé (compact) : largeur **480** (gabarit) ; hauteur selon contenu (~206–289). Outer ~496 × (inner+décorations). Inner demandé (`COMPACT_W` × hauteur calculée) non journalisé (calculé plus tard dans `mise_en_page`).

Extraits :

```
dpi compact ppp=1 centre=1677,873 work_area=(0,0,1920,1032) inner=Some([480.0 289.0]) outer=Some([496.0 329.0]) compact=true
dpi compact ppp=1 centre=1677,914 work_area=(0,0,1920,1032) inner=Some([480.0 206.0]) outer=Some([496.0 246.0]) compact=true
```

Décision : ouvrir le lot 2 : **non**. Symptôme d’étirement non reproduit ; PPP unique à 1.0 ; resync viewport injustifié tant qu’un 1440p ↔ 1080p (ou 100 % ↔ 125 %) n’apparaît pas dans le journal.
