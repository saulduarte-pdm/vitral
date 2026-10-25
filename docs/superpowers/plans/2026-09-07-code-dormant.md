# Code dormant Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rebrancher « Effacer l'historique de session », puis (plus tard) arrêter le chargement stitch et retirer les modules UI morts — sans chasse aux jetons DS.

**Architecture:** Lot 1 = produit (étendu, filtre TOUT). Lots 2–3 = nettoyage après P1/P2. Lot 4 = jamais dans ce plan (destylisation `docs/PLAN.md`).

**Tech Stack:** Rust, egui, clés i18n orphelines `EffacerHistorique*`.

**Spec:** `docs/specs/2026-09-07-code-dormant.md`

**Coordinateur :** P3 lot 1 **fait** (`daf750f`). Tasks 3–4 du plan (stitch / modules) largement faites via audit P2.1 — ne pas recréer `pied.rs` / stitch live. Restent `prolonger::poser` et `assets/stitch/*` (gel). Task 5 (jetons) : ne pas faire.

---

## Fichiers (lot 1)

| Fichier | Rôle |
|---|---|
| `src/historique_session.rs` | Retirer `#[allow(dead_code)]` sur `vider` |
| `src/app_interface.rs` | `confirm_effacer_session: bool` |
| `src/main.rs`, `src/app_update/tests_support.rs` | Init `false` |
| `src/ui_bas/etendu.rs` | Bouton + confirmation in-place dans `bande_onglets` |

Ne pas réutiliser `BtnEffacerHistorique` (Avancé / `historique_memoire`).

---

### Task 1: Garde « vider ne sérialise pas »

**Files:**
- Modify: `src/historique_session.rs` (test déjà `vidage` ~L126 ; ajouter test JSON)

- [ ] **Step 1: Write the failing test**

Après `fn vidage` dans `src/historique_session.rs` :

```rust
    #[test]
    fn vider_ne_touche_pas_state_json() {
        let mut session = HistoriqueSession::default();
        session.pousser(0, p("a.jpg"), 1);
        session.vider();
        let state = crate::state::State::default();
        let json = serde_json::to_string(&state).unwrap();
        assert!(!json.contains("historique_session"));
        assert!(session.entrees.is_empty());
    }
```

C'est redondant avec `session_absente_de_state_json` ; il documente l'invariant du bouton. Il doit **compiler** tout de suite.

- [ ] **Step 2: Run**

Run: `cargo test --lib vider -- --nocapture`

Expected: PASS (`vidage` + nouveau test).

- [ ] **Step 3: Retirer `#[allow(dead_code)]` sur `vider`**

Le clippy va échouer jusqu'à l'appelant UI (task 2). **Ne pas** clippy `-D warnings` avant la task 2. Commit avec la task 2.

---

### Task 2: Bouton + confirmation in-place (filtre TOUT)

**Files:**
- Modify: `src/app_interface.rs` — après `confirm_historique_memoire` :

```rust
    /// Confirmation in-place « Effacer l'historique de session » (vue étendue, filtre TOUT).
    /// Non persisté. N'écrit pas `state.json`.
    pub(crate) confirm_effacer_session: bool,
```

Inits `false` : `main.rs`, `tests_support.rs`, `interface_minimal`.

- Modify: `src/ui_bas/etendu.rs` `bande_onglets` (~L316–L325)

Aujourd'hui : si `journal_actif`, bouton `BtnEffacerJournal`.

Ajouter **à côté**, exclusif :

```rust
                let tout_actif = app.interface.filtre_etendu == FiltreEtendu::Tout;
                if tout_actif {
                    if app.interface.confirm_effacer_session {
                        ui.label(
                            egui::RichText::new(tr(lang, TrKey::EffacerHistoriqueTitre)).strong(),
                        );
                        // Message trop long pour la bande : tooltip sur Confirmer
                        if bouton_action(ui, tr(lang, TrKey::EffacerHistorique), true).clicked()
                        {
                            app.historique_state.session.vider();
                            app.interface.confirm_effacer_session = false;
                            // PAS de persist_state.
                        }
                        if bouton_action(ui, tr(lang, TrKey::BtnAnnuler), false).clicked() {
                            app.interface.confirm_effacer_session = false;
                        }
                    } else if bouton_action(ui, tr(lang, TrKey::EffacerHistorique), false)
                        .on_hover_text(tr(lang, TrKey::EffacerHistoriqueMessage))
                        .clicked()
                    {
                        app.interface.confirm_effacer_session = true;
                    }
                }
```

`bouton_action` existe déjà dans `etendu.rs` (JOURNAL). Même helper. Changer d'onglet (`filtre_etendu != Tout`) → `confirm_effacer_session = false`.

- [ ] **Step 1: Test de décision pure** (éviter d'instancier `App`)

Dans `src/ui_bas/etendu.rs` tests existants, ajouter :

```rust
    fn doit_afficher_effacer_session(filtre: FiltreEtendu) -> bool {
        filtre == FiltreEtendu::Tout
    }

    #[test]
    fn effacer_session_seulement_sur_tout() {
        assert!(doit_afficher_effacer_session(FiltreEtendu::Tout));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Journal));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Favoris));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Bannis));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Vid));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Img));
    }
```

Si tu inlines la condition sans extraire, le test appelle quand même cette fonction locale.

- [ ] **Step 2: Run failing test** si la fn n'existe pas encore (`todo!()`), puis implémenter.

Run: `cargo test --lib effacer_session_seulement_sur_tout -- --nocapture`

- [ ] **Step 3: Câbler UI + retirer allow dead_code**

- [ ] **Step 4: Clippy + tests**

Run: `cargo test --lib vider -- --nocapture`  
Run: `cargo test --lib effacer_session_seulement_sur_tout -- --nocapture`  
Run: `cargo clippy --all-targets -- -D warnings`

Expected: PASS.

- [ ] **Step 5: Recette**

1. Poser 3 fonds, étendu TOUT → Effacer → confirmer → 0 ligne.
2. JOURNAL inchangé. Avancé « historique mémoire » inchangé.
3. `state.json` pas réécrit au vider (timestamp fichier).

```bash
git add src/historique_session.rs src/app_interface.rs src/main.rs src/app_update/tests_support.rs src/ui_bas/etendu.rs
git commit -m "feat: effacer l'historique de session (vue étendue, filtre TOUT)"
```

---

### Task 3 (gelée) : Ne plus charger stitch depuis le panneau live

**Prérequis :** P1 et P2 mergés. `ui_panneau_central` existe encore.

**Files:**
- Modify: `src/ui_bas/mod.rs` — retirer `self.ensure_stitch_textures(ctx);`
- Modify: `src/ui_bas/etendu.rs` `poser_central` — retirer `app.ensure_stitch_textures(ctx);`
- Laisser l'appel dans `src/ui_central.rs` `ui_panneau_central` (lot 4 de cette task = lot 3 spec).

Run: `rg ensure_stitch_textures src`

Expected: `ui.rs` (définition) + `ui_central.rs` seulement.

Run: `cargo clippy --all-targets -- -D warnings`

Recette visuelle : compact, étendu, Paramètres, 6 langues — **aucun** changement.

```bash
git commit -m "perf: ne plus charger les textures stitch sur le chemin live"
```

---

### Task 4 (gelée, après task 3) : Modules UI remplacés

1. `rg ui_panneau_central src` — doit être la définition + éventuellement zéro appelant live. Supprimer `App::ui_panneau_central` dans `src/ui_central.rs`. **Garder** `ui_gestion_dossiers` (appelé par `src/ui_parametres/dossiers.rs`).
2. `rg ui_selecteur_langue src` — supprimer `App::ui_selecteur_langue` dans `src/ui.rs` si plus d'appelant.
3. Supprimer `src/ui_bas/pied.rs` et `mod pied;` dans `ui_bas/mod.rs`.
4. Dans `src/ui_bas/prolonger.rs` : supprimer `poser` (la carte). **Garder** `etats_ligne_ecran` / `EtatsLigneEcran` et les tests. Retirer `#[allow(dead_code)]` sur `mod prolonger` si `poser` était la seule raison.
5. **Ne pas** supprimer `format_min_dixieme`, `chrono_serre`, `MIN_PAUSE_SECS`.

Run: `cargo clippy --all-targets -- -D warnings`  
Run: `cargo test --lib -- --nocapture`

```bash
git commit -m "chore: retirer le panneau central, le pied et Prolonger remplacés"
```

Mettre à jour `docs/archive/BACKLOG-CODE-DORMANT.md` (statuts des lignes concernées).

---

### Task 5 : Lot 4 jetons DS

**Ne pas faire.** Ouvrir seulement avec une tranche de `docs/PLAN.md`.
