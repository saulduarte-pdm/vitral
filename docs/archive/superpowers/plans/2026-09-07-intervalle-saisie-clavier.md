# Saisie intervalle au clavier Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cliquer `N s` dans le pied INTERVALLE (compact et étendu) ouvre un champ ; Entrée persiste, Échap annule, les ± restent.

**Architecture:** Décision pure `fin_saisie` dans un nouveau module `src/ui_bas/intervalle.rs`. Flag `saisie_intervalle` sur `InterfaceState`. `bump_interval` commite le brouillon avant le delta. Widget partagé posé depuis `bande_pied` et `cadre_intervalle`. `ui_champ_intervalle` / `largeur_champ_intervalle` (`ui.rs`) sont **supprimés** dans le dernier commit s'ils n'ont plus d'appelant.

**Tech Stack:** Rust, egui `TextEdit`, `MIN_INTERVAL_SECS` (`src/config.rs`).

**Spec:** `docs/specs/2026-09-07-intervalle-saisie-clavier.md`

**Statut :** **livré** (2026-09-07). Ne pas ré-exécuter.

**Coordinateur :** `docs/archive/superpowers/plans/2026-09-07-backlog-cinq-entrees.md` (P1, **fait**)

---

## Fichiers

| Fichier | Rôle |
|---|---|
| `src/ui_bas/intervalle.rs` | **Créer.** `FinSaisie`, `fin_saisie`, `bump_interval` (déplacé), widget `valeur_ou_champ` |
| `src/ui_bas/mod.rs` | `mod intervalle;` |
| `src/ui_bas/compact.rs` | Retirer `bump_interval` / `intervalle_apres_delta` ; `bande_pied` appelle le widget |
| `src/ui_bas/etendu.rs` | `cadre_intervalle` appelle le même widget |
| `src/app_interface.rs` | Champ `saisie_intervalle: bool` + `interface_minimal` |
| `src/main.rs` | Init `saisie_intervalle: false` |
| `src/app_update/tests_support.rs` | Idem |
| `src/ui.rs` | Supprimer `ui_champ_intervalle` et `largeur_champ_intervalle` une fois sans appelant |

Hors périmètre : `MIN_INTERVAL_SECS`, `ui_bas/pied.rs`, Paramètres, presets.

---

### Task 1: `fin_saisie` (fonction pure)

**Files:**
- Create: `src/ui_bas/intervalle.rs`
- Modify: `src/ui_bas/mod.rs` (ajouter `mod intervalle;` après `mod compact;`)

- [ ] **Step 1: Write the failing tests**

Créer `src/ui_bas/intervalle.rs` :

```rust
//! Saisie clavier de l'intervalle dans le pied compact / étendu.
//!
//! La décision (valider / annuler) est pure et testée sans egui.
//! Le widget vit dans ce module pour ne pas grossir `compact.rs`.

use crate::config::MIN_INTERVAL_SECS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui_bas) enum FinSaisie {
    Valider(u64),
    Annuler,
}

/// Parse le brouillon. `"0"` et toute valeur < `min` → `Valider(min)`.
/// Vide / non numérique → `Annuler` (l'appelant resynchronise sur `actuel`).
pub(in crate::ui_bas) fn fin_saisie(brouillon: &str, _actuel: u64, min: u64) -> FinSaisie {
    match brouillon.trim().parse::<u64>() {
        Ok(v) => FinSaisie::Valider(v.max(min)),
        Err(_) => FinSaisie::Annuler,
    }
}

#[cfg(test)]
mod fin_saisie_tests {
    use super::{fin_saisie, FinSaisie};

    #[test]
    fn quarante_cinq_valide() {
        assert_eq!(fin_saisie("45", 300, 1), FinSaisie::Valider(45));
    }

    #[test]
    fn zero_clamp_au_plancher() {
        assert_eq!(fin_saisie("0", 300, 1), FinSaisie::Valider(1));
    }

    #[test]
    fn lettres_annulent() {
        assert_eq!(fin_saisie("abc", 300, 1), FinSaisie::Annuler);
    }

    #[test]
    fn vide_annule() {
        assert_eq!(fin_saisie("", 12, 1), FinSaisie::Annuler);
    }

    #[test]
    fn espaces_autour_d_un_nombre() {
        assert_eq!(fin_saisie("  8  ", 300, 1), FinSaisie::Valider(8));
    }
}
```

Dans `src/ui_bas/mod.rs`, après `mod compact;` :

```rust
mod intervalle;
```

- [ ] **Step 2: Run tests to verify they fail**

Si le fichier n'est pas encore dans `mod.rs`, le test n'est pas compilé. Après le `mod`, lancer :

Run: `cargo test --lib fin_saisie -- --nocapture`

Expected: PASS (la fonction est dans le même fichier que les tests — TDD : coller d'abord uniquement le module `fin_saisie_tests` et `enum`/`fn` en `unimplemented!()` / `todo!()`).

Variante TDD stricte : dans le step 1, le corps de `fin_saisie` est `todo!()`. Alors :

Expected: FAIL `not yet implemented`

- [ ] **Step 3: Write minimal implementation**

Corps ci-dessus (`parse` + `max(min)`).

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib fin_saisie -- --nocapture`

Expected: PASS, 5 tests.

- [ ] **Step 5: Commit**

```bash
git add src/ui_bas/intervalle.rs src/ui_bas/mod.rs
git commit -m "$(cat <<'EOF'
feat: décider la saisie d'intervalle (valider / annuler)

EOF
)"
```

Sur PowerShell Windows, passer le message en `-m "feat: décider la saisie d'intervalle (valider / annuler)"`.

---

### Task 2: Flag `saisie_intervalle` + `bump_interval` qui commit le brouillon

**Files:**
- Modify: `src/app_interface.rs` (champ + `interface_minimal` ~L556)
- Modify: `src/main.rs` (~L258, à côté de `confirm_historique_memoire`)
- Modify: `src/app_update/tests_support.rs` (~L124)
- Modify: `src/ui_bas/intervalle.rs` (déplacer `intervalle_apres_delta` et `bump_interval` depuis `compact.rs`)
- Modify: `src/ui_bas/compact.rs` (re-exporter ou `use super::intervalle::bump_interval`)
- Modify: `src/ui_bas/etendu.rs` (`use` déjà `bump_interval` depuis compact — pointer vers `intervalle`)

- [ ] **Step 1: Write the failing test**

Ajouter dans `src/ui_bas/intervalle.rs` :

```rust
pub(in crate::ui_bas) fn intervalle_apres_delta(actuel: u64, delta: i64) -> u64 {
    (actuel as i64 + delta).max(MIN_INTERVAL_SECS as i64) as u64
}

/// Si une saisie est ouverte : commit le brouillon (parse OK) ou l'ignore (KO),
/// puis applique `delta` sur `interval_secs` persisté.
pub(in crate::ui_bas) fn appliquer_delta_apres_saisie(
    saisie_ouverte: bool,
    brouillon: &str,
    actuel: u64,
    delta: i64,
    min: u64,
) -> (u64, bool) {
    let base = if saisie_ouverte {
        match fin_saisie(brouillon, actuel, min) {
            FinSaisie::Valider(v) => v,
            FinSaisie::Annuler => actuel,
        }
    } else {
        actuel
    };
    (intervalle_apres_delta(base, delta), false)
}

#[cfg(test)]
mod bump_pendant_saisie_tests {
    use super::appliquer_delta_apres_saisie;

    #[test]
    fn plus_pendant_saisie_valide_commit_puis_bump() {
        let (v, ouverte) = appliquer_delta_apres_saisie(true, "12", 300, 1, 1);
        assert_eq!(v, 13);
        assert!(!ouverte);
    }

    #[test]
    fn plus_pendant_saisie_invalide_ignore_le_brouillon() {
        let (v, ouverte) = appliquer_delta_apres_saisie(true, "abc", 300, 1, 1);
        assert_eq!(v, 301);
        assert!(!ouverte);
    }

    #[test]
    fn plus_sans_saisie_bump_seulement() {
        let (v, ouverte) = appliquer_delta_apres_saisie(false, "999", 10, -1, 1);
        assert_eq!(v, 9);
        assert!(!ouverte);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --lib appliquer_delta_apres_saisie -- --nocapture`

Expected: FAIL si la fonction n'existe pas encore ; sinon écrire d'abord `todo!()`.

- [ ] **Step 3: Implement flag + câbler `bump_interval`**

Dans `InterfaceState` (`src/app_interface.rs`), après `confirm_historique_memoire` :

```rust
    /// Clic sur `N s` dans le pied : le TextEdit d'intervalle a le focus.
    /// Non persisté. Échap / blur / Entrée le remet à false.
    pub(crate) saisie_intervalle: bool,
```

Trois inits à `false` : `src/main.rs`, `src/app_update/tests_support.rs`, `interface_minimal` dans `src/app_interface.rs`.

Déplacer `intervalle_apres_delta` hors de `compact.rs` vers `intervalle.rs`. Remplacer `bump_interval` dans `compact.rs` par :

```rust
pub(in crate::ui_bas) fn bump_interval(app: &mut App, delta: i64) {
    let (v, ouverte) = super::intervalle::appliquer_delta_apres_saisie(
        app.interface.saisie_intervalle,
        &app.rotation.interval_input,
        app.config.interval_secs,
        delta,
        MIN_INTERVAL_SECS,
    );
    app.interface.saisie_intervalle = ouverte;
    app.config.interval_secs = v;
    app.rotation.interval_input = v.to_string();
    app.persist();
}
```

`etendu.rs` continue d'appeler `bump_interval` (déjà importé depuis compact) — laisser l'import, ou `use super::intervalle` si tu déplaces aussi `bump_interval` dans `intervalle.rs`. Préférer **un seul** `bump_interval` dans `intervalle.rs` et `use super::intervalle::bump_interval` dans compact + étendu.

- [ ] **Step 4: Run tests**

Run: `cargo test --lib fin_saisie -- --nocapture`  
Run: `cargo test --lib appliquer_delta_apres_saisie -- --nocapture`  
Run: `cargo test --lib intervalle_apres_delta -- --nocapture`

Expected: PASS. Si un test compact importait `intervalle_apres_delta` depuis compact, mettre à jour le `use`.

- [ ] **Step 5: Commit**

```bash
git add src/ui_bas/intervalle.rs src/ui_bas/compact.rs src/ui_bas/etendu.rs src/app_interface.rs src/main.rs src/app_update/tests_support.rs
git commit -m "feat: committer le brouillon d'intervalle avant un ±"
```

---

### Task 3: Widget clic → TextEdit (compact + étendu)

**Files:**
- Modify: `src/ui_bas/intervalle.rs` (fonction `poser_valeur`)
- Modify: `src/ui_bas/compact.rs` `bande_pied` (~L874–L880) : remplacer `texte_median(..., &valeur, ...)` par `poser_valeur`
- Modify: `src/ui_bas/etendu.rs` `cadre_intervalle` (~L187–L194) : idem

- [ ] **Step 1: Write the layout guard test** (déjà l'esprit de `transport_tient_dans_le_compact`)

Dans `src/ui_bas/intervalle.rs` :

```rust
#[cfg(test)]
mod encombrement_tests {
    use crate::ds::{COMPACT_W, largeur_valeur_intervalle, PASTILLE_INTERVALLE_W};

    #[test]
    fn champ_intervalle_a_une_largeur_minimale_cliquable() {
        assert_eq!(largeur_valeur_intervalle(0.0), PASTILLE_INTERVALLE_W);
        assert!(PASTILLE_INTERVALLE_W >= 38.0);
        assert!(COMPACT_W >= 480.0);
    }
}
```

- [ ] **Step 2: Run test**

Run: `cargo test --lib champ_intervalle_a_une_largeur_minimale -- --nocapture`

Expected: PASS (constantes déjà là). C'est un garde-fou, pas un fail-first.

- [ ] **Step 3: Widget**

`texte_median` (`compact.rs` ~L1032) alloue `Sense::hover()` et ne renvoie rien. Ne pas l'utiliser pour la valeur cliquable. Allouer `Sense::click()` à la même hauteur `hauteur` (`PIED_H` / `PIED_ETENDU_H` inchangées).

```rust
use crate::config::MIN_INTERVAL_SECS;
use crate::ds::{largeur_valeur_intervalle, FONT_MONO_SMALL, PASTILLE_INTERVALLE_W};
use crate::i18n::{tr, TrKey};
use crate::App;

pub(in crate::ui_bas) fn poser_valeur(app: &mut App, ui: &mut egui::Ui, hauteur: f32) {
    let n = app.config.interval_secs;
    let suffixe = tr(app.interface.lang, TrKey::LabelSecondes);
    if app.interface.saisie_intervalle {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            app.rotation.interval_input = n.to_string();
            app.interface.saisie_intervalle = false;
            return;
        }
        let galley_w = ui.fonts(|f| {
            f.layout_no_wrap(
                app.rotation.interval_input.clone(),
                egui::FontId::monospace(FONT_MONO_SMALL),
                egui::Color32::WHITE,
            )
            .size()
            .x
        });
        let field_w = largeur_valeur_intervalle(galley_w).max(PASTILLE_INTERVALLE_W);
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.rotation.interval_input)
                .desired_width(field_w)
                .font(egui::FontId::monospace(FONT_MONO_SMALL))
                .margin(egui::Margin::symmetric(5.0, 0.0))
                .horizontal_align(egui::Align::Center),
        );
        if !resp.has_focus() {
            resp.request_focus();
        }
        let entree = ui.input(|i| i.key_pressed(egui::Key::Enter));
        if entree || resp.lost_focus() {
            match fin_saisie(&app.rotation.interval_input, n, MIN_INTERVAL_SECS) {
                FinSaisie::Valider(v) => {
                    app.config.interval_secs = v;
                    app.persist();
                }
                FinSaisie::Annuler => {}
            }
            app.rotation.interval_input = app.config.interval_secs.to_string();
            app.interface.saisie_intervalle = false;
        }
    } else {
        let valeur = format!("{n} {suffixe}");
        let font = egui::FontId::monospace(FONT_MONO_SMALL);
        let couleur = ui.visuals().text_color();
        let galley = ui.fonts(|f| f.layout_no_wrap(valeur.clone(), font, couleur));
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(galley.size().x + 4.0, hauteur),
            egui::Sense::click(),
        );
        let pos = egui::pos2(rect.left() + 2.0, rect.center().y - FONT_MONO_SMALL * 0.5);
        ui.painter().galley(pos, galley, couleur);
        if resp.clicked() {
            app.rotation.interval_input = n.to_string();
            app.interface.saisie_intervalle = true;
        }
    }
}
```

Échap : uniquement dans la branche `saisie_intervalle` (ne ferme ni revue ni flyout).

Dans `bande_pied` et `cadre_intervalle`, remplacer uniquement le `texte_median` de `valeur`, pas le label `TitreIntervalle` ni les ±.

- [ ] **Step 4: Compile + tests**

Run: `cargo test --lib -- --nocapture`

Expected: PASS. Corriger `texte_median` signature si le compilateur se plaint.

- [ ] **Step 5: Recette manuelle puis commit**

Recette (binaire **recompilé**) :

1. Compact : clic `300 s` → taper `12` → Entrée → ± autour de 12.
2. Échap au milieu de `99` → retour à 12, pas de persist.
3. Étendu : même valeur.
4. ± pendant le champ : brouillon valide puis bump.
5. Suffixe `s` / `秒` hors du champ.

```bash
git add src/ui_bas/intervalle.rs src/ui_bas/compact.rs src/ui_bas/etendu.rs
git commit -m "feat: taper l'intervalle au clic sur le chiffre"
```

---

### Task 4: Retirer `ui_champ_intervalle` mort

**Files:**
- Modify: `src/ui.rs` — supprimer `largeur_champ_intervalle` et `ui_champ_intervalle` (~L316–L352) et leurs `#[allow(dead_code)]`

- [ ] **Step 1: Grep**

Run: `rg "ui_champ_intervalle|largeur_champ_intervalle" src`

Expected: uniquement `src/ui.rs`. S'il reste un appelant, **ne pas** supprimer.

- [ ] **Step 2: Delete the two functions**

- [ ] **Step 3: Clippy**

Run: `cargo clippy --all-targets -- -D warnings`

Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add src/ui.rs
git commit -m "chore: retirer le champ intervalle Paramètres devenu mort"
```

---

## Recette P1 (globale)

- [ ] Compact + étendu, 6 langues, plancher 1 s, Échap, ±, persist `config.json`.
- [ ] `docs/UI.md` : une ligne sous Pied — « le chiffre `N s` est éditable ».
