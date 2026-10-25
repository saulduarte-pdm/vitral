# Overlay bande statut compacte Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** En vue compacte, un message vivant remplace le texte de la bande statut (pastille play/pause conservée) ; la fenêtre ne change plus de hauteur pour un commentaire.

**Architecture:** Helper pur `contenu_bande_compacte` (Idle vs Overlay) dans `src/ui_bas/mod.rs`, même prédicat `afficher_statut_vivant`. `compact::bande_statut` peint l’overlay dans `bande_surface` existante, une ligne, `FONT_MONO_MICRO` (même métrique que `libelle_capitale`). `compact::poser` n’appelle plus `ligne_message`. L’étendu garde `ligne_message` sous la bande.

**Tech Stack:** Rust, egui, `cargo test --locked <filtre>`. Pas de nouvelle crate. **Interdit :** `cargo test --lib` (crate binaire, pas de `[lib]`).

**Spec:** `docs/archive/superpowers/specs/2026-09-14-compact-overlay-bande-statut-design.md`

**Branche:** `feat/compact-overlay-bande-statut` (déjà créée depuis le HEAD qui porte la spec). Pas de commit sur `main`.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| Modify `src/ui_bas/mod.rs` | Enum + `contenu_bande_compacte` + tests ; `ligne_message` plus de branche compact |
| Modify `src/ui_bas/compact.rs` | `poser` sans `ligne_message` ; `bande_statut` overlay |
| Modify `docs/UI.md` | Compact : overlay dans la bande, plus de rangée sous la bande |
| Modify `docs/archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md` | Note de clôture overlay 2026-09-14 |

Ne pas toucher : `src/ui_bas/etendu.rs` (sauf s’il cassait à la compilation, ce qui n’est pas prévu), `ligne_statut` / `elide_fin_px` (réutiliser), `poser` vs `journaliser`, tray, ACP, `compact_h` / `COMPACT_W`, pied Intervalle.

---

### Task 1: Helper pur Idle / Overlay (TDD)

**Files:**
- Modify: `src/ui_bas/mod.rs`

- [ ] **Step 1: Ajouter le type, `todo!()`, et les tests**

Juste **avant** `fn afficher_statut_vivant`, insérer :

```rust
/// Ce que la bande statut compacte doit peindre, hors pastille rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui_bas) enum ContenuBandeCompacte<'a> {
    Idle,
    Overlay {
        texte: &'a str,
        niveau: NiveauStatut,
    },
}

/// Décide Idle vs Overlay. `texte_epuisement` n'est lu que si `cycle_epuise`
/// et qu'aucune Erreur TTL ne perce. L'épuisement se mappe en
/// `NiveauStatut::Avertissement` (ambre, comme `ligne_message` aujourd'hui).
pub(in crate::ui_bas) fn contenu_bande_compacte<'a>(
    cycle_epuise: bool,
    visible: Option<(&'a str, NiveauStatut)>,
    texte_epuisement: &'a str,
) -> ContenuBandeCompacte<'a> {
    todo!()
}
```

Dans `mod tests`, ajouter les imports et tests (garder les deux tests `afficher_statut_vivant` existants) :

```rust
    use super::{afficher_statut_vivant, contenu_bande_compacte, ContenuBandeCompacte};
    use crate::app_interface::{NiveauStatut, Statut, STATUT_TTL_ERREUR};
    use std::time::{Duration, Instant};

    const EPUISE: &str = "Toutes les images ont ete vues. Recommencer ?";

    #[test]
    fn bande_compacte_idle_sans_statut_ni_epuisement() {
        assert_eq!(
            contenu_bande_compacte(false, None, EPUISE),
            ContenuBandeCompacte::Idle
        );
    }

    #[test]
    fn bande_compacte_overlay_info_hors_epuisement() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Cycle reinitialise", NiveauStatut::Info, t0);
        assert_eq!(
            contenu_bande_compacte(false, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: "Cycle reinitialise",
                niveau: NiveauStatut::Info,
            }
        );
    }

    #[test]
    fn bande_compacte_overlay_avertissement_hors_epuisement() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("stock epuise", NiveauStatut::Avertissement, t0);
        assert_eq!(
            contenu_bande_compacte(false, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: "stock epuise",
                niveau: NiveauStatut::Avertissement,
            }
        );
    }

    #[test]
    fn bande_compacte_overlay_erreur_hors_epuisement() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("video.mp4 illisible", NiveauStatut::Erreur, t0);
        assert_eq!(
            contenu_bande_compacte(false, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: "video.mp4 illisible",
                niveau: NiveauStatut::Erreur,
            }
        );
    }

    #[test]
    fn bande_compacte_info_masquee_sous_cycle_epuise() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Cycle reinitialise", NiveauStatut::Info, t0);
        assert_eq!(
            contenu_bande_compacte(true, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: EPUISE,
                niveau: NiveauStatut::Avertissement,
            }
        );
    }

    #[test]
    fn bande_compacte_erreur_perce_cycle_epuise() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("mpv introuvable", NiveauStatut::Erreur, t0);
        assert_eq!(
            contenu_bande_compacte(true, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: "mpv introuvable",
                niveau: NiveauStatut::Erreur,
            }
        );
    }

    #[test]
    fn bande_compacte_epuisement_apres_ttl_erreur() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("mpv introuvable", NiveauStatut::Erreur, t0);
        let apres = t0 + STATUT_TTL_ERREUR;
        assert_eq!(
            contenu_bande_compacte(true, s.visible_a(apres), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: EPUISE,
                niveau: NiveauStatut::Avertissement,
            }
        );
    }
```

Adapter le `use super::*` existant : ne pas dupliquer `afficher_statut_vivant` si déjà importé via `use super::*`. Si le module a `use super::*;`, n’ajouter que `ContenuBandeCompacte` n’est pas nécessaire ; garder `STATUT_TTL_ERREUR` et `Duration`.

- [ ] **Step 2: Lancer les tests, constater l’échec**

Run: `cargo test --locked contenu_bande_compacte -- --nocapture`

Expected: FAIL (`todo!()` panics) ou erreur de compilation si les tests appellent un symbole absent.

- [ ] **Step 3: Implémenter le helper**

Remplacer `todo!()` par :

```rust
pub(in crate::ui_bas) fn contenu_bande_compacte<'a>(
    cycle_epuise: bool,
    visible: Option<(&'a str, NiveauStatut)>,
    texte_epuisement: &'a str,
) -> ContenuBandeCompacte<'a> {
    if afficher_statut_vivant(cycle_epuise, visible.map(|(_, n)| n)) {
        let (texte, niveau) = visible.expect("afficher_statut_vivant exige un statut");
        return ContenuBandeCompacte::Overlay { texte, niveau };
    }
    if cycle_epuise {
        return ContenuBandeCompacte::Overlay {
            texte: texte_epuisement,
            niveau: NiveauStatut::Avertissement,
        };
    }
    ContenuBandeCompacte::Idle
}
```

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked contenu_bande_compacte une_erreur_est_visible une_info_reste_masquee -- --nocapture`

Expected: PASS (helper + régressions `afficher_statut_vivant`).

- [ ] **Step 5: Commit**

```bash
git add src/ui_bas/mod.rs
git commit -m "feat(ui): helper overlay bande statut compacte"
```

---

### Task 2: Peindre l’overlay dans `bande_statut`, retirer la rangée

**Files:**
- Modify: `src/ui_bas/compact.rs`
- Modify: `src/ui_bas/mod.rs` (`ligne_message` : supprimer le `if app.config.compact`)

- [ ] **Step 1: `poser` — plus de `ligne_message`**

Dans `src/ui_bas/compact.rs`, fonction `poser`, supprimer la ligne :

```rust
    super::ligne_message(app, ui);
```

La séquence devient : `bande_statut` → `amorce_ui::poser` → …

- [ ] **Step 2: Branche overlay dans `bande_statut`**

Toujours dans `src/ui_bas/compact.rs`, au début de `fn bande_statut`, **après** le calcul de `led` / `cle_statut` (on a besoin de la pastille idle dans les deux cas) et **avant** `n_dossiers`, calculer l’overlay.

Remplacer le corps à partir de `let n_dossiers` jusqu’à la fin de `bande_surface` par la structure suivante. Conserver le calcul idle (`n_dossiers`, `comptes`, `profil_libelle`) **uniquement** dans la branche `Idle` pour ne pas allouer pour rien, ou le laisser tel quel si plus simple — les deux sont acceptables. Version cible :

```rust
    let maintenant = std::time::Instant::now();
    let visible = app.interface.status.visible_a(maintenant);
    let texte_epuisement = tr(app.interface.lang, TrKey::StatutToutesVues);
    let contenu = super::contenu_bande_compacte(
        app.interface.cycle_epuise,
        visible,
        texte_epuisement,
    );

    bande_surface(ui, |ui| {
        ui.horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            temoin(ui, led);
            match contenu {
                super::ContenuBandeCompacte::Overlay { texte, niveau } => {
                    let pal = palette_ui(ui);
                    let encre = match niveau {
                        crate::app_interface::NiveauStatut::Info => {
                            ui.visuals().weak_text_color()
                        }
                        crate::app_interface::NiveauStatut::Avertissement => {
                            ui.visuals().text_color()
                        }
                        crate::app_interface::NiveauStatut::Erreur => pal.oxide_label(),
                    };
                    // FONT_MONO_MICRO : même médiane que libelle_capitale, pas
                    // FONT_UI_SMALL (12.5) qui agrandirait la bande.
                    let font_id = egui::FontId::monospace(FONT_MONO_MICRO);
                    let dispo = ui.available_width().max(0.0);
                    let affiche = elide_fin_px(texte, dispo, &|s: &str| {
                        ui.fonts(|f| {
                            f.layout_no_wrap(s.to_owned(), font_id.clone(), Color32::PLACEHOLDER)
                                .size()
                                .x
                        })
                    });
                    let nom = tr(lang, TrKey::StatusLigne);
                    let reponse = ui
                        .label(
                            egui::RichText::new(affiche)
                                .size(FONT_MONO_MICRO)
                                .monospace()
                                .color(encre),
                        )
                        .on_hover_text(texte);
                    reponse.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Label,
                            true,
                            nom.to_owned(),
                        )
                    });
                }
                super::ContenuBandeCompacte::Idle => {
                    let encre = if matches!(led, TemoinEtat::Eteint) {
                        ui.visuals().weak_text_color()
                    } else {
                        ui.visuals().text_color()
                    };
                    libelle_capitale(ui, tr(lang, cle_statut), encre);
                    if !vide {
                        ui.label(
                            egui::RichText::new(comptes)
                                .size(FONT_MONO_SMALL)
                                .color(ui.visuals().weak_text_color())
                                .monospace(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.allocate_ui(egui::vec2(96.0, ui.spacing().interact_size.y), |ui| {
                                label_elide_px(ui, &profil_libelle, &profil_libelle);
                            });
                            libelle_capitale(
                                ui,
                                tr(lang, TrKey::LabelProfil),
                                ui.visuals().weak_text_color(),
                            );
                        });
                    }
                }
            }
        });
    });

    if matches!(contenu, super::ContenuBandeCompacte::Overlay { .. }) {
        if let Some(reste) = app.interface.status.reste_a(maintenant) {
            ui.ctx().request_repaint_after(reste);
        }
    }
```

Contraintes à respecter en collant ce bloc :

- `lang` est déjà calculé **après** `comptes` aujourd’hui. Le déplacer **avant** le `match` (avec `vide` / `led` / `cle_statut`).
- `n_dossiers`, `comptes`, `profil_libelle` restent calculés pour la branche Idle (peuvent rester au-dessus du `bande_surface` comme aujourd’hui).
- `Color32` : déjà via `use crate::ds::*` / egui. Si `Color32` n’est pas dans le scope, `egui::Color32::PLACEHOLDER`.
- Wrap **interdit** : `TextWrapMode::Extend` déjà posé.
- **Pas** de deuxième LED, **pas** de `SPACING_XS`, **pas** d’appel à `ligne_statut`.
- Avertissement / épuisement : encre `text_color()` (le témoin ambre était sur `ligne_statut` ; ici la pastille rotation reste, le texte n’est pas weak).

Si `elide_fin_px` n’est pas visible via `ds::*`, l’import est déjà `pub use widgets::*` dans `src/ds/mod.rs` — ne pas le réexporter ailleurs.

- [ ] **Step 3: `ligne_message` — plus de branche compact**

Dans `src/ui_bas/mod.rs`, après le `if !app.interface.cycle_epuise { return; }`, **supprimer** le `if app.config.compact { ligne_statut(...) } else { ligne_statut_action(...) }`. Ne garder que le chemin étendu (`ligne_statut_action` + CTA), puisque compact n’appelle plus cette fonction :

```rust
    let texte = tr(app.interface.lang, TrKey::StatutToutesVues).to_owned();
    let nom_accessible = tr(app.interface.lang, TrKey::StatusLigne).to_owned();
    ui.add_space(SPACING_XS);
    let libelle_bouton = tr(app.interface.lang, TrKey::BtnRecommencerCycleInline).to_owned();
    let relance = ligne_statut_action(
        ui,
        &texte,
        AMBER,
        ui.visuals().text_color(),
        &nom_accessible,
        &libelle_bouton,
    );
    if relance {
        app.action_reset_cycle();
    }
```

Mettre à jour le doc-comment de `ligne_message` : elle ne sert plus qu’à l’étendu ; D5 (pas de CTA compact) est désormais vrai parce que compact n’appelle plus cette fonction.

- [ ] **Step 4: Compiler / tests UI bas**

Run: `cargo test --locked contenu_bande_compacte une_erreur_est_visible une_info_reste_masquee -- --nocapture`

Expected: PASS.

Run: `cargo test --locked ui_bas -- --nocapture`

Expected: PASS (tous les tests du module, y compris compact.rs existants).

- [ ] **Step 5: Commit**

```bash
git add src/ui_bas/compact.rs src/ui_bas/mod.rs
git commit -m "feat(ui): overlay messages dans la bande statut compacte"
```

---

### Task 3: Docs

**Files:**
- Modify: `docs/UI.md`
- Modify: `docs/archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`

- [ ] **Step 1: Table Modes + bande statut + ligne message**

Dans `docs/UI.md` :

1. Tableau Modes, cellule Compact : remplacer `bande statut → ligne message (si vivante) → amorce` par `bande statut (overlay message si vivant) → amorce`.

2. Puce « Ligne message : geste ou panne seulement » sous Bande statut : préciser « en compact : overlay dans la bande ; en étendu : rangée sous la bande ».

3. Remplacer le § **Ligne message (sous la bande, pas la bande)** par :

```markdown
### Ligne message

**Compact :** pas de rangée sous la bande. Un AFFICHER vivant (ou le texte `cycle_epuise`) **remplace** le libellé EN LECTURE / comptes / profil dans la bande statut. La pastille play/pause/arrêt reste. Une ligne, élision en fin, infobulle = texte entier. TTL inchangés. La fenêtre compacte ne change pas de hauteur pour un commentaire.

**Étendu :** `ligne_message` sous la bande, hauteur 0 si rien de vivant ; CTA Recommencer si cycle épuisé (D5 : pas de CTA en compact).

- **AFFICHER** : résultat d’un geste (ban, favori, débannir, corbeille, dossiers retirés, cycle réinitialisé, précédent vide, profil, démarrage auto, historique effacé) **ou** panne (`Erreur` : pose, sauvegarde, corbeille, mpv ; avertissements d’échec réel : stock épuisé, aucun favori, aucune image). TTL : Info 3 s, avertissement 5 s, erreur 8 s. Un AFFICHER non-Erreur **tient** jusqu’à la fin de son TTL (un scan ne l’écrase pas).
- **JOURNAL session** (onglet HISTORIQUE) : scan, « N images à voir », « N écrans détectés », recyclage, « seules des vidéos restent », « dernières images », « fond appliqué », intégrité mpv. Pas d’overlay compact, pas de rangée étendue.
- **`diagnostic.log`** : toute `Erreur` affichée (et les traces techniques déjà journalisées à part). Distinct du JOURNAL de session.
- Épuisement du cycle : canal dédié `cycle_epuise` (texte ambre, sans TTL ; bouton Recommencer en étendu seulement), pas un `poser`. Sous épuisement, une `Erreur` TTL perce puis le texte d’épuisement reprend dans la **même** surface (bande compacte / rangée étendue).

Ne pas réserver de hauteur morte sous la bande.
```

- [ ] **Step 2: Backlog sursauts**

En tête de `docs/archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`, après **Statut : fait** / clôture 2026-09-09, ajouter :

```markdown
**Complément 2026-09-14 :** le saut de hauteur compacte restant (AFFICHER / épuisement = rangée sous la bande) est clos par overlay dans la bande statut. Spec : [`docs/archive/superpowers/specs/2026-09-14-compact-overlay-bande-statut-design.md`](../specs/2026-09-14-compact-overlay-bande-statut-design.md). Toujours pas de hauteur morte ni de `COMPACT_W` figé.
```

Corriger le lien relatif : depuis `docs/archive/BACKLOG-…` le chemin spec est `../superpowers/specs/2026-09-14-compact-overlay-bande-statut-design.md`.

Dans **Résolution**, remplacer « Contrat dans UI.md (bande ≠ ligne message) » par « Contrat dans UI.md (compact : overlay dans la bande ; étendu : rangée sous la bande) ».

- [ ] **Step 3: Commit**

```bash
git add docs/UI.md docs/archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md docs/archive/superpowers/plans/2026-09-14-compact-overlay-bande-statut.md
git commit -m "docs: overlay bande statut compacte (plus de rangée)"
```

---

### Task 4: Recette manuelle (humain)

Pas de code. Preuve avant de déclarer le chantier fini.

- [ ] **Step 1: Compacte, rotation qui tourne**

Fenêtre compacte au repos : noter la hauteur (coin bas). Déclencher une panne lisible (vidéo illisible) **ou** un geste qui AFFICHE (ban / favori). La bande montre le message, pastille lecture toujours là, **le bas de fenêtre ne descend pas**. À l’expiration du TTL : EN LECTURE · dossiers · vues/total reviennent, toujours sans saut.

- [ ] **Step 2: Étendu**

Même geste : la rangée sous la bande statut **existe encore**. CTA épuisement inchangé.

- [ ] **Step 3: Cycle épuisé compact**

Bande = texte ambre d’épuisement, pas de bouton Recommencer. Une erreur TTL la remplace puis le texte d’épuisement revient, sans saut.

---

## Couverture spec

| Exigence spec | Tâche |
|---|---|
| Approche C overlay, pas de hauteur morte, pas de case pied | 2 |
| Compact seulement, étendu `ligne_message` | 2 (call site + CTA) |
| Pastille conservée | 2 (`temoin` avant le match) |
| Masquer libellé / comptes / profil | 2 branche Overlay |
| Une ligne, élision, infobulle | 2 `elide_fin_px` + `on_hover_text` |
| Qui AFFICHER / TTL inchangés | hors code métier ; helper lit `visible_a` |
| Percée erreur sous `cycle_epuise` | 1 tests + helper |
| `request_repaint_after` | 2 après `bande_surface` |
| Helper pur Idle/Overlay | 1 |
| Console vide : overlay masque « aucune source » | 2 (même `match`, `led` éteint) |
| FONT bande idle | 2 `FONT_MONO_MICRO` |
| Docs UI.md + backlog | 3 |
| Recette manuelle | 4 |
| Hors périmètre (COMPACT_W, journaliser, tray, ACP) | fichiers « Ne pas toucher » |
