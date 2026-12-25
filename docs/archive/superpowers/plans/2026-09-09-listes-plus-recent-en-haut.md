# Listes : plus récent en haut — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** À l’ouverture, bannis / favoris (Paramètres et table étendue) montrent le **dernier ajouté en haut** ; Debannir / Retirer / Ouvrir ciblent toujours le bon fichier.

**Architecture:** Les `Vec` persistés restent en append (`push` = plus récent en **fin**). Seul l’**affichage** inverse : `ordre_bans` rend `(n-1) … 0` au lieu d’un tri alpha ; `composer_lignes` et la liste Favoris itèrent `.rev()`. Pas d’horodatage. Dossiers, playlist Favoris, timer, `plan_batch` : hors périmètre.

**Tech Stack:** Rust, `cargo test --locked --lib`, egui (listes déjà en `bounded_scroll` / `ScrollArea`).

**Spec:** `docs/archive/BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md`

**Branche:** `feat/listes-plus-recent-en-haut` depuis `origin/main`. Ne pas coder sur `main`.

Déjà conforme (ne pas toucher) : `HistoriqueSession::pousser` (index 0 = plus récent), `Journal::ajouter_a` (idem), table **TOUT** / **VID** / **IMG**. Trop-plein de « vue » / second « en cours » : autre fiche.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| `src/folders.rs` | `ordre_bans` : indices du dernier `push` vers le plus ancien ; tests |
| `src/ui_parametres/bannis.rs` | inchangé (consomme déjà `ordre_bans` + `idx_reel`) |
| `src/ui_parametres/favoris.rs` | itérer les chemins du plus récent au plus ancien |
| `src/ui_bas/etendu.rs` | `composer_lignes` Favoris/Bannis en `.rev()` + test |
| `docs/UI.md` | convention d’ordre (plus « recette prévue ») |
| `docs/archive/BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md` | statut livré en fin de chantier |

Ne pas modifier : `src/app_media/actions.rs` (`banned.push`), `src/favoris.rs` `basculer` / `source_playlist` (ordre de rotation), `ordre_dossiers`, `historique_session.rs`, `journal.rs`.

Working tree : beaucoup de docs hors sujet. Ne **pas** les stager. Spec / plan / fiche de **ce** chantier seulement.

---

### Task 1: `ordre_bans` antichronologique

**Files:**
- Modify: `src/folders.rs` (`ordre_bans` + `mod tests`)

- [ ] **Step 1: Branche depuis `origin/main`**

```powershell
git fetch origin
git switch main
git pull origin main
git switch -c feat/listes-plus-recent-en-haut
```

Confirmer : `git branch --show-current` → `feat/listes-plus-recent-en-haut`.

Ne pas `git add` le reste du working tree docs.

- [ ] **Step 2: Remplacer le test alpha par le chrono (RED)**

Dans `src/folders.rs`, module `tests`, **remplacer** `ordre_bans_tri_alphabetique_insensible_casse` et ajuster `ordre_bans_indices_pointent_vers_elements_originaux` :

```rust
    #[test]
    fn ordre_bans_dernier_ajoute_en_tete() {
        let banned = vec![
            PathBuf::from("C:/images/Zebra.jpg"),
            PathBuf::from("C:/images/apple.jpg"),
            PathBuf::from("C:/images/Mango.jpg"),
        ];
        // push order : Zebra, apple, Mango → affichage Mango, apple, Zebra
        assert_eq!(ordre_bans(&banned), vec![2, 1, 0]);
    }

    #[test]
    fn ordre_bans_indices_pointent_vers_elements_originaux() {
        let banned = vec![
            PathBuf::from("C:/z/zz.jpg"),
            PathBuf::from("C:/a/aa.jpg"),
            PathBuf::from("C:/m/mm.jpg"),
        ];
        let reference = ["C:/z/zz.jpg", "C:/a/aa.jpg", "C:/m/mm.jpg"];
        let ordre = ordre_bans(&banned);
        assert_eq!(reference[ordre[0]], "C:/m/mm.jpg");
        assert_eq!(reference[ordre[2]], "C:/z/zz.jpg");
    }
```

Garder `ordre_bans_liste_vide`, `ordre_bans_element_unique`, `ordre_bans_preserve_tous_les_indices` tels quels.

- [ ] **Step 3: Lancer les tests `ordre_bans` (doivent échouer)**

```powershell
cargo test --locked --lib ordre_bans -- --nocapture
```

Attendu : `ordre_bans_dernier_ajoute_en_tete` FAIL (`left` encore `[1, 2, 0]`). `ordre_bans_indices_pointent_vers_elements_originaux` FAIL (premier encore `C:/a/aa.jpg`).

- [ ] **Step 4: Implémentation minimale**

Remplacer le corps et le doc-comment de `ordre_bans` :

```rust
/// Indices de `banned` du plus récent au plus ancien.
///
/// `banned.push` ajoute en fin : l'index le plus grand est le dernier ban.
/// Les actions UI doivent utiliser ces indices pour cibler le Vec original
/// (Debannir / Corbeille), pas la position à l'écran.
pub fn ordre_bans(banned: &[PathBuf]) -> Vec<usize> {
    (0..banned.len()).rev().collect()
}
```

- [ ] **Step 5: Relancer les tests**

```powershell
cargo test --locked --lib ordre_bans -- --nocapture
```

Attendu : tous les `ordre_bans_*` PASS. `bannis.rs` n’a pas besoin de diff : `for &idx_reel in &ordre` affiche déjà dans l’ordre retourné.

- [ ] **Step 6: Commit**

```powershell
git add src/folders.rs
git commit -m "fix: Bannis, dernier ajouté en tête (plus de tri alpha)"
```

---

### Task 2: Table étendue FAVORIS / BANNIS

**Files:**
- Modify: `src/ui_bas/etendu.rs` (`composer_lignes` + tests)

- [ ] **Step 1: Test d’ordre (RED)**

Après `favoris_et_bannis_viennent_des_listes_existantes`, ajouter :

```rust
    #[test]
    fn favoris_et_bannis_dernier_ajoute_en_tete() {
        let fav = vec![p("old-fav.jpg"), p("new-fav.jpg")];
        let ban = vec![p("old-ban.jpg"), p("new-ban.jpg")];
        let favs = composer_lignes(FiltreEtendu::Favoris, &HistoriqueSession::default(), &[], &fav, &ban, est_vid);
        let bans = composer_lignes(FiltreEtendu::Bannis, &HistoriqueSession::default(), &[], &fav, &ban, est_vid);
        assert_eq!(
            favs.iter().map(|e| e.path.clone()).collect::<Vec<_>>(),
            vec![p("new-fav.jpg"), p("old-fav.jpg")]
        );
        assert_eq!(
            bans.iter().map(|e| e.path.clone()).collect::<Vec<_>>(),
            vec![p("new-ban.jpg"), p("old-ban.jpg")]
        );
    }
```

`HistoriqueSession` est déjà importé dans le module de tests (`session_avec`).

- [ ] **Step 2: Lancer le test (FAIL)**

```powershell
cargo test --locked --lib favoris_et_bannis_dernier_ajoute_en_tete -- --nocapture
```

Attendu : FAIL, premier chemin encore `old-fav.jpg` / `old-ban.jpg`.

- [ ] **Step 3: `.rev()` sur les deux branches**

Dans `composer_lignes` :

```rust
        FiltreEtendu::Favoris => favoris
            .iter()
            .rev()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| EntreeHistorique {
                ecran: ecran_de(p, session, lot_courant),
                path: p.clone(),
                at: None,
            })
            .collect(),
        FiltreEtendu::Bannis => bannis
            .iter()
            .rev()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| EntreeHistorique {
                ecran: ecran_de(p, session, lot_courant),
                path: p.clone(),
                at: None,
            })
            .collect(),
```

Le test à un seul élément `favoris_et_bannis_viennent_des_listes_existantes` reste valide.

- [ ] **Step 4: Relancer**

```powershell
cargo test --locked --lib -- etendu
```

Si le filtre `-- etendu` est trop large, lancer aussi :

```powershell
cargo test --locked --lib favoris_et_bannis -- --nocapture
cargo test --locked --lib tout_rend_le_journal_session -- --nocapture
```

Attendu : PASS. TOUT inchangé (déjà antichrono).

- [ ] **Step 5: Commit**

```powershell
git add src/ui_bas/etendu.rs
git commit -m "fix: table FAVORIS/BANNIS, dernier ajouté en tête"
```

---

### Task 3: Paramètres → Favoris

**Files:**
- Modify: `src/ui_parametres/favoris.rs`

Pas de test unitaire sur `poser` (egui). Le contrat est le même que `composer_lignes` : le `Vec` persisté n’est pas inversé, seule la boucle d’affichage l’est. `basculer` / `open_in_viewer` restent sur le **chemin**.

- [ ] **Step 1: Itérer à l’envers**

Remplacer `for path in &chemins` par :

```rust
            let chemins = app.state.favoris.clone();
            let h = super::hauteur_liste_bannis(ui.available_height());
            bounded_scroll(ui, "favoris_scroll", h, |ui| {
                for path in chemins.iter().rev() {
```

- [ ] **Step 2: Tests lib (régression Favoris métier)**

```powershell
cargo test --locked --lib favoris:: -- --nocapture
```

Attendu : PASS (`basculer` push en fin inchangé → playlist dans l’ordre d’ajout).

- [ ] **Step 3: Commit**

```powershell
git add src/ui_parametres/favoris.rs
git commit -m "fix: liste Favoris Paramètres, dernier ajouté en tête"
```

---

### Task 4: Docs + batterie

**Files:**
- Modify: `docs/UI.md`, `docs/archive/BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md`

- [ ] **Step 1: `UI.md` — table session**

Remplacer la puce « Recette prévue » par :

```markdown
- Listes événementielles (bannis, favoris, table FAVORIS/BANNIS, journal session) : **plus récent en haut**. Dossiers : tri Nom / Ajout / Avancement inchangé — [`BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md`](../../BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md).
```

- [ ] **Step 2: Fiche backlog — statut**

En-tête :

```markdown
**Statut :** livré (affichage). Recette manuelle 2 écrans encore utile (en-cours en tête vs trop-plein « vue » : autre fiche).
```

Ne pas marquer clos le trop-plein « vue ».

- [ ] **Step 3: Batterie**

```powershell
cargo test --locked --lib
```

Attendu : 0 failed.

- [ ] **Step 4: Commit docs de ce chantier seulement**

```powershell
git add docs/UI.md docs/archive/BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md docs/archive/superpowers/plans/2026-09-09-listes-plus-recent-en-haut.md
git commit -m "docs: convention listes plus récent en haut"
```

---

### Task 5: Recette manuelle

Pas de code. Sur le binaire de **cette** branche (pas un `target\release` d’un autre worktree).

- [x] Paramètres → Bannis : bannir un fichier dont le nom est **après** Z dans l’alpha → il est **en haut**. Debannir cette ligne retire **ce** fichier.
- [x] Paramètres → Favoris : dernier étoile en haut ; Retirer retire **ce** chemin.
- [x] Table **FAVORIS** / **BANNIS** : même ordre que les onglets Paramètres.
- [x] Table **TOUT** : encore le plus récent en haut (régression).
- [x] Paramètres → Dossiers, tri Nom : toujours alpha (pas un dump chrono).
- [x] Profil Favoris en rotation : l’ordre de playlist n’a **pas** à suivre l’écran (volontaire).

Recette validée 2026-09-09.

---

## Hors périmètre (rappel)

- `BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`
- Flash ~1 s après ban/fav, raccourcis, timer, `plan_batch`
- Inverser `config.banned` / `state.favoris` sur disque
- Champ date dans le JSON
