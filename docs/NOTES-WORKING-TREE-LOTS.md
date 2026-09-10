# Notes — Working tree du 2026-09-07 (séparation en lots)

**Statut :** clos. Les cinq lots ont été extraits et poussés sur `main` le 2026-09-07.  
**Date :** 2026-09-07.  
**Voir aussi :** fiches — amorce **lot 1 livré**, tray **clos** (2026-09-09, une seule ligne Vitral, [`BACKLOG-TRAY-ENTREES-WINDOWS.md`](BACKLOG-TRAY-ENTREES-WINDOWS.md)), code dormant **restes**, bande statut alignement **fait** (recette OK 2026-09-09, [`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](BACKLOG-BANDE-STATUT-ALIGNEMENT.md)), bande statut séparateurs compacte **fait** ([`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](BACKLOG-BANDE-STATUT-SEPARATEURS.md)), ligne message sursauts compacte **fait** ([`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](BACKLOG-LIGNE-MESSAGE-SURSAUTS.md)), profil Favoris compacte **fait** (recette compacte + étendu 2026-09-09, [`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](BACKLOG-PROFIL-FAVORIS-COMPACT.md)), typo `M1`/`M2` compacte **fait** (`17970ee`, vue compacte M1–M9 `FONT_CHRONO`, M10+ `FONT_MONO_MICRO` slot 22 px, étendu inchangé, recette visuelle 2 écrans OK, seuil M9/M10 test unitaire, [`BACKLOG-PUITS-LABEL-M-COMPACT.md`](BACKLOG-PUITS-LABEL-M-COMPACT.md)), historique vues/en cours **clos** (2026-09-09, pas de code, [`BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`](BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md)), listes plus récent en haut **livré** (recette OK 2026-09-09, [`BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md`](BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md)), flash ban/fav **clos** (2026-09-09, pas de code, plus observé), précédent/suivant **livré**, raccourcis fav/ban **livré**, méthodes `App` **ouverte** (moyenne, hors sprint), compteur vues Favoris compacte **ouverte** ([`BACKLOG-COMPTEUR-VUES-FAVORIS-COMPACT.md`](BACKLOG-COMPTEUR-VUES-FAVORIS-COMPACT.md), 2026-09-09). Specs : [`liste-amorce`](specs/2026-09-07-liste-amorce-premier-fond.md) (livré), [`tray Windows`](specs/2026-09-07-tray-entrees-windows.md) (constat), [`code dormant`](specs/2026-09-07-code-dormant.md) (partiel), [`intervalle clavier`](specs/2026-09-07-intervalle-saisie-clavier.md) (livré), [`proportions DPI`](specs/2026-09-07-vue-compacte-proportions-dpi.md) (**clos**, plus observé). Tableau : [`backlog-cinq-entrees`](superpowers/plans/2026-09-07-backlog-cinq-entrees.md).

Archive d’un working tree de 22 fichiers (~+961 / −234) mélangé en cinq lots, extraits sans squash dans le commit docs `4a1e409`.

## Commits

| Lot | SHA | Sujet |
|---|---|---|
| A | `ab59d8a` | foreground après un réveil tray explicite |
| B | `342f83f` | palette oxyde pastel Bannir/Corbeille + ordre LTR des puits |
| E | `2e74069` | STOP, CTA en capitales, `FONT_REGIE_CTA` / `FONT_REGIE_ACTION` |
| C | `e3bd7e8` | une seule ligne LTR pour les puits étendus serrés |
| D | `e765502` | seeks directionnels bleu pastel / rose (annule P2-3) |

Ordre réel de commit : A, B, E, C, D (E avant C : i18n/typo isolables sans `git add -p` dans le layout puits). D a été commité après confirmation (inverse du chrome neutre P2-3).

Le rustfmt de `src/tray/evenements.rs` et `src/tray/flyout.rs` (zéro comportement) n’a pas été commité ; il a été jeté après extraction.

## État Git au moment de la note (avant extraction)

- Branche : `main`
- HEAD local : `4a1e409` — `docs: fiches backlog amorce, code dormant et tray Windows` (**1 commit devant** `origin/main`)
- `origin/main` : `a1063fb` — `feat(P2-5): flyout clic gauche tray`
- P2 déjà **commité** : P2-1 tray riche → P2-2 JOURNAL → P2-3 seeks neutres → P2-4 corbeille puits → P2-5 flyout

## Les cinq lots

### A — Focus tray

Après un réveil **explicite** (double-clic tray, raccourci Afficher/masquer), ramener la fenêtre au premier plan **une fois l’ancrage tray observé**. Jamais pendant une rotation, un flyout, ou un `action_next`.

- `src/window.rs` — `demander_foreground` (AttachThreadInput) + `consommer_demande_foreground_apres_tray`
- `src/main.rs` — `show_from_tray` arme `wants_foreground_apres_tray` ; plus de `ViewportCommand::Focus` immédiat ; `hide_to_tray` désarme
- `src/app_interface.rs` — champ `wants_foreground_apres_tray`
- `src/app_update/mise_en_page.rs` — consomme le flag à la fin d’ancrage
- `src/app_update/mod.rs` — tests (show/hide/next/bascule n’arment pas le flag)
- `src/app_update/tests_support.rs` — init du champ

Recette A : double-clic tray derrière Firefox → fenêtre devant ; rotation **sans** vol de focus.

### B — Palette Bannir / Corbeille + ordre des actions puits

- `src/ds/regie.rs` — `encre_bannir` (oxyde pastel, plus `COLOR_ERROR`), `encre_corbeille`, `bouton_action_bannir` / `_corbeille`
- `src/ui_bas/revue.rs` — plus `small_button_danger` pour Ban/Corbeille
- `src/ui_bas/etendu.rs` — table (couleurs seulement ; le pied `FONT_REGIE_ACTION` est le lot E)
- `src/ui_bas/compact.rs` — `actions_fav_ban_seek` : parent RTL, appels `seek → gap 8px → Corbeille → Ban → Étoile`

LTR visible : `Étoile → Bannir/Débannir → Corbeille | −10 → −1 → +1 → +10`.

### C — Layout puits étendu (plus la spec « deux lignes »)

La spec lot 1 du 3 sept. disait : ligne 1 = `M{n}` + chrono + badge ; ligne 2 = actions.

Le code livré (`running && serre` dans `puits_un_ecran`) est **une seule ligne LTR** en trois groupes (média → actions via `boutons_favori_ban_corbeille` → `groupe_seek`), pour empêcher le paquet RTL de recouvrir le badge.

- `chrono_puits` = format compact `mm:ss` (plus `chrono_serre` sur cette branche)
- `badge_type_chip` dans `regie.rs` (gabarit `CHIP_W × CHIP_H`)
- compact une colonne inchangé ; étendu 2 colonnes si `etendu && n >= 2`

### D — Seeks directionnels (**inverse P2-3**)

Décision produit. Le CHANGELOG 0.19.0 avait livré les seeks en chrome neutre (`SEEK_INK`).

- `SEEK_BACK_INK` `#96BEE0` (−10 / −1 allumés)
- `SEEK_FWD_INK` `#E68CA8` (+1 / +10 allumés)
- `SEEK_INK` gris passé en `dead_code` (référence)
- `encre_seek(avant)` dans `compact.rs`

Distinct de la famille oxyde Bannir/Corbeille (lot B) et des badges sable/cyan (`MEDIA_VID` / `MEDIA_IMG`).

### E — Typo / libellés transport

- `FONT_REGIE_CTA` 17, `FONT_REGIE_ACTION` 16 — **boîtes inchangées** (`TRANSPORT_H`, `BTN_H_MD`, `NOIR_W`)
- CTA compact : `BtnArreterCta` / `BtnDemarrerCta` (capitales) ; tray reste `BtnArreter` / `BtnDemarrer`
- Bouton noir : `LabelNoir` = **`STOP` dans les 6 langues**
- Pied étendu + Quitter (`ui.rs`) : `FONT_REGIE_ACTION`
- `docs/UI.md` : NOIR → STOP

En anglais, CTA Arrêter **et** le bouton noir disent tous les deux `STOP`.

## Matrice fichiers

| Fichier | A | B | C | D | E |
|---|---|---|---|---|---|
| `window.rs` `main.rs` `app_interface.rs` `app_update/*` | ● | | | | |
| `tray/evenements.rs` `tray/flyout.rs` | fmt | | | | |
| `ds/regie.rs` | | ● | ● | | |
| `ds/tokens.rs` | | | | ● | ● |
| `ui_bas/compact.rs` | | ● | ● | ● | ● |
| `ui_bas/etendu.rs` | | ● | | | ● |
| `ui_bas/revue.rs` | | ● | | | |
| `ui.rs` | | | | | ● |
| `i18n/*` | | | | | ● |
| `docs/UI.md` | | | | | ● |
