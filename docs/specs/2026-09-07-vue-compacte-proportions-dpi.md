# Spec — Proportions de la vue compacte (DPI / résolutions mixtes)

**Date :** 2026-09-07
**Statut :** **clos** (2026-09-07) — étirement compact **plus observé**. Lots 2–3 non ouverts.
**Idée amont :** [`2026-08-30-vue-compacte-proportions-multi-ecran.md`](../archive/specs/2026-08-30-vue-compacte-proportions-multi-ecran.md)
**Lié :** ancrage [`2026-07-20-p1-3-ancrage-tray-multi-ecran.md`](../archive/specs/2026-07-20-p1-3-ancrage-tray-multi-ecran.md) (DPI mixte y était hors périmètre) ; pin écran [`2026-08-27-vue-compacte-ecran-affichage.md`](../archive/specs/2026-08-27-vue-compacte-ecran-affichage.md) (où afficher, pas comment scaler)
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

**Livrable :** paragraphe « Constat » ci-dessous.

### Constat (2026-09-07)

Étirement compact 1440p ↔ 1080p / DPI mixte : **infirmé** par l’utilisateur (« je ne le vois plus »). Pas de captures ni logs PPP. **Pas de lot 2 ni lot 3.** Réouvrir seulement si le symptôme revient.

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

- [x] Constat : étirement **infirmé** (2026-09-07). Lots 2–3 non ouverts.
- [ ] *(si réouverture)* Captures + logs PPP/moniteur, puis correctif si le symptôme revient.
- [ ] *(si réouverture)* Boutons carrés et bandes non étirés 1440p ↔ 1080p et 100 % ↔ 125 %.
- [ ] *(si réouverture)* Masquer / rouvrir tray : mêmes proportions. Ancrage / pin / rotation / flyout sans régression.

## Relance

**Ne pas** ouvrir le lot 2. Le constat infirme l’étirement. Si le symptôme revient : relire `src/window.rs` (`rect_en_logique`, `compensation_ancrage`) et `src/app_update/mise_en_page.rs` (`ppp_courant`, `zone_courante`), puis reprendre le lot 1 avec preuves.
