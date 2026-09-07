# Backlog 5 entrées — coordinateur

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement **un** plan ci-dessous à la fois. Ne pas fusionner deux chantiers dans la même PR.

**Goal:** Enchaîner les cinq specs du 2026-09-07 sans mélanger les diffs.

**Architecture:** Cinq plans indépendants. `compact.rs` / `etendu.rs` sont partagés par P1 et P2 : les exécuter **en série**. P4 et P5 commencent par un diagnostic sur la machine utilisateur ; pas de correctif tant que le constat n'est pas écrit dans la spec.

**Tech Stack:** Rust, egui/eframe, `cargo test --lib`, Windows 11.

**Ne pas toucher :** `docs/PLAN.md` (destylisation, 19 tranches — autre chantier).

---

## Ordre

| # | Plan | Spec | Bloquée par |
|---|---|---|---|
| P1 | [`2026-09-07-intervalle-saisie-clavier.md`](2026-09-07-intervalle-saisie-clavier.md) | `docs/specs/2026-09-07-intervalle-saisie-clavier.md` | Rien |
| P2 | [`2026-09-07-liste-amorce-premier-fond.md`](2026-09-07-liste-amorce-premier-fond.md) | `docs/specs/2026-09-07-liste-amorce-premier-fond.md` | P1 (mêmes fichiers UI) |
| P3 | [`2026-09-07-code-dormant.md`](2026-09-07-code-dormant.md) lot 1 | `docs/specs/2026-09-07-code-dormant.md` | P2 (même `etendu.rs`) |
| P4 | [`2026-09-07-vue-compacte-proportions-dpi.md`](2026-09-07-vue-compacte-proportions-dpi.md) lot 1 | `docs/specs/2026-09-07-vue-compacte-proportions-dpi.md` | Rien pour le diagnostic ; lot 2 bloqué par le constat |
| P5 | [`2026-09-07-tray-entrees-windows.md`](2026-09-07-tray-entrees-windows.md) lot 1 | `docs/specs/2026-09-07-tray-entrees-windows.md` | Rien pour le diagnostic ; lot 2 bloqué par le tableau |

P4 lot 1 et P5 lot 1 peuvent tourner **en parallèle** de P1–P3 (lecture / logs, pas de conflit de fichiers avec le pied).

## Gelé jusqu'à validation explicite

- P2 lot 2 (logs délai amorce) — seulement si le ressenti reste mauvais après P2 lot 1
- P3 lots 2–3 (stitch, modules morts, `assets/stitch`) — grille validée ; **après** P1–P3 lot 1, pas pendant un chantier compact/étendu
- P3 lot 4 (jetons DS) — seulement avec une tranche de `docs/PLAN.md`
- P4 lots 2–3 — seulement après le paragraphe Constat dans la spec DPI
- P5 lot 2 — seulement après le tableau des 5 lignes Vitral

## Règles communes

- Branche `feat/…` depuis `main` à jour, jamais coder sur `main`.
- Recette sur `target\release\vitral.exe` **recompilé** du HEAD du chantier, pas un exe de worktree.
- Plafond 800 lignes : `compact.rs` et `etendu.rs` sont déjà gros — tout ajout UI va dans un **nouveau module** (`ui_bas/intervalle.rs`, `ui_bas/amorce_ui.rs`).
- i18n : 6 langues (`fr en es pt hi zh`) + entrée dans `TrKey::ALL`.
- Pas de commit docs des specs dans la même PR qu'un `feat` (specs déjà rédigées ; les committer à part si demandé).
