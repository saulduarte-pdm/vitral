# Fond précédent : remonter la pile Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Chaque appui sur Fond précédent pose le fond suivant dans la pile RAM `historique` (jusqu’à 5), sans bascule −1, pendant une exécution.

**Architecture:** Extraire `lot_depuis_historique` (fonction pure, même forme que `lot_precedent`). Curseur de session `recul_index` sur `HistoriqueState` (RAM, pas persisté). `apply_previous` lit `historique[écran][recul_index]` et pose **sans** `enregistrer_precedent`. `apply_batch_on` remet `recul_index` à 0. `previous_batch` et le format de `state.json` restent inchangés.

**Tech Stack:** Rust, `cargo test`, IDesktopWallpaper via `fixture_test()` pour les tests d’orchestration (pas de pose réelle exigée : chemins fictifs).

**Spec:** `docs/archive/specs/2026-08-30-fond-precedent-pile-historique.md`

---

## Fichiers

| Fichier | Rôle |
|---|---|
| `src/rotation.rs` | Nouvelle fonction pure `lot_depuis_historique` + tests (cœur du tableau d’appuis) |
| `src/app_historique.rs` | Champ `recul_index: usize` (défaut 0) |
| `src/main.rs` | Init explicite `recul_index: 0` (construction hors `Default`) |
| `src/app_media/pose.rs` | `apply_media_on` délègue à `poser_media(..., enregistrer)` ; le recul passe `false` |
| `src/app_media/lot.rs` | `apply_previous` lit la pile + incrémente le curseur ; `apply_batch_on` reset |
| `src/app_update/tests_support.rs` | Inchangé (`HistoriqueState::default()` pose déjà `recul_index = 0`) |
| `src/ui_bas/compact.rs`, `src/app_update/tray.rs`, `src/app_media/actions.rs` | **Pas touchés** : ils appellent déjà `action_previous` |

Hors périmètre (ne pas toucher) : `historique_memoire`, format `state.json`, seek vidéo, revue « précédentes », `HISTORIQUE_MAX`, redo sur Fond suivant.

---

### Task 1: `lot_depuis_historique` (fonction pure)

**Files:**
- Modify: `src/rotation.rs` (après `lot_precedent`, ~L265)
- Test: `src/rotation.rs` (nouveau module `lot_depuis_historique_tests`, à côté de `lot_precedent_tests`)

- [ ] **Step 1: Write the failing tests**

Ajouter à la fin de `src/rotation.rs`, après `lot_precedent_tests` :

```rust
#[cfg(test)]
mod lot_depuis_historique_tests {
    use super::lot_depuis_historique;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn index_zero_lit_la_tete_plus_recent() {
        let hist = vec![vec![p("a.jpg"), p("b.jpg"), p("c.jpg")]];
        assert_eq!(lot_depuis_historique(&hist, 0), vec![(0, p("a.jpg"))]);
    }

    #[test]
    fn cinq_index_donnent_cinq_chemins_du_plus_recent_au_plus_ancien() {
        let hist = vec![vec![
            p("m1.jpg"),
            p("m2.jpg"),
            p("m3.jpg"),
            p("m4.jpg"),
            p("m5.jpg"),
        ]];
        assert_eq!(lot_depuis_historique(&hist, 0), vec![(0, p("m1.jpg"))]);
        assert_eq!(lot_depuis_historique(&hist, 1), vec![(0, p("m2.jpg"))]);
        assert_eq!(lot_depuis_historique(&hist, 2), vec![(0, p("m3.jpg"))]);
        assert_eq!(lot_depuis_historique(&hist, 3), vec![(0, p("m4.jpg"))]);
        assert_eq!(lot_depuis_historique(&hist, 4), vec![(0, p("m5.jpg"))]);
        assert!(lot_depuis_historique(&hist, 5).is_empty());
    }

    #[test]
    fn pile_vide_ou_index_hors_portee_renvoie_vide() {
        assert!(lot_depuis_historique(&[], 0).is_empty());
        assert!(lot_depuis_historique(&[vec![]], 0).is_empty());
        assert!(lot_depuis_historique(&[vec![p("a.jpg")]], 1).is_empty());
    }

    #[test]
    fn chemin_vide_a_l_index_est_saute() {
        let hist = vec![vec![PathBuf::new(), p("b.jpg")]];
        assert!(lot_depuis_historique(&hist, 0).is_empty());
        assert_eq!(lot_depuis_historique(&hist, 1), vec![(0, p("b.jpg"))]);
    }

    #[test]
    fn deux_ecrans_un_index_recule_les_deux() {
        let hist = vec![
            vec![p("a1.jpg"), p("a2.jpg")],
            vec![p("b1.jpg"), p("b2.jpg")],
        ];
        assert_eq!(
            lot_depuis_historique(&hist, 0),
            vec![(0, p("a1.jpg")), (1, p("b1.jpg"))]
        );
        assert_eq!(
            lot_depuis_historique(&hist, 1),
            vec![(0, p("a2.jpg")), (1, p("b2.jpg"))]
        );
    }

    #[test]
    fn ecran_sans_entree_a_cet_index_est_saute() {
        let hist = vec![vec![p("a1.jpg"), p("a2.jpg")], vec![p("b1.jpg")]];
        assert_eq!(
            lot_depuis_historique(&hist, 0),
            vec![(0, p("a1.jpg")), (1, p("b1.jpg"))]
        );
        assert_eq!(lot_depuis_historique(&hist, 1), vec![(0, p("a2.jpg"))]);
        assert!(lot_depuis_historique(&hist, 2).is_empty());
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --lib lot_depuis_historique -- --nocapture`

Expected: FAIL compile (`cannot find function lot_depuis_historique`)

- [ ] **Step 3: Write minimal implementation**

Dans `src/rotation.rs`, juste après `lot_precedent` (après L272) :

```rust
/// Paires (index_ecran, chemin) lues dans `historique` a `recul_index`.
///
/// `historique[ecran][0]` est le plus recent (convention `pousser_historique`).
/// Un ecran sans entree a cet index, ou dont le chemin est vide (ecran noir),
/// est omis. Si tous les ecrans sont omis, le vecteur est vide.
pub(crate) fn lot_depuis_historique(
    historique: &[Vec<PathBuf>],
    recul_index: usize,
) -> Vec<(usize, PathBuf)> {
    let previous: Vec<PathBuf> = historique
        .iter()
        .map(|pile| pile.get(recul_index).cloned().unwrap_or_default())
        .collect();
    lot_precedent(&previous)
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib lot_depuis_historique`

Expected: PASS (6 tests)

- [ ] **Step 5: Commit**

```bash
git add src/rotation.rs
git commit -m "feat(regie): lot_depuis_historique lit la pile a un index de recul"
```

---

### Task 2: Curseur `recul_index` sur `HistoriqueState`

**Files:**
- Modify: `src/app_historique.rs:15-34`
- Modify: `src/main.rs:194-198`

- [ ] **Step 1: Write the failing test**

Ajouter dans `src/app_historique.rs` :

```rust
#[cfg(test)]
mod tests {
    use super::HistoriqueState;

    #[test]
    fn recul_index_vaut_zero_par_defaut() {
        assert_eq!(HistoriqueState::default().recul_index, 0);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --lib recul_index_vaut_zero_par_defaut`

Expected: FAIL compile (`no field recul_index`)

- [ ] **Step 3: Write minimal implementation**

Dans `HistoriqueState`, après `historique_dirty` :

```rust
    /// Curseur de recul de session pour Fond precedent.
    ///
    /// `0` = on affiche le lot courant ; le prochain Fond precedent lit
    /// `historique[ecran][recul_index]`. Remis a 0 par `apply_batch_on`
    /// (Fond suivant, tick, Demarrer). Jamais persiste.
    pub(crate) recul_index: usize,
```

Dans `src/main.rs` construction de `HistoriqueState` (vers L194) :

```rust
            historique_state: HistoriqueState {
                historique: historique_initial,
                historique_dirty: false,
                recul_index: 0,
                session: Default::default(),
            },
```

`fixture_test()` utilise `HistoriqueState::default()` : aucun changement.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --lib recul_index_vaut_zero_par_defaut`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/app_historique.rs src/main.rs
git commit -m "feat(regie): curseur recul_index de session sur l'historique RAM"
```

---

### Task 3: Poser un media sans pousser la pile

**Files:**
- Modify: `src/app_media/pose.rs` (`apply_media_on` ~L254, les deux appels `enregistrer_precedent` ~L360 et ~L410)

Point d’attention spec : `apply_media_on` enregistre aujourd’hui le précédent à chaque pose. Le recul doit poser **sans** cet enregistrement, sinon on recreuse le toggle −1.

Les appelants existants (`apply_batch_on`, `servir_ecrans_affames`, `restaurer_apres_noir`, `executer_bascule`, tests mpv) restent sur `apply_media_on` = enregistrement complet.

- [ ] **Step 1: Write the failing test**

Ajouter dans `src/app_media/pose.rs` `mod tests`, en réutilisant `fixture_test` :

```rust
    #[test]
    fn poser_media_sans_enregistrer_ne_pousse_pas_l_historique() {
        let mut app = crate::app_update::tests_support::fixture_test();
        let n = app.media.monitor_count as usize;
        app.media.current_batch.resize(n, std::path::PathBuf::new());
        app.media.previous_batch.resize(n, std::path::PathBuf::new());
        app.historique_state.historique.resize(n, Vec::new());
        if n > 0 {
            app.media.current_batch[0] = std::path::PathBuf::from("deja_affiche.jpg");
            app.historique_state.historique[0] = vec![std::path::PathBuf::from("deja_dans_pile.jpg")];
        }
        let pile_avant = app.historique_state.historique.clone();
        let previous_avant = app.media.previous_batch.clone();

        let _ = app.poser_media(0, std::path::Path::new("inconnu_recul_test.jpg"), false);

        assert_eq!(
            app.historique_state.historique, pile_avant,
            "recul: la pile RAM ne doit pas etre poussee"
        );
        assert_eq!(
            app.media.previous_batch, previous_avant,
            "recul: previous_batch reste le lot de la derniere rotation"
        );
    }
```

Ce test échoue à la compilation (`poser_media` n’existe pas). Même si la pose image échoue ensuite, `enregistrer_precedent` n’est appelé que dans la branche `Ok` : le test documente le contrat et restera vert une fois le drapeau en place. Le test d’orchestration Task 4 (previous_batch ignoré) est celui qui prouve le changement de comportement visible.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --lib poser_media_sans_enregistrer -- --nocapture`

Expected: FAIL compile (`no method named poser_media`)

- [ ] **Step 3: Write minimal implementation**

Renommer le corps actuel de `apply_media_on` en `poser_media` avec un booléen, et garder le wrapper :

```rust
    pub(crate) fn apply_media_on(
        &mut self,
        ecran: usize,
        chemin: &std::path::Path,
    ) -> Option<String> {
        self.poser_media(ecran, chemin, true)
    }

    /// Comme `apply_media_on`, avec choix d'appeler `enregistrer_precedent`.
    ///
    /// `enregistrer == false` : pose de recul (Fond precedent). La pile
    /// `historique` et `previous_batch` ne bougent pas.
    pub(crate) fn poser_media(
        &mut self,
        ecran: usize,
        chemin: &std::path::Path,
        enregistrer: bool,
    ) -> Option<String> {
```

Aux deux sites (branche video ~L360 et branche image ~L410), remplacer :

```rust
                                        self.enregistrer_precedent(ecran, old);
```

par :

```rust
                                        if enregistrer {
                                            self.enregistrer_precedent(ecran, old);
                                        }
```

Mettre `poser_media` en `pub(super)` si le test dans le même module `pose.rs` suffit (`pub(crate)` n’est pas obligatoire ; `pub(super)` ou visibilité module + test dans le même fichier). Pour le test ci-dessus dans `mod tests` du même fichier, `pub(crate)` ou visibilité `impl App` suffit (`fn poser_media` visible dans le crate via `app.poser_media` seulement si `pub(crate)` / `pub(super)`). Utiliser `pub(crate)` pour que `lot.rs` l’appelle à la Task 4.

Mettre à jour le commentaire au-dessus de `enregistrer_precedent` (~L99) : `previous_batch` sert à la revue « précédentes », plus à Fond précédent.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib poser_media_sans_enregistrer`

Expected: PASS. Aussi : `cargo test --lib apply_media_on_video_sans_mpv` (les deux tests existants passent encore via le wrapper).

- [ ] **Step 5: Commit**

```bash
git add src/app_media/pose.rs
git commit -m "feat(regie): poser_media peut sauter enregistrer_precedent"
```

---

### Task 4: `apply_previous` lit la pile, n’utilise plus `previous_batch`

**Files:**
- Modify: `src/app_media/lot.rs` (`apply_previous` L447-L502, import L8-L11)
- Test: `src/app_media/lot.rs` `mod tests`

- [ ] **Step 1: Write the failing tests**

Ajouter dans `src/app_media/lot.rs` `mod tests` (après les tests `statut_lot_applique_*`) :

```rust
    use crate::app_interface::NiveauStatut;
    use crate::app_update::tests_support::fixture_test;
    use crate::i18n::{tr, TrKey};
    use std::path::PathBuf;
    use std::time::Instant;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    fn preparer_piles(app: &mut crate::App, piles: Vec<Vec<PathBuf>>) {
        let n = app.media.monitor_count as usize;
        app.media.current_batch.resize(n, PathBuf::new());
        app.media.previous_batch.resize(n, PathBuf::new());
        app.historique_state.historique.resize(n, Vec::new());
        for (i, pile) in piles.into_iter().enumerate() {
            if i < n {
                app.historique_state.historique[i] = pile;
            }
        }
        app.historique_state.recul_index = 0;
    }

    #[test]
    fn apply_previous_pile_vide_avertit_sans_avancer_le_curseur() {
        let mut app = fixture_test();
        preparer_piles(&mut app, vec![vec![]]);
        app.media.previous_batch.fill(p("ne_pas_lire.jpg"));

        app.apply_previous();

        assert_eq!(app.historique_state.recul_index, 0);
        let (texte, niveau) = app
            .interface
            .status
            .visible_a(Instant::now())
            .expect("statut pose");
        assert_eq!(texte, tr(app.interface.lang, TrKey::StatutAucunFondPrecedent));
        assert_eq!(niveau, NiveauStatut::Avertissement);
    }

    #[test]
    fn apply_previous_cinq_appuis_puis_stop() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(
            &mut app,
            vec![vec![p("m1"), p("m2"), p("m3"), p("m4"), p("m5")]],
        );
        let pile_avant = app.historique_state.historique.clone();

        for attendu in 1..=5 {
            app.apply_previous();
            assert_eq!(app.historique_state.recul_index, attendu);
            assert_eq!(
                app.historique_state.historique, pile_avant,
                "recul ne pousse pas la pile"
            );
        }

        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 5);
        let (texte, niveau) = app
            .interface
            .status
            .visible_a(Instant::now())
            .expect("statut pose");
        assert_eq!(texte, tr(app.interface.lang, TrKey::StatutAucunFondPrecedent));
        assert_eq!(niveau, NiveauStatut::Avertissement);
        assert_eq!(app.historique_state.historique, pile_avant);
    }

    #[test]
    fn apply_previous_deux_ecrans_un_appui_recule_les_deux_piles() {
        let mut app = fixture_test();
        if (app.media.monitor_count as usize) < 2 {
            return;
        }
        preparer_piles(
            &mut app,
            vec![vec![p("a1"), p("a2")], vec![p("b1"), p("b2")]],
        );

        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 1);
        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 2);
        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 2);
        let (texte, niveau) = app
            .interface
            .status
            .visible_a(Instant::now())
            .expect("statut pose");
        assert_eq!(texte, tr(app.interface.lang, TrKey::StatutAucunFondPrecedent));
        assert_eq!(niveau, NiveauStatut::Avertissement);
    }
```

Notes :
- `apply_previous` est `pub(super)` : visible depuis `mod tests` du même fichier `lot.rs`.
- Les poses sur chemins fictifs peuvent échouer (COM) : on n’asserte pas le succès de `poser_fond`, seulement curseur, pile, et message d’arrêt.
- Si `monitor_count == 0` (improbable sous Windows de dev), le test 5 appuis no-op plutôt que de paniquer.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --lib apply_previous_pile_vide -- --nocapture`

Expected: FAIL — `previous_batch` rempli fait que le code actuel tente une pose (statut Erreur) au lieu de l’avertissement « Aucun fond précédent », et `recul_index` reste 0 même avec une pile remplie (`apply_previous_cinq_appuis_puis_stop`).

- [ ] **Step 3: Write minimal implementation**

Dans `src/app_media/lot.rs`, remplacer l’import `lot_precedent` par `lot_depuis_historique` (garder `lot_precedent` dans `rotation.rs` : encore testé, éventuellement utile à la revue).

Remplacer `apply_previous` :

```rust
    /// Pose le fond suivant dans la pile RAM `historique`, sans bascule.
    ///
    /// `recul_index` avance d'un cran si au moins un ecran utilisable a une
    /// entree a cet index. Un sixieme appui (pile epuisee) ne change rien et
    /// reprend le message existant « Aucun fond precedent ». Reculer ne
    /// pousse pas la pile (`poser_media(..., false)`).
    pub(super) fn apply_previous(&mut self) {
        let mut lot = crate::rotation::lot_depuis_historique(
            &self.historique_state.historique,
            self.historique_state.recul_index,
        );
        lot.retain(|(ecran, _)| self.ecran_utilisable(*ecran));
        if lot.is_empty() {
            self.interface.status.poser(
                tr(self.interface.lang, TrKey::StatutAucunFondPrecedent),
                NiveauStatut::Avertissement,
            );
            return;
        }
        self.kill_all_videos();
        let seen_before = self.media.seen.len();
        let unreadable_before = self.media.unreadable.len();
        let mut last_err: Option<String> = None;
        let mut nb_echecs = 0usize;
        for (ecran, chemin) in lot {
            if let Some(err) = self.poser_media(ecran, &chemin, false) {
                nb_echecs += 1;
                let nom = chemin
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| chemin.display().to_string());
                last_err = Some(format!(
                    "{}{} ({nom}) : {err}",
                    tr(self.interface.lang, TrKey::ErreurEcranPrefixe),
                    ecran + 1
                ));
            }
        }
        self.historique_state.recul_index += 1;
        for v in &self.media.videos {
            v.raise();
        }
        if self.media.seen.len() != seen_before || self.media.unreadable.len() != unreadable_before
        {
            self.persist_state();
        }
        let (texte, niveau) = if let Some(dernier) = last_err {
            let msg = format_erreurs_lot(nb_echecs, &dernier, self.interface.lang);
            diag::log(&msg);
            (msg, NiveauStatut::Erreur)
        } else {
            (
                tr(self.interface.lang, TrKey::StatutFondsPrecedentsReappliques).to_owned(),
                NiveauStatut::Info,
            )
        };
        self.interface.status.poser(texte, niveau);
    }
```

`action_previous` (sortir de pause + réarmement timer) : **inchangé**.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib apply_previous_`

Expected: PASS (3 tests). Si `apply_previous_deux_ecrans` est skippé (`monitor_count < 2`), le cas deux écrans reste couvert par `lot_depuis_historique::deux_ecrans_un_index_recule_les_deux`.

- [ ] **Step 5: Commit**

```bash
git add src/app_media/lot.rs
git commit -m "feat(regie): Fond precedent remonte la pile historique sans toggle"
```

---

### Task 5: Fond suivant / tick remettent `recul_index` à 0

**Files:**
- Modify: `src/app_media/lot.rs` (`apply_batch_on`, tout au début du corps, vers L118)
- Test: `src/app_media/lot.rs` `mod tests`

- [ ] **Step 1: Write the failing test**

```rust
    #[test]
    fn apply_batch_on_remet_recul_index_a_zero() {
        let mut app = fixture_test();
        app.historique_state.recul_index = 3;

        app.apply_batch_on(None);

        assert_eq!(app.historique_state.recul_index, 0);
    }
```

`fixture_test` a `playlist: None` : `apply_batch_on` sort tôt après le resize (L215), ce qui suffit si le reset est **en tête** de fonction (avant le `if playlist.is_none()`).

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --lib apply_batch_on_remet_recul -- --nocapture`

Expected: FAIL `left: 3, right: 0`

- [ ] **Step 3: Write minimal implementation**

Première ligne du corps de `apply_batch_on` :

```rust
        self.historique_state.recul_index = 0;
```

Couvre Fond suivant (`apply_next` → `apply_batch_on`), tick d’intervalle, Démarrer. Pas de « redo » : une rotation pousse la pile comme aujourd’hui ; le prochain Fond précédent relit la tête (le fond qu’on vient de quitter).

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib apply_batch_on_remet_recul`

Expected: PASS

Puis la batterie liée :

```
cargo test --lib lot_depuis_historique
cargo test --lib recul_index_vaut_zero
cargo test --lib poser_media_sans_enregistrer
cargo test --lib apply_previous_
cargo test --lib apply_batch_on_remet_recul
cargo test --lib apply_media_on_video_sans_mpv
cargo test --lib lot_precedent
cargo test --lib pousser_historique
```

Expected: tout PASS

- [ ] **Step 5: Commit**

```bash
git add src/app_media/lot.rs
git commit -m "feat(regie): une rotation neuve remet le curseur de recul a zero"
```

---

## Couverture spec (auto-revue)

| Exigence | Tâche |
|---|---|
| 1er appui = tête `historique` | T1 + T4 |
| 2e…5e = −2…−5 | T1 `cinq_index_*` + T4 `cinq_appuis` |
| 6e = aucun changement + « Aucun fond précédent » | T4 |
| Recul ne pousse pas la pile | T3 + T4 `pile_avant` |
| Fond suivant / tick → `recul_index = 0` | T5 |
| Pile vide → avertissement, pas de pose | T4 `pile_vide` (et ignore `previous_batch`) |
| Écran sans entrée sauté ; tous vides → stop | T1 `ecran_sans_entree_*` |
| Deux écrans, un curseur | T1 + T4 |
| Pause inchangée (`sortir_de_pause` + `rearm_timer`) | pas de changement `actions.rs` |
| `previous_batch` plus la source du bouton | T4 |
| Pas de persistance / `historique_memoire` / `state.json` | aucun fichier persisté touché |
| Seek puits, revue, profondeur configurable, redo | hors plan |

## Vérification manuelle (après les tests)

1. Lancer Vitral, Démarrer, laisser tourner 5 lots.
2. Cinq appuis Fond précédent (`◀◀` ou `Win+Maj+P`) : cinq fonds distincts, du plus récent au plus ancien.
3. Sixième appui : message « Aucun fond précédent », affichage inchangé.
4. Fond suivant : lot neuf ; un Fond précédent ramène le fond qu’on vient de quitter.
5. Tray et raccourci : même comportement que le bouton fenêtre.
