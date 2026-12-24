# Tout recommencer (onglet Dossiers) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dans l’onglet Dossiers, relancer toute la bibliothèque en un clic confirmé, même effet que **Réinitialiser le cycle**, sans tray ni agent.

**Architecture:** Helpers purs pour visibilité / activation. Drapeau `confirm_reset_all` exclusif de `confirm_remove_all`. Le bouton confirme via `App::action_reset_cycle` existant. Toolbar Dossiers : Ajouter | Rafraîchir | Filtrer, puis Tout recommencer | Tout supprimer.

**Tech Stack:** Rust, egui, i18n `TrKey` (fr, en, es, pt, zh, hi). Pas de nouvelle crate.

**Spec:** `docs/archive/superpowers/specs/2026-09-12-tout-recommencer-dossiers-design.md`

**Branche:** `feat/tout-recommencer-dossiers` depuis `main` à jour. Pas de commit sur `main`.

**Tests:** `cargo test --locked <filtre>` uniquement. **Interdit :** `cargo test --lib` (crate binaire, pas de `[lib]`).

---

## Fichiers

| Fichier | Rôle |
|---|---|
| Modify `src/ui_parametres/dossiers.rs` | Helpers purs + tests (confirmation reset, bouton actif) |
| Modify `src/app_interface.rs` | `confirm_reset_all`, `armer_confirm_tout_recommencer` / `armer_confirm_tout_retirer`, fixture test |
| Modify `src/main.rs` | Init `confirm_reset_all: false` |
| Modify `src/app_update/tests_support.rs` | Fixture `confirm_reset_all: false` |
| Modify `src/i18n/mod.rs` | `BtnToutRecommencer`, `BtnConfirmerToutRecommencer` + `ALL` |
| Modify `src/i18n/{fr,en,es,pt,zh,hi}.rs` | Libellés |
| Modify `src/ui.rs` | `action_reset_cycle` désarme `confirm_reset_all` |
| Modify `src/ui_central.rs` | Toolbar 3 lignes + rangée de confirmation reset |
| Modify `docs/DESIGN.md` | Mention Tout recommencer dans l’onglet Dossiers |

Ne pas toucher : tray, ACP, pied `BtnReinitialiserCycle`, CTA compact D5, `action_reset_cycle` hors le désarmement du drapeau.

---

### Task 1: Helpers purs (TDD)

**Files:**
- Modify: `src/ui_parametres/dossiers.rs`

- [ ] **Step 1: Ajouter les tests + signatures `todo!()`**

À la suite de `confirmation_retrait_visible`, ajouter :

```rust
/// Rangée Confirmer tout recommencer / Annuler : sous la toolbar, seulement
/// s'il reste des dossiers, au moins une image vue, et que l'utilisateur a
/// armé « Tout recommencer ».
pub(crate) fn confirmation_reset_visible(
    confirm: bool,
    n_dossiers: usize,
    n_vues: usize,
) -> bool {
    todo!()
}

/// Bouton « Tout recommencer » : actif s'il y a au moins un dossier et au
/// moins une image vue (filtre ignoré : `n_vues` = total des vues, pas la
/// liste filtrée).
pub(crate) fn tout_recommencer_actif(n_dossiers: usize, n_vues: usize) -> bool {
    todo!()
}
```

Dans `mod tests`, ajouter `use super::{confirmation_reset_visible, tout_recommencer_actif};` et :

```rust
    #[test]
    fn confirmation_reset_sous_la_toolbar_seulement_si_vues() {
        assert!(confirmation_reset_visible(true, 3, 10));
        assert!(!confirmation_reset_visible(false, 3, 10));
        assert!(
            !confirmation_reset_visible(true, 0, 10),
            "liste vide : pas de rangée fantôme"
        );
        assert!(
            !confirmation_reset_visible(true, 3, 0),
            "aucune vue : pas de rangée fantôme"
        );
        assert!(!confirmation_reset_visible(false, 0, 0));
    }

    #[test]
    fn tout_recommencer_gris_si_zero_vue_ou_zero_dossier() {
        assert!(tout_recommencer_actif(2, 5));
        assert!(!tout_recommencer_actif(0, 5));
        assert!(!tout_recommencer_actif(2, 0));
        assert!(!tout_recommencer_actif(0, 0));
    }

    #[test]
    fn filtrer_reste_quand_confirmation_reset_armee() {
        assert!(confirmation_reset_visible(true, 1, 1));
    }
```

- [ ] **Step 2: Lancer les tests, attendre l’échec `todo!()`**

Run: `cargo test --locked confirmation_reset_sous_la_toolbar -- --nocapture`

Expected: FAIL (`not yet implemented` / `todo!()`).

- [ ] **Step 3: Implémenter le minimum**

```rust
pub(crate) fn confirmation_reset_visible(
    confirm: bool,
    n_dossiers: usize,
    n_vues: usize,
) -> bool {
    confirm && n_dossiers > 0 && n_vues > 0
}

pub(crate) fn tout_recommencer_actif(n_dossiers: usize, n_vues: usize) -> bool {
    n_dossiers > 0 && n_vues > 0
}
```

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked confirmation_reset -- --nocapture`

Expected: PASS (les 3 nouveaux + `confirmation_sous_la_toolbar_seulement_si_dossiers` et `filtrer_reste_quand_confirmation_armee` existants).

- [ ] **Step 5: Commit**

```bash
git add src/ui_parametres/dossiers.rs
git commit -m "test(dossiers): helpers confirmation Tout recommencer"
```

---

### Task 2: Drapeau exclusif `confirm_reset_all`

**Files:**
- Modify: `src/app_interface.rs`
- Modify: `src/main.rs`
- Modify: `src/app_update/tests_support.rs`

- [ ] **Step 1: Écrire les tests d’exclusion sur `InterfaceState`**

Dans `src/app_interface.rs`, module `tests`, après `interface_minimal`, ajouter :

```rust
    #[test]
    fn armer_tout_recommencer_desarme_le_retrait() {
        let mut interface = interface_minimal();
        interface.confirm_remove_all = true;
        interface.armer_confirm_tout_recommencer();
        assert!(interface.confirm_reset_all);
        assert!(!interface.confirm_remove_all);
    }

    #[test]
    fn armer_tout_retirer_desarme_le_reset() {
        let mut interface = interface_minimal();
        interface.confirm_reset_all = true;
        interface.armer_confirm_tout_retirer();
        assert!(interface.confirm_remove_all);
        assert!(!interface.confirm_reset_all);
    }
```

Ces tests ne compilent pas encore (`confirm_reset_all` / méthodes absents).

- [ ] **Step 2: Compiler pour constater l’échec**

Run: `cargo test --locked armer_tout_recommencer -- --nocapture`

Expected: FAIL compile (`no field confirm_reset_all` / `no method`).

- [ ] **Step 3: Champ + méthodes + tous les littéraux**

Dans `InterfaceState`, juste après `confirm_remove_all` :

```rust
    /// Confirmation en attente pour « Tout recommencer » (onglet Dossiers).
    /// Non persisté. Exclusif de `confirm_remove_all`.
    pub(crate) confirm_reset_all: bool,
```

Dans `impl InterfaceState` (à côté des autres méthodes d’ouverture Paramètres) :

```rust
    pub(crate) fn armer_confirm_tout_recommencer(&mut self) {
        self.confirm_reset_all = true;
        self.confirm_remove_all = false;
    }

    pub(crate) fn armer_confirm_tout_retirer(&mut self) {
        self.confirm_remove_all = true;
        self.confirm_reset_all = false;
    }
```

Ajouter `confirm_reset_all: false` dans **chaque** littéral `InterfaceState {` :

- `src/app_interface.rs` (`interface_minimal`)
- `src/main.rs` (`App::new`)
- `src/app_update/tests_support.rs` (`fixture_test`)

Chercher `confirm_remove_all:` pour ne rien oublier.

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked armer_tout -- --nocapture`

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/app_interface.rs src/main.rs src/app_update/tests_support.rs
git commit -m "feat(ui): drapeau confirm_reset_all exclusif du retrait"
```

---

### Task 3: Clés i18n

**Files:**
- Modify: `src/i18n/mod.rs`
- Modify: `src/i18n/fr.rs`
- Modify: `src/i18n/en.rs`
- Modify: `src/i18n/es.rs`
- Modify: `src/i18n/pt.rs`
- Modify: `src/i18n/zh.rs`
- Modify: `src/i18n/hi.rs`

- [ ] **Step 1: Ajouter les variantes à `TrKey` et `ALL`**

Dans l’enum, **juste après** `BtnToutSupprimer` :

```rust
    BtnToutRecommencer,
    BtnConfirmerToutRecommencer,
```

Dans `TrKey::ALL`, **juste après** `TrKey::BtnToutSupprimer` :

```rust
        TrKey::BtnToutRecommencer,
        TrKey::BtnConfirmerToutRecommencer,
```

- [ ] **Step 2: Compiler, constater les matchs incomplets**

Run: `cargo test --locked traductions_non_vides -- --nocapture`

Expected: FAIL compile (`non-exhaustive patterns`).

- [ ] **Step 3: Bras `match` dans les 6 fichiers**

Toujours **juste après** `BtnToutSupprimer` :

`src/i18n/fr.rs` :

```rust
        TrKey::BtnToutRecommencer => "Tout recommencer",
        TrKey::BtnConfirmerToutRecommencer => "Confirmer tout recommencer",
```

`src/i18n/en.rs` :

```rust
        TrKey::BtnToutRecommencer => "Restart all",
        TrKey::BtnConfirmerToutRecommencer => "Confirm restart all",
```

`src/i18n/es.rs` :

```rust
        TrKey::BtnToutRecommencer => "Reiniciar todo",
        TrKey::BtnConfirmerToutRecommencer => "Confirmar reiniciar todo",
```

`src/i18n/pt.rs` :

```rust
        TrKey::BtnToutRecommencer => "Recomeçar tudo",
        TrKey::BtnConfirmerToutRecommencer => "Confirmar recomeçar tudo",
```

`src/i18n/zh.rs` :

```rust
        TrKey::BtnToutRecommencer => "全部重新开始",
        TrKey::BtnConfirmerToutRecommencer => "确认全部重新开始",
```

`src/i18n/hi.rs` :

```rust
        TrKey::BtnToutRecommencer => "सभी पुनः आरंभ करें",
        TrKey::BtnConfirmerToutRecommencer => "सभी पुनः आरंभ की पुष्टि करें",
```

- [ ] **Step 4: Relancer le test i18n**

Run: `cargo test --locked traductions_non_vides -- --nocapture`

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/i18n/
git commit -m "i18n: Tout recommencer / Confirmer tout recommencer"
```

---

### Task 4: `action_reset_cycle` désarme le drapeau

**Files:**
- Modify: `src/ui.rs`

- [ ] **Step 1: Désarmer dans l’action métier**

Dans `action_reset_cycle`, après `self.interface.cycle_epuise = false;` (ou en fin de fonction, comme `action_tout_retirer` désarme `confirm_remove_all`) :

```rust
        self.interface.confirm_reset_all = false;
```

Le pied et le CTA d’épuisement appellent déjà cette fonction : `false` est un no-op s’ils n’avaient pas armé le drapeau.

- [ ] **Step 2: Compiler**

Run: `cargo test --locked armer_tout -- --nocapture`

Expected: PASS (régression exclusion + compile `ui.rs`).

- [ ] **Step 3: Commit**

```bash
git add src/ui.rs
git commit -m "fix(ui): action_reset_cycle ferme la confirmation Dossiers"
```

---

### Task 5: Toolbar Dossiers

**Files:**
- Modify: `src/ui_central.rs`

- [ ] **Step 1: Remplacer la 2ᵉ ligne 2×2 par Filtrer pleine largeur + ligne 3**

`total_vues` existe déjà plus haut dans `ui_gestion_dossiers`. Remplacer le bloc commenté `Toolbar 2x2 : Ligne 2 (Filtrer / Tout supprimer)` (environ L119–L175) par :

```rust
        // Ligne 2 : Filtrer, pleine largeur. La confirmation n'est jamais un
        // remplacement de cette ligne (même règle P1-8 que Tout supprimer).
        {
            let w = ui.available_width();
            let label_filtrer = egui::RichText::new(tr(self.interface.lang, TrKey::BtnFiltrer))
                .color(egui::Color32::WHITE);
            if button_utility_sized(ui, label_filtrer, w).clicked() {
                self.interface.show_filter = !self.interface.show_filter;
            }
        }

        ui.add_space(SPACING_XS);

        // Ligne 3 : Tout recommencer | Tout supprimer.
        {
            let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
            ui.horizontal(|ui| {
                ui.add_enabled_ui(
                    tout_recommencer_actif(n_dossiers, total_vues),
                    |ui| {
                        if button_neutral_sized(
                            ui,
                            tr(self.interface.lang, TrKey::BtnToutRecommencer),
                            w,
                            BTN_H_MD,
                        )
                        .clicked()
                        {
                            self.interface.armer_confirm_tout_recommencer();
                        }
                    },
                );
                ui.add_enabled_ui(!self.config.folders.is_empty(), |ui| {
                    if button_neutral_sized(
                        ui,
                        egui::RichText::new(tr(self.interface.lang, TrKey::BtnToutSupprimer))
                            .color(COLOR_ERROR),
                        w,
                        BTN_H_MD,
                    )
                    .clicked()
                    {
                        self.interface.armer_confirm_tout_retirer();
                    }
                });
            });
        }

        if confirmation_reset_visible(
            self.interface.confirm_reset_all,
            self.config.folders.len(),
            total_vues,
        ) {
            ui.add_space(SPACING_XS);
            let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
            ui.horizontal(|ui| {
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(
                        self.interface.lang,
                        TrKey::BtnConfirmerToutRecommencer,
                    ))
                    .color(egui::Color32::LIGHT_RED),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.action_reset_cycle();
                }
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(self.interface.lang, TrKey::BtnAnnuler))
                        .color(COLOR_ERROR),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.interface.confirm_reset_all = false;
                }
            });
        } else if crate::ui_parametres::confirmation_retrait_visible(
            self.interface.confirm_remove_all,
            self.config.folders.len(),
        ) {
            ui.add_space(SPACING_XS);
            let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
            ui.horizontal(|ui| {
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(self.interface.lang, TrKey::BtnConfirmerRetraitTout))
                        .color(egui::Color32::LIGHT_RED),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.action_tout_retirer();
                }
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(self.interface.lang, TrKey::BtnAnnuler))
                        .color(COLOR_ERROR),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    self.interface.confirm_remove_all = false;
                }
            });
        }
```

En tête de `ui_gestion_dossiers`, importer les helpers. Le fichier utilise déjà `crate::ui_parametres::confirmation_retrait_visible` en chemin complet : ajouter à côté, en haut du fichier ou en local :

```rust
use crate::ui_parametres::{
    confirmation_reset_visible, confirmation_retrait_visible, tout_recommencer_actif,
};
```

et exporter depuis `src/ui_parametres/mod.rs` :

```rust
pub(crate) use dossiers::{
    confirmation_reset_visible, confirmation_retrait_visible, tout_recommencer_actif,
};
```

(remplacer l’export actuel `pub(crate) use dossiers::confirmation_retrait_visible;`.)

Retirer le `crate::ui_parametres::confirmation_retrait_visible` dupliqué dans le `else if` si l’import est en place.

- [ ] **Step 2: Compiler + tests dossiers / i18n**

Run: `cargo test --locked confirmation_reset -- --nocapture`

Run: `cargo test --locked armer_tout -- --nocapture`

Expected: PASS. Compile de `ui_central.rs` sans warning nouveau.

- [ ] **Step 3: Recette manuelle (humain ou session UI)**

Onglet Paramètres → Dossiers, bibliothèque avec vues :

1. Tout recommencer actif ; clic → rangée Confirmer tout recommencer / Annuler ; Filtrer toujours là.
2. Confirmer → compteurs 0/N, statut Cycle réinitialisé, bouton grisé, rangée disparue.
3. Annuler (autre essai) → rangée disparue, vues inchangées.
4. Armer Tout recommencer puis Tout supprimer → seule la confirmation retrait reste.
5. Pied **Réinitialiser le cycle** (hors Paramètres) inchangé, sans confirmation.

- [ ] **Step 4: Commit**

```bash
git add src/ui_central.rs src/ui_parametres/mod.rs
git commit -m "feat(dossiers): Tout recommencer confirmé à côté de Tout supprimer"
```

---

### Task 6: Doc design system

**Files:**
- Modify: `docs/DESIGN.md`

- [ ] **Step 1: Une ligne dans le tableau Paramètres**

Remplacer la cellule Dossiers :

```markdown
| Dossiers | Sources, filtre, tri, compteurs, Recommencer, Tout recommencer |
```

- [ ] **Step 2: Commit**

```bash
git add docs/DESIGN.md docs/archive/superpowers/specs/2026-09-12-tout-recommencer-dossiers-design.md docs/archive/superpowers/plans/2026-09-12-tout-recommencer-dossiers.md
git commit -m "docs: Tout recommencer dans l'onglet Dossiers"
```

(Inclure spec + plan s’ils ne sont pas encore commités.)

---

## Couverture spec

| Exigence spec | Tâche |
|---|---|
| Même effet que Réinitialiser le cycle | 4 + 5 (`action_reset_cycle`) |
| Confirmation in-place | 2 + 5 |
| Layout B (Filtrer pleine largeur, ligne 3) | 5 |
| Grisé si 0 vue / 0 dossier | 1 + 5 |
| Dossiers seulement | fichiers « Ne pas toucher » |
| Un seul mode de confirmation | 2 |
| i18n 6 langues | 3 |
| Tests purs + manuel | 1, 2, 5 |
| Filtrer reste pendant confirmation | 5 (P1-8 inchangé) |
