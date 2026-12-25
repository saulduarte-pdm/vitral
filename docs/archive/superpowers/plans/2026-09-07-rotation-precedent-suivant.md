# Fond suivant reprend l’historique — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Après un recul, Fond suivant (bouton, tray, Win+Maj+N) **et le tick** reposent le lot quitté jusqu’au présent ; hors recul, tirage neuf inchangé.

**Architecture:** Champ session `lot_avant_recul` (clone de `current_batch` au premier Previous réussi). `apply_next` décrémente `recul_index` et repose l’historique / le snapshot ; `apply_batch_on` reste un tirage neuf et vide le snapshot. Tick / tray / raccourci passent déjà par `apply_next`. Helper privé `reposer_lot_historique` pour ne pas dupliquer la pose de `apply_previous`.

**Tech Stack:** Rust, `cargo test --locked --lib`, Windows 11, egui/eframe (inchangé).

**Spec:** `docs/specs/2026-09-07-rotation-precedent-suivant.md`

**Statut :** **livré** (2026-09-07, `acb7420` sur `main`, recette OK). Ne pas ré-exécuter.

**Branche :** mergée dans `main` (`acb7420`). Pas sur `fix/diag-flash-apres-ban`.

Hors périmètre : pile unique, forward stack, i18n nouvelle clé, ban, favori, amorce, `HISTORIQUE_MAX`, `apply_batch_on` au-delà du `clear` du snapshot.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| `src/app_historique.rs` | Champ `lot_avant_recul: Vec<PathBuf>` + test défaut |
| `src/main.rs` | Init du champ dans le `HistoriqueState { ... }` (seul constructeur explicite sur ce HEAD) |
| `src/app_media/lot.rs` | Snapshot dans `apply_previous` ; branche `apply_next` ; `clear` dans `apply_batch_on` ; helper `reposer_lot_historique` ; tests |
| `docs/UI.md` | Contrat Transport |
| `docs/archive/BACKLOG-ROTATION-PRECEDENT-SUIVANT.md` | Statut livré **après** recette |
| `docs/specs/2026-09-07-rotation-precedent-suivant.md` | Cocher les critères |

`src/app_update/tests_support.rs` : `HistoriqueState::default()` — **ne pas toucher** (`Default` couvre le nouveau champ).

`src/app_bootstrap.rs` : **absent** de ce HEAD. Ne pas le créer.

Ne pas modifier : `src/rotation.rs` (réutiliser `lot_depuis_historique` et `lot_precedent`), `src/app_media/actions.rs`, `src/app_update/minuterie.rs`.

Import à ajouter dans `src/app_media/lot.rs` : `lot_precedent` à côté de `lot_depuis_historique`.

---

### Task 1: Branche + champ `lot_avant_recul`

**Files:**
- Modify: `src/app_historique.rs`
- Modify: `src/main.rs` (struct `HistoriqueState { ... }` vers L195)
- Test: `src/app_historique.rs` (`mod tests`)

- [ ] **Step 1: Branche depuis `origin/main`**

Le working tree a des docs hors sujet (DPI, amorce, etc.). Ne les **pas** ajouter. Les fichiers déjà écrits pour **ce** chantier peuvent suivre le checkout s’ils sont untracked.

```powershell
git fetch origin
git switch main
git pull origin main
git switch -c feat/rotation-precedent-suivant
```

Confirmer : `git branch --show-current` → `feat/rotation-precedent-suivant`.

Si `main` n’a pas encore les fichiers spec/design/plan, les recopier depuis le working tree (déjà présents s’ils étaient untracked).

- [ ] **Step 2: Test défaut (RED — ne compile pas)**

Dans `src/app_historique.rs`, sous `recul_index_vaut_zero_par_defaut` :

```rust
    #[test]
    fn lot_avant_recul_vide_par_defaut() {
        assert!(HistoriqueState::default().lot_avant_recul.is_empty());
    }
```

- [ ] **Step 3: Lancer le test, constater l’échec**

```powershell
cargo test --locked --lib lot_avant_recul_vide_par_defaut
```

Expected: erreur de compilation `no field 'lot_avant_recul'`.

- [ ] **Step 4: Champ + init + commentaire `recul_index`**

Dans `HistoriqueState`, après `recul_index`, avant `session` :

```rust
    /// Curseur de recul de session pour Fond precedent.
    ///
    /// `0` = on affiche le lot courant ; le prochain Fond precedent lit
    /// `historique[ecran][recul_index]`. Remis a 0 par `apply_batch_on`
    /// (tirage neuf : fin de video, etc.). `apply_next` ne le remet a 0
    /// que s'il n'y a plus de recul a defaire. Jamais persiste.
    pub(crate) recul_index: usize,
    /// Lot a l'ecran au moment du premier Fond precedent reussi.
    /// `historique` ne contient pas ce present. Jamais persiste.
    /// Vide par `apply_batch_on` seulement — pas par `apply_next`.
    pub(crate) lot_avant_recul: Vec<PathBuf>,
```

Dans `src/main.rs`, le `HistoriqueState { ... }` :

```rust
            historique_state: HistoriqueState {
                historique: historique_initial,
                historique_dirty: false,
                recul_index: 0,
                lot_avant_recul: Vec::new(),
                session: Default::default(),
            },
```

- [ ] **Step 5: Test vert + compile**

```powershell
cargo test --locked --lib lot_avant_recul_vide_par_defaut recul_index_vaut_zero_par_defaut
```

Expected: 2 passed.

- [ ] **Step 6: Commit**

```powershell
git add src/app_historique.rs src/main.rs
git commit -m "feat: champ session lot_avant_recul pour le present quitte"
```

---

### Task 2: Snapshot au premier Previous réussi

**Files:**
- Modify: `src/app_media/lot.rs` (`apply_previous` vers L455, `preparer_piles` vers L625, `mod tests`)

Discriminateur : `lot_avant_recul` reste vide aujourd’hui. Après un Previous **réussi**, il doit égaler le `current_batch` d’avant la pose.

- [ ] **Step 1: Tests RED**

Dans `preparer_piles`, après `recul_index = 0` :

```rust
        app.historique_state.recul_index = 0;
        app.historique_state.lot_avant_recul.clear();
```

Ajouter **après** `apply_previous_pile_vide_avertit_sans_avancer_le_curseur` (étendre ce test) l’assert snapshot vide, puis les deux tests nouveaux :

Dans `apply_previous_pile_vide_avertit_sans_avancer_le_curseur`, après `assert_eq!(app.historique_state.recul_index, 0);` :

```rust
        assert!(
            app.historique_state.lot_avant_recul.is_empty(),
            "pile vide: pas de snapshot"
        );
```

Puis :

```rust
    #[test]
    fn apply_previous_premier_clone_current_batch_dans_lot_avant_recul() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("b.jpg"), p("a.jpg")]]);
        let present = p("c.jpg");
        app.media.current_batch[0] = present.clone();

        app.apply_previous();

        assert_eq!(app.historique_state.recul_index, 1);
        assert_eq!(app.historique_state.lot_avant_recul[0], present);
    }

    #[test]
    fn apply_previous_deuxieme_ne_ecrase_pas_lot_avant_recul() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("b.jpg"), p("a.jpg")]]);
        app.media.current_batch[0] = p("c.jpg");

        app.apply_previous();
        let snap = app.historique_state.lot_avant_recul.clone();
        assert_eq!(snap[0], p("c.jpg"));

        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 2);
        assert_eq!(app.historique_state.lot_avant_recul, snap);
    }
```

- [ ] **Step 2: Lancer, constater RED**

```powershell
cargo test --locked --lib apply_previous_premier_clone apply_previous_deuxieme_ne_ecrase
```

Expected: FAIL `index out of bounds` ou `left: []` / `lot_avant_recul[0]` vide — pas de snapshot.

Le test pile vide reste vert (snapshot déjà vide).

- [ ] **Step 3: Snapshot après le garde vide, avant `kill_all_videos`**

Dans `apply_previous`, **après** le `if lot.is_empty() { ... return; }` et **avant** `self.kill_all_videos();` :

```rust
        if self.historique_state.recul_index == 0 {
            self.historique_state.lot_avant_recul = self.media.current_batch.clone();
        }
```

Ne pas extraire le helper dans cette tâche.

- [ ] **Step 4: Tests verts**

```powershell
cargo test --locked --lib apply_previous
```

Expected: tous les `apply_previous_*` passed (y compris cinq appuis, deux écrans, pile vide).

- [ ] **Step 5: Commit**

```powershell
git add src/app_media/lot.rs
git commit -m "feat: sauver le present au premier fond precedent reussi"
```

---

### Task 3: `apply_next` avance dans l’historique

**Files:**
- Modify: `src/app_media/lot.rs` (`apply_next` L108, `apply_previous` L455, imports L8–11)

Discriminateur **RED** : aujourd’hui `apply_next` → `apply_batch_on` remet `recul_index` à **0**. Depuis `recul_index == 2`, un suivant d’historique doit donner **1**.

- [ ] **Step 1: Tests RED**

```rust
    #[test]
    fn apply_previous_deux_puis_apply_next_un_laisse_recul_a_un() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("b.jpg"), p("a.jpg")]]);
        app.media.current_batch[0] = p("c.jpg");

        app.apply_previous();
        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 2);

        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 1);
        assert_eq!(app.historique_state.lot_avant_recul[0], p("c.jpg"));
    }

    #[test]
    fn apply_previous_trois_puis_apply_next_trois_revient_au_present() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(
            &mut app,
            vec![vec![p("m1.jpg"), p("m2.jpg"), p("m3.jpg")]],
        );
        app.media.current_batch[0] = p("present.jpg");

        app.apply_previous();
        app.apply_previous();
        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 3);

        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 2);
        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 1);
        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 0);
        assert_eq!(app.historique_state.lot_avant_recul[0], p("present.jpg"));
    }

    #[test]
    fn apply_next_sans_recul_laisse_recul_a_zero() {
        let mut app = fixture_test();
        assert_eq!(app.historique_state.recul_index, 0);
        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 0);
    }
```

`apply_next_sans_recul_laisse_recul_a_zero` **passe déjà** (filet). Les deux autres **échouent** (`recul_index` 0 au lieu de 1 / 2).

- [ ] **Step 2: Lancer, constater RED sur le discriminateur**

```powershell
cargo test --locked --lib apply_previous_deux_puis_apply_next_un
```

Expected: FAIL `assert_eq!(..., 1)` avec `left: 0`.

- [ ] **Step 3: Import `lot_precedent` + helper + `apply_next` + `apply_previous` allégé**

Imports :

```rust
use crate::rotation::{
    ecrans_du_lot, format_erreurs_lot, image_recyclable, lot_depuis_historique, lot_precedent,
    plan_batch, tirer_existant, MAX_TENTATIVES_TIRAGE,
};
```

Remplacer `apply_next` :

```rust
    pub(crate) fn apply_next(&mut self) {
        if self.historique_state.recul_index == 0 {
            self.apply_batch_on(None);
            return;
        }
        self.historique_state.recul_index -= 1;
        let mut lot = if self.historique_state.recul_index == 0 {
            lot_precedent(&self.historique_state.lot_avant_recul)
        } else {
            lot_depuis_historique(
                &self.historique_state.historique,
                self.historique_state.recul_index - 1,
            )
        };
        lot.retain(|(ecran, _)| self.ecran_utilisable(*ecran));
        if lot.is_empty() {
            self.historique_state.recul_index += 1;
            self.interface.status.poser(
                tr(self.interface.lang, TrKey::StatutAucunFondPrecedent),
                NiveauStatut::Avertissement,
            );
            return;
        }
        self.reposer_lot_historique(lot);
    }
```

Ne **pas** vider `lot_avant_recul` ici.

Extraire de `apply_previous` tout ce qui suit le snapshot (kill, boucle `poser_media`, `recul_index += 1`, raise, persist, toast) en :

```rust
    fn reposer_lot_historique(&mut self, lot: Vec<(usize, PathBuf)>) {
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
        for v in &self.media.videos {
            v.raise();
        }
        if self.media.seen.len() != seen_before || self.media.unreadable.len() != unreadable_before
        {
            self.persist_state();
        }
        let (texte, niveau) = if let Some(dernier) = last_err {
            let msg = format_erreurs_lot(nb_echecs, &dernier, self.interface.lang);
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

`apply_previous` devient :

```rust
    pub(super) fn apply_previous(&mut self) {
        let mut lot = lot_depuis_historique(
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
        if self.historique_state.recul_index == 0 {
            self.historique_state.lot_avant_recul = self.media.current_batch.clone();
        }
        self.reposer_lot_historique(lot);
        self.historique_state.recul_index += 1;
    }
```

- [ ] **Step 4: Tests verts**

```powershell
cargo test --locked --lib apply_previous apply_next_sans_recul
```

Expected: passed, y compris `apply_previous_deux_puis_apply_next_un` et `apply_previous_trois_puis_apply_next_trois`.

- [ ] **Step 5: Commit**

```powershell
git add src/app_media/lot.rs
git commit -m "feat: apply_next reprend la pile historique jusqu'au present"
```

---

### Task 4: `apply_batch_on` vide le snapshot

**Files:**
- Modify: `src/app_media/lot.rs` (`apply_batch_on` L118–119, tests)

- [ ] **Step 1: Tests RED**

Remplacer `apply_batch_on_remet_recul_index_a_zero` par :

```rust
    #[test]
    fn apply_batch_on_remet_recul_index_a_zero() {
        let mut app = fixture_test();
        app.historique_state.recul_index = 3;
        app.historique_state.lot_avant_recul = vec![p("c.jpg")];

        app.apply_batch_on(None);

        assert_eq!(app.historique_state.recul_index, 0);
        assert!(app.historique_state.lot_avant_recul.is_empty());
    }

    #[test]
    fn apply_next_au_present_vide_lot_avant_recul() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("b.jpg")]]);
        app.media.current_batch[0] = p("c.jpg");

        app.apply_previous();
        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 0);
        assert_eq!(app.historique_state.lot_avant_recul[0], p("c.jpg"));

        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 0);
        assert!(app.historique_state.lot_avant_recul.is_empty());
    }
```

- [ ] **Step 2: Lancer, constater RED**

```powershell
cargo test --locked --lib apply_batch_on_remet_recul apply_next_au_present_vide
```

Expected: FAIL `lot_avant_recul` encore rempli après `apply_batch_on` / second `apply_next`.

- [ ] **Step 3: Clear en tête de `apply_batch_on`**

Juste après `self.historique_state.recul_index = 0;` :

```rust
        self.historique_state.recul_index = 0;
        self.historique_state.lot_avant_recul.clear();
```

Rien d’autre dans `apply_batch_on`.

- [ ] **Step 4: Tests verts**

```powershell
cargo test --locked --lib apply_batch_on_remet apply_next_au_present apply_previous apply_next_sans
```

Expected: passed.

- [ ] **Step 5: Commit**

```powershell
git add src/app_media/lot.rs
git commit -m "fix: apply_batch_on vide lot_avant_recul avec le curseur"
```

---

### Task 5: Docs + filet

**Files:**
- Modify: `docs/UI.md` § Transport L35–39
- Modify: `docs/specs/2026-09-07-rotation-precedent-suivant.md` critères
- Modify: `docs/archive/BACKLOG-ROTATION-PRECEDENT-SUIVANT.md` (statut **après** filet ; laisser « pas fait » si on n’a pas recetté l’exe)
- Modify: `docs/archive/superpowers/plans/2026-09-07-backlog-cinq-entrees.md` (lien plan, optionnel)

- [ ] **Step 1: `docs/UI.md` Transport**

Remplacer le paragraphe Fond précédent / suivant par :

```markdown
- **◀◀ Fond précédent** : remonte jusqu'à 5 fonds de la session en cours
  (pas un toggle −1). Même geste au tray et via Win+Maj+P.
- **▶▶ Fond suivant** : si on a reculé, repose le lot quitté (puis le présent) ;
  hors recul, pose un lot neuf. Même règle pour le tick, le tray et Win+Maj+N.
  Désactivé si la rotation est arrêtée.
```

Supprimer la ligne « Écart connu » vers `BACKLOG-ROTATION-PRECEDENT-SUIVANT.md`.

- [ ] **Step 2: Filet tests + clippy + plafond**

```powershell
cargo test --locked --lib
cargo clippy --all-targets --locked -- -D warnings
pwsh -File tools/count_lignes_production.ps1
```

Expected: tests passed, clippy vert, aucun fichier production > 800. Si `lot.rs` dépasse 800 : **ne pas** créer un nouveau module ; raccourcir des commentaires du helper, pas le comportement.

- [ ] **Step 3: Spec critères**

Cocher dans `docs/specs/2026-09-07-rotation-precedent-suivant.md` ce que les tests couvrent (recul 1× / 3×, hors recul, pile vide). Laisser la recette exe **décochée** tant que `target\release\vitral.exe` du HEAD n’a pas été relancé.

Backlog : ne passer en « livré » **qu’après** recette manuelle (◀◀ puis ▶▶ → même image ; tick pareil).

- [ ] **Step 4: Commit docs**

```powershell
git add docs/UI.md docs/specs/2026-09-07-rotation-precedent-suivant.md
git commit -m "docs(UI): fond suivant reprend l'historique jusqu'au present"
```

Ne pas committer le reste du working tree docs (DPI, amorce, cinq-entrées hors sujet).

---

## Recette manuelle (pas un commit)

1. Fermer Vitral. `pwsh -File rebuild.ps1` depuis **ce** dépôt (`feat/rotation-precedent-suivant`), pas un worktree.
2. Rotation en cours. ◀◀ puis ▶▶ → **même** image.
3. ◀◀ ×3 puis ▶▶ ×3 → même pile ; ▶▶ encore → lot **neuf**.
4. Laisser le **tick** faire le rôle de ▶▶ pendant un recul.
5. Ban / étoile : pas de régression (timer déjà réarmé sur l’autre branche).

---

## Couverture spec

| Spec | Tâche |
|---|---|
| Champ `lot_avant_recul` | 1 |
| Snapshot premier Previous, pas si pile vide, pas au 2ᵉ | 2 |
| `apply_next` décrémente / restaure présent / `lot_precedent` | 3 |
| Ne pas vider le snapshot dans `apply_next` | 3 |
| Lot vide après décrément → undo curseur | 3 |
| `apply_batch_on` clear | 4 |
| Tick / tray / raccourci via `apply_next` | 3 (aucun code extra) |
| `docs/UI.md` | 5 |
| Recette exe | hors tâches, manuelle |
