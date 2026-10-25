# Liste d'amorce au prochain démarrage Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** À l'arrêt, compact et étendu montrent les fichiers d'amorce posables (une ligne par écran), sans toucher au moteur de pose.

**Architecture:** Helper pur `lignes_amorce` qui délègue à `amorce::lot_utilisable`. UI dans `src/ui_bas/amorce_ui.rs` (plafond 800 : ne pas gonfler `compact.rs`). Insertion après `ligne_message`, avant transport (compact) / onglets (étendu). Images seulement, badge IMG.

**Tech Stack:** Rust, `amorce::lot_utilisable` existant, `badge_type_chip`, `label_elide_px`.

**Spec:** `docs/specs/2026-09-07-liste-amorce-premier-fond.md`

**Statut :** **livré** lot 1 (2026-09-07). Ne pas ré-exécuter. Lot 2 (logs) gelé.

**Coordinateur :** P2 lot 1 **fait**.

Hors périmètre : `amorce::calculer`, `persist_state`, `executer_bascule`, scan, vidéos en amorce, miniatures, lot 2 diagnostic.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| `src/ui_bas/amorce_ui.rs` | **Créer.** `LigneAmorce`, `lignes_amorce`, `poser` |
| `src/ui_bas/mod.rs` | `mod amorce_ui;` |
| `src/ui_bas/compact.rs` | `poser` : après `ligne_message`, `amorce_ui::poser` |
| `src/ui_bas/etendu.rs` | `poser_central` : après `ligne_message`, `amorce_ui::poser` |
| `src/i18n/mod.rs` | `TrKey::AmorceProchain` + `ALL` |
| `src/i18n/{fr,en,es,pt,hi,zh}.rs` | Traductions |

Ne pas modifier : `src/amorce.rs`, `src/app_update/bascule.rs`, `src/state.rs`.

---

### Task 1: `lignes_amorce` (pur)

**Files:**
- Create: `src/ui_bas/amorce_ui.rs`
- Modify: `src/ui_bas/mod.rs`

- [ ] **Step 1: Write the failing tests**

```rust
//! Affichage de l'amorce persistée (prochain démarrage), sans poser de fond.

use crate::amorce;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::ui_bas) struct LigneAmorce {
    pub ecran_affiche: usize,
    pub nom: String,
    pub chemin_tooltip: String,
}

pub(in crate::ui_bas) fn lignes_amorce(
    amorce: &[PathBuf],
    ecrans: &[usize],
    existe: &dyn Fn(&Path) -> bool,
    running: bool,
    dossiers_vides: bool,
) -> Vec<LigneAmorce> {
    if running || dossiers_vides {
        return Vec::new();
    }
    amorce::lot_utilisable(amorce, ecrans, existe)
        .into_iter()
        .map(|(ecran, path)| LigneAmorce {
            ecran_affiche: ecran + 1,
            nom: path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            chemin_tooltip: path.display().to_string(),
        })
        .collect()
}

#[cfg(test)]
mod lignes_amorce_tests {
    use super::{lignes_amorce, LigneAmorce};
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn vide_si_rotation_en_cours() {
        let lot = lignes_amorce(&[p("a.jpg")], &[0], &|_| true, true, false);
        assert!(lot.is_empty());
    }

    #[test]
    fn vide_si_aucun_dossier() {
        let lot = lignes_amorce(&[p("a.jpg")], &[0], &|_| true, false, true);
        assert!(lot.is_empty());
    }

    #[test]
    fn vide_si_lot_utilisable_vide() {
        let lot = lignes_amorce(&[], &[0, 1], &|_| true, false, false);
        assert!(lot.is_empty());
    }

    #[test]
    fn deux_ecrans_deux_images() {
        let lot = lignes_amorce(
            &[p("C:/photos/coucher-soleil.jpg"), p("C:/photos/foret.webp")],
            &[0, 1],
            &|_| true,
            false,
            false,
        );
        assert_eq!(
            lot,
            vec![
                LigneAmorce {
                    ecran_affiche: 1,
                    nom: "coucher-soleil.jpg".into(),
                    chemin_tooltip: "C:/photos/coucher-soleil.jpg".into(),
                },
                LigneAmorce {
                    ecran_affiche: 2,
                    nom: "foret.webp".into(),
                    chemin_tooltip: "C:/photos/foret.webp".into(),
                },
            ]
        );
    }

    #[test]
    fn video_ecartee_comme_lot_utilisable() {
        let lot = lignes_amorce(
            &[p("v.mp4"), p("a.jpg")],
            &[0, 1],
            &|_| true,
            false,
            false,
        );
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].nom, "a.jpg");
        assert_eq!(lot[0].ecran_affiche, 1);
    }

    #[test]
    fn fichier_absent_ecarte() {
        let lot = lignes_amorce(
            &[p("manquant.jpg"), p("ok.jpg")],
            &[0, 1],
            &|path| path.ends_with("ok.jpg"),
            false,
            false,
        );
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].nom, "ok.jpg");
        assert_eq!(lot[0].ecran_affiche, 1);
    }
}
```

TDD : coller d'abord les tests + `fn lignes_amorce(...) { todo!() }`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --lib lignes_amorce -- --nocapture`

Expected: FAIL `not yet implemented`

- [ ] **Step 3: Implement** (corps ci-dessus, délégation à `lot_utilisable` **sans** re-filtrer les vidéos).

- [ ] **Step 4: Run tests**

Run: `cargo test --lib lignes_amorce -- --nocapture`

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/ui_bas/amorce_ui.rs src/ui_bas/mod.rs
git commit -m "feat: lister l'amorce posable pour l'UI (sans pose)"
```

---

### Task 2: Clé i18n `AmorceProchain`

**Files:**
- Modify: `src/i18n/mod.rs` — enum après `LabelSecondes` (~L130) ; `ALL` après `TrKey::LabelSecondes` (~L441)
- Modify: six fichiers langue

- [ ] **Step 1: Add enum + ALL (tests i18n vont échouer tant que les 6 match arms manquent)**

```rust
    AmorceProchain,
```

Dans `TrKey::ALL` :

```rust
        TrKey::AmorceProchain,
```

Traductions :

| Fichier | Chaîne |
|---|---|
| `src/i18n/fr.rs` | `"Prochain démarrage"` |
| `src/i18n/en.rs` | `"Next startup"` |
| `src/i18n/es.rs` | `"Próximo arranque"` |
| `src/i18n/pt.rs` | `"Próxima inicialização"` |
| `src/i18n/hi.rs` | `"अगला स्टार्टअप"` |
| `src/i18n/zh.rs` | `"下次启动"` |

Chaque `match` `TrKey` doit avoir le bras, collé après `LabelSecondes`.

- [ ] **Step 2: Run i18n tests**

Run: `cargo test --lib aucune_traduction_vide -- --nocapture`

Expected: PASS.

- [ ] **Step 3: Commit**

```bash
git add src/i18n/mod.rs src/i18n/fr.rs src/i18n/en.rs src/i18n/es.rs src/i18n/pt.rs src/i18n/hi.rs src/i18n/zh.rs
git commit -m "feat(i18n): titre Prochain démarrage (amorce)"
```

---

### Task 3: Poser le bloc UI

**Files:**
- Modify: `src/ui_bas/amorce_ui.rs` (`poser`)
- Modify: `src/ui_bas/compact.rs` `poser` après `super::ligne_message` (~L67–L69)
- Modify: `src/ui_bas/etendu.rs` `poser_central` après `super::ligne_message` (~L213–L216)

- [ ] **Step 1: Widget**

```rust
use crate::ds::{badge_type_chip, bande_surface, label_elide_px, libelle_capitale, SPACING_XS};
use crate::i18n::{tr, TrKey};
use crate::App;

pub(in crate::ui_bas) fn poser(app: &mut App, ui: &mut egui::Ui, ecrans_actifs: &[usize]) {
    let lignes = lignes_amorce(
        &app.state.amorce,
        ecrans_actifs,
        &|p| p.exists(),
        app.rotation.running,
        app.config.folders.is_empty(),
    );
    if lignes.is_empty() {
        return;
    }
    let lang = app.interface.lang;
    ui.add_space(SPACING_XS);
    bande_surface(ui, |ui| {
        libelle_capitale(
            ui,
            tr(lang, TrKey::AmorceProchain),
            ui.visuals().weak_text_color(),
        );
        for ligne in &lignes {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("M{}", ligne.ecran_affiche))
                        .monospace()
                        .size(crate::ds::FONT_MONO_SMALL),
                );
                badge_type_chip(ui, tr(lang, TrKey::LabelImg), false);
                label_elide_px(ui, &ligne.nom, &ligne.chemin_tooltip);
            });
        }
    });
}
```

Vérifier le libellé IMG : dans `compact.rs` le badge utilise déjà un `&str` `"IMG"` / clé i18n existante (`FiltreImages` est trop long). Reprendre **exactement** le texte passé aujourd'hui à `badge_type_chip` dans `puits_un_ecran` (`src/ui_bas/compact.rs` ~L501).

`bande_surface` / `libelle_capitale` : mêmes helpers que `bande_statut`. Si `bande_surface` n'est pas `pub(crate)`, dupliquer un `egui::Frame` surface identique plutôt que de changer la visibilité sans besoin.

- [ ] **Step 2: Brancher compact**

Dans `compact::poser`, après `super::ligne_message(app, ui);` :

```rust
    super::amorce_ui::poser(app, ui, ecrans_actifs);
```

Ne pas poser dans `etat_vide` (folders vides → `lignes_amorce` déjà vide).

- [ ] **Step 3: Brancher étendu**

Dans `poser_central`, `ecrans_actifs` n'est pas passé aujourd'hui. Lire `app.media.ecrans_actifs` (déjà rafraîchi par `ui_panneau_bas` la même frame **ou** appeler `app.rafraichir_ecrans_actifs()` en tête de `poser_central` si le central peut s'afficher sans le pied — il s'affiche ensemble). Utiliser `&app.media.ecrans_actifs.clone()` pour casser l'emprunt, comme `ui_panneau_bas`.

```rust
            let ecrans = app.media.ecrans_actifs.clone();
            bande_statut(app, ui);
            super::ligne_message(app, ui);
            super::amorce_ui::poser(app, ui, &ecrans);
```

- [ ] **Step 4: Tests + clippy**

Run: `cargo test --lib lignes_amorce -- --nocapture`  
Run: `cargo test --lib aucune_traduction_vide -- --nocapture`  
Run: `cargo clippy --all-targets -- -D warnings`

Expected: PASS. Hauteur compact : l'auto-resize `mise_en_page` doit absorber le bloc (pas de hauteur magique).

- [ ] **Step 5: Recette puis commit**

Recette :

1. Bi-écran, rotation arrêtée, `state.amorce` valide → 2 lignes M1/M2 IMG + nom, compact **et** étendu.
2. Démarrer → le bloc disparaît.
3. Arrêter → le bloc revient.
4. Amorce vide / fichiers morts → aucun titre.
5. Tooltip = chemin complet.

```bash
git add src/ui_bas/amorce_ui.rs src/ui_bas/compact.rs src/ui_bas/etendu.rs
git commit -m "feat: afficher l'amorce sous la bande statut à l'arrêt"
```

- [ ] **Step 6: `docs/UI.md`**

Ajouter sous Bande statut :

```
À l'arrêt, si une amorce posable existe : bloc « Prochain démarrage »
(une ligne `Mn IMG fichier` par écran). Disparaît dès que la rotation tourne.
```

```bash
git add docs/UI.md
git commit -m "docs(UI): bloc amorce à l'arrêt"
```

---

## Lot 2 (ne pas faire dans cette PR)

Journal `diag::log` à la bascule Démarrer : `amorce.len()`, lot utilisable, `exists`, durées. Seulement si le ressenti reste mauvais.
