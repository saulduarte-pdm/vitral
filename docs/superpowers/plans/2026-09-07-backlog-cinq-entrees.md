# Backlog 5 entrées — coordinateur

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement **un** plan ci-dessous à la fois. Ne pas fusionner deux chantiers dans la même PR.

**Goal:** Enchaîner les cinq specs du 2026-09-07 sans mélanger les diffs.

**État au 2026-09-07 (utilisateur) :** P1, P2 lot 1 et P3 lot 1 **livrés**. P4 **clos** (étirement compact plus observé). P5 **clos** (2026-09-09, une seule ligne Vitral).

**Architecture:** Cinq plans indépendants. `compact.rs` / `etendu.rs` sont partagés par P1 et P2 : les exécuter **en série**. P4 et P5 sont clos. Pas de correctif tray (GUID écarté).

**Tech Stack:** Rust, egui/eframe, `cargo test --lib`, Windows 11.

**Ne pas toucher :** `docs/PLAN.md` (destylisation, 19 tranches — autre chantier).

---

## Ordre

| # | Plan | Spec | Statut |
|---|---|---|---|
| P1 | [`2026-09-07-intervalle-saisie-clavier.md`](2026-09-07-intervalle-saisie-clavier.md) | `docs/specs/2026-09-07-intervalle-saisie-clavier.md` | **Fait** (`c1075d8` … `2172839`, `71b32dd`) |
| P2 lot 1 | [`2026-09-07-liste-amorce-premier-fond.md`](2026-09-07-liste-amorce-premier-fond.md) | `docs/specs/2026-09-07-liste-amorce-premier-fond.md` | **Fait** (`c8dab24`, `a54ee0c`) |
| P3 lot 1 | [`2026-09-07-code-dormant.md`](2026-09-07-code-dormant.md) | `docs/specs/2026-09-07-code-dormant.md` | **Fait** (`daf750f` — vider session) |
| P4 | [`2026-09-07-vue-compacte-proportions-dpi.md`](2026-09-07-vue-compacte-proportions-dpi.md) | `docs/specs/2026-09-07-vue-compacte-proportions-dpi.md` | **Clos** — étirement plus observé (2026-09-07). Lots 2–3 **non ouverts** |
| P5 lot 1 | [`BACKLOG-TRAY-ENTREES-WINDOWS.md`](../../archive/BACKLOG-TRAY-ENTREES-WINDOWS.md) | spec retirée du dépôt ; fiche `docs/archive/BACKLOG-TRAY-ENTREES-WINDOWS.md` | **Clos** (2026-09-09) — une seule Vitral dans Autres icônes |

## Gelé / pas fait (hors P1–P4)

- P2 lot 2 (logs délai amorce) — seulement si le ressenti reste mauvais **après** le bloc « Prochain démarrage »
- P3 lots 2–3 — stitch live + `pied` / panneau central / drapeaux **faits** via audit P2.1 (`4f20da0`). Restent : `prolonger::poser`, fichiers `assets/stitch/*` (gel)
- P3 lot 4 (jetons DS) — seulement avec une tranche de `docs/PLAN.md`
- P4 lots 2–3 — **annulés** (constat : plus d’étirement)
- P5 lot 2 code (GUID / AUMID) — **écarté**. Nettoyage machine + recette « une seule ligne » — **clos** 2026-09-09 (`docs/archive/BACKLOG-TRAY-ENTREES-WINDOWS.md`)

Fiches hors cinq-entrées **livrées** : [`BACKLOG-APP-METHODES-DOMAINES.md`](../../archive/BACKLOG-APP-METHODES-DOMAINES.md) (clos 2026-09-10, `7d1d070` … `579b4f1`). **Livrés** : compteur vues Favoris compacte ([`BACKLOG-COMPTEUR-VUES-FAVORIS-COMPACT.md`](../../archive/BACKLOG-COMPTEUR-VUES-FAVORIS-COMPACT.md), 2026-09-10, curseur playlist / taille du cycle), historique vues/en cours **clos** (2026-09-09, pas de code, [`BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`](../../archive/BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md)), flash après ban qui remplace **livré** (2026-09-14, PR #9, [`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](../../archive/BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md)), alignement bande statut étendue (recette OK 2026-09-09), séparateurs bande statut compacte, `ligne_message` (2026-09-09), listes plus récent en haut (recette OK 2026-09-09), précédent/suivant (`acb7420`), raccourcis fav/ban (2026-09-08), profil Favoris compacte (`d3129d2`, recette compacte + étendu 2026-09-09), libellés puits compacte ([`BACKLOG-PUITS-LABEL-M-COMPACT.md`](../../archive/BACKLOG-PUITS-LABEL-M-COMPACT.md), `17970ee`, fait, vue compacte M1–M9 `FONT_CHRONO` / M10+ `FONT_MONO_MICRO` slot 22 px, étendu inchangé, recette visuelle 2 écrans OK, seuil M9/M10 test unitaire). Tray : P5 **clos** (2026-09-09, une seule ligne Vitral).

## Règles communes

- Branche `feat/…` depuis `main` à jour, jamais coder sur `main`.
- Recette sur `target\release\vitral.exe` **recompilé** du HEAD du chantier, pas un exe de worktree.
- Plafond 800 lignes : `compact.rs` et `etendu.rs` sont déjà gros — tout ajout UI va dans un **nouveau module** (`ui_bas/intervalle.rs`, `ui_bas/amorce_ui.rs`).
- i18n : 6 langues (`fr en es pt hi zh`) + entrée dans `TrKey::ALL`.
- Pas de commit docs des specs dans la même PR qu'un `feat` (specs déjà rédigées ; les committer à part si demandé).
