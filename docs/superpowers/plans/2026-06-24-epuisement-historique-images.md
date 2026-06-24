# Epuisement par historique des images vues - Plan d'implementation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Arreter la rotation quand toutes les images vues d'un dossier ont ete affichees, l'indiquer dans l'interface (compteur vues/total par dossier), persister l'historique des images vues entre lancements, et permettre une reinitialisation manuelle par dossier ou globale.

**Architecture:** Un fichier d'etat `state.json` separe de `config.json` stocke la liste `seen` des images deja affichees. La `Playlist` ne remelange plus a l'epuisement : elle s'arrete. A chaque fond applique, l'App ajoute les chemins a `seen` et sauvegarde l'etat. L'interface derive l'etat epuise depuis les listes d'images mises en cache au scan et l'ensemble `seen` en memoire (aucune relecture disque par frame).

**Tech Stack:** Rust, serde / serde_json, eframe / egui, windows (IDesktopWallpaper).

**Contraintes transverses (toutes les taches) :** pas d'emoji (code et doc) ; un test qui echoue avant / passe apres chaque point ; suite complete verte en fin de tache (`cargo test`) ; pas de warning clippy (`cargo clippy`). Avant de coder, verifier le depot : dossier `iwallpaper`, branche `main`, remote `github.com/Sauldu/iwallpaper`.

---

## File Structure

- **Create:** `src/state.rs` — persistance de l'historique des images vues (`State { seen: Vec<PathBuf> }`, load/save), calque sur `config.rs`.
- **Modify:** `src/scanner.rs` — `Playlist::next_batch` ne remelange plus (renvoie un lot partiel puis `None`) ; ajout `Playlist::is_exhausted`. Tests adaptes.
- **Modify:** `src/main.rs` — declaration du module `state` ; champs App (`state`, `state_path`, `seen: HashSet<PathBuf>`, `folder_images: Vec<Vec<PathBuf>>`) ; `refresh` filtre les vues et purge les orphelins ; `apply_next` / `replace_on_screen` marquent les images vues et sauvegardent ; fonction pure `rotation_status` ; UI compteur vues/total + boutons de reinitialisation.

---

## Task 1: Module state.rs (persistance de l'historique)

**Files:**
- Create: `src/state.rs`
- Modify: `src/main.rs` (declaration `mod state;` uniquement, sans usage encore)

- [ ] **Step 1: Ecrire le module avec ses tests**

Creer `src/state.rs` :

```rust
//! Persistance de l'historique des images deja affichees.
//!
//! Fichier distinct de la configuration : il change a chaque fond applique,
//! alors que `config.json` n'est ecrit que sur action utilisateur. L'isoler
//! garde la config propre et l'etat robuste au crash.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Etat persiste : ensemble des images deja affichees au moins une fois.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Chemins des images deja affichees (vues), serialises en liste.
    #[serde(default)]
    pub seen: Vec<PathBuf>,
}

impl State {
    /// Charge l'etat depuis `path`, ou renvoie un etat vide si le fichier est
    /// absent ou invalide.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Ecrit l'etat sur disque. Appelee apres chaque fond applique et apres
    /// une reinitialisation.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Genere un chemin de fichier temporaire unique (sans dependance externe).
    fn temp_path(tag: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("wr_state_{tag}_{}_{n}.json", std::process::id()))
    }

    #[test]
    fn round_trip_preserve_les_donnees() {
        let path = temp_path("roundtrip");
        let state = State {
            seen: vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("D:/b/y.png")],
        };
        state.save(&path).unwrap();
        let loaded = State::load(&path);
        assert_eq!(state, loaded);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fichier_absent_renvoie_vide() {
        let path = temp_path("absent");
        let _ = std::fs::remove_file(&path); // garantit l'absence
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        assert_eq!(loaded, State::default());
    }

    #[test]
    fn fichier_invalide_renvoie_vide() {
        let path = temp_path("invalide");
        std::fs::write(&path, "ceci n'est pas du json").unwrap();
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_seen_migre_vers_vide() {
        let path = temp_path("migr");
        std::fs::write(&path, "{}").unwrap();
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        let _ = std::fs::remove_file(&path);
    }
}
```

Ajouter la declaration du module dans `src/main.rs`, dans le bloc des `mod` (entre `mod startup;` et `mod tray;` pour respecter l'ordre alphabetique des declarations existantes `config, hotkeys, instance, scanner, shellops, startup, tray, wallpaper`) :

```rust
mod state;
```

Note : `state` n'etant pas encore utilise, ajouter temporairement rien de plus ; le module est exerce par ses tests. Si clippy/rustc signale `mod state` inutilise, ce ne sera pas le cas car ses tests le referencent ; aucune annotation n'est requise.

- [ ] **Step 2: Lancer les tests du module**

Run: `cargo test --lib state`
Expected: les 4 tests `state::tests::*` PASS.

- [ ] **Step 3: Verifier la suite complete et clippy**

Run: `cargo test` puis `cargo clippy`
Expected: tout vert, aucun warning.

- [ ] **Step 4: Commit**

```bash
git add src/state.rs src/main.rs
git commit -m "feat(state): persistance de l'historique des images vues"
```

---

## Task 2: Playlist sans remelange (arret a l'epuisement)

**Files:**
- Modify: `src/scanner.rs` (methode `next_batch`, ajout `is_exhausted`, tests)

- [ ] **Step 1: Adapter les tests existants pour le nouveau comportement**

Dans `src/scanner.rs`, le module `#[cfg(test)]` contient des tests qui supposent le remelange. Remplacer ces trois tests par la version "arret a l'epuisement".

Remplacer `remove_elimine_toutes_les_occurrences_durablement` (la boucle de 20 tirages depasse la longueur et paniquerait sur `unwrap` une fois epuise) par :

```rust
    #[test]
    fn remove_elimine_toutes_les_occurrences_durablement() {
        // Entree avec doublons : toutes les occurrences doivent disparaitre.
        let mut pl = Playlist::new(vec![
            PathBuf::from("a"),
            PathBuf::from("b"),
            PathBuf::from("a"),
            PathBuf::from("c"),
        ]);
        pl.remove(Path::new("a"));
        assert_eq!(pl.len(), 2);
        // Aucun tirage restant n'est "a" (on ne depasse pas la longueur).
        while let Some(batch) = pl.next_batch(1) {
            assert_ne!(batch[0], PathBuf::from("a"));
        }
    }
```

Remplacer `batch_a_la_taille_du_nombre_d_ecrans` par :

```rust
    #[test]
    fn batch_a_la_taille_du_nombre_d_ecrans_puis_partiel_puis_none() {
        let paths = vec![PathBuf::from("a"), PathBuf::from("b"), PathBuf::from("c")];
        let mut pl = Playlist::new(paths);
        // Premier lot plein.
        assert_eq!(pl.next_batch(3).unwrap().len(), 3);
        // Plus rien : epuise, on renvoie None (pas de remelange).
        assert!(pl.is_exhausted());
        assert_eq!(pl.next_batch(1), None);
    }
```

Remplacer `remelange_en_bout_de_liste` par :

```rust
    #[test]
    fn lot_partiel_quand_count_depasse_le_restant() {
        let paths = vec![PathBuf::from("a"), PathBuf::from("b"), PathBuf::from("c")];
        let mut pl = Playlist::new(paths);
        // 2 deja tires, il reste 1 image.
        let _ = pl.next_batch(2).unwrap();
        // Demande de 3, mais une seule reste : lot partiel de taille 1.
        let last = pl.next_batch(3).unwrap();
        assert_eq!(last.len(), 1);
        // Ensuite epuise.
        assert_eq!(pl.next_batch(1), None);
    }
```

Le test `playlist_vide_renvoie_none` reste valide (curseur 0 >= longueur 0 -> None) et n'est pas modifie. Le test `aucune_repetition_avant_epuisement` reste valide (un seul cycle, jamais depasse) et n'est pas modifie.

- [ ] **Step 2: Lancer les tests pour les voir echouer**

Run: `cargo test --lib scanner`
Expected: FAIL — `batch_a_la_taille_..._puis_none` et `lot_partiel_...` echouent (l'ancien `next_batch` remelange et ne renvoie jamais `None`), et `is_exhausted` n'existe pas encore (erreur de compilation).

- [ ] **Step 3: Reecrire next_batch et ajouter is_exhausted**

Dans `src/scanner.rs`, remplacer la methode `next_batch` (et sa doc) par la version sans remelange, et ajouter `is_exhausted`. Bloc cible actuel (lignes ~88-108) :

```rust
    /// Renvoie les `count` prochaines images (une par écran), remélangeant
    /// le lot complet quand le curseur atteint la fin.
    ///
    /// Renvoie `None` si la playlist est vide. Si `count` dépasse le nombre
    /// d'images, certaines images peuvent apparaître plusieurs fois dans le
    /// même batch (cas d'un seul fichier pour plusieurs écrans).
    pub fn next_batch(&mut self, count: usize) -> Option<Vec<PathBuf>> {
        if self.order.is_empty() {
            return None;
        }
        let mut batch = Vec::with_capacity(count);
        for _ in 0..count {
            if self.cursor >= self.order.len() {
                self.order.shuffle(&mut rand::thread_rng());
                self.cursor = 0;
            }
            batch.push(self.order[self.cursor].clone());
            self.cursor += 1;
        }
        Some(batch)
    }
```

Le remplacer par :

```rust
    /// Renvoie les prochaines images (une par écran) sans jamais remélanger.
    ///
    /// Avance le curseur d'au plus `count` éléments. Renvoie un lot partiel
    /// (de 1 à `count` éléments) quand il reste moins d'images que d'écrans,
    /// puis `None` une fois la liste épuisée. À l'épuisement, la rotation
    /// s'arrête : aucune image n'est reproposée tant qu'un nouveau cycle n'est
    /// pas relancé (réinitialisation manuelle ou nouvelles images).
    pub fn next_batch(&mut self, count: usize) -> Option<Vec<PathBuf>> {
        if self.cursor >= self.order.len() {
            return None;
        }
        let mut batch = Vec::with_capacity(count);
        while batch.len() < count && self.cursor < self.order.len() {
            batch.push(self.order[self.cursor].clone());
            self.cursor += 1;
        }
        Some(batch)
    }

    /// Indique si toutes les images de la playlist ont été tirées (curseur en
    /// bout de liste). Une playlist vide est considérée épuisée.
    pub fn is_exhausted(&self) -> bool {
        self.cursor >= self.order.len()
    }
```

L'import `use rand::seq::SliceRandom;` reste utilise par `Playlist::new` (le `shuffle` initial), donc ne pas le retirer.

- [ ] **Step 4: Lancer les tests pour les voir passer**

Run: `cargo test --lib scanner`
Expected: tous les tests `scanner::tests::*` PASS.

- [ ] **Step 5: Suite complete et clippy**

Run: `cargo test` puis `cargo clippy`
Expected: tout vert, aucun warning.

- [ ] **Step 6: Commit**

```bash
git add src/scanner.rs
git commit -m "feat(scanner): la playlist s'arrete a l'epuisement (plus de remelange)"
```

---

## Task 3: Statut de rotation (fonction pure) et cablage de l'etat dans l'App

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Ecrire le test de la fonction pure rotation_status**

Dans `src/main.rs`, dans le module `#[cfg(test)] mod hotkey_ui_tests` (renommer le `use` n'est pas necessaire ; ajouter un import dedie), ajouter ces tests. D'abord etendre le `use super::...` existant pour importer `RotationStatus` et `rotation_status` :

```rust
    use super::{build_combo_str, egui_key_to_code, rotation_status, RotationStatus};
```

Puis ajouter les tests :

```rust
    #[test]
    fn statut_aucune_image_quand_total_nul() {
        assert_eq!(rotation_status(0, 0), RotationStatus::NoImages);
    }

    #[test]
    fn statut_toutes_vues_quand_aucune_restante() {
        assert_eq!(rotation_status(10, 0), RotationStatus::AllSeen);
    }

    #[test]
    fn statut_restantes_sinon() {
        assert_eq!(rotation_status(10, 3), RotationStatus::Remaining(3));
    }
```

- [ ] **Step 2: Lancer pour voir l'echec de compilation**

Run: `cargo test rotation_status`
Expected: FAIL — `rotation_status` et `RotationStatus` n'existent pas (erreur de compilation des tests).

- [ ] **Step 3: Implementer RotationStatus et rotation_status**

Dans `src/main.rs`, ajouter pres des autres types de haut niveau (par exemple juste avant `struct App`) :

```rust
/// Resultat de l'evaluation de l'etat de rotation, pour le libelle de statut.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RotationStatus {
    /// Aucune image scannee (dossiers vides ou non rafraichis).
    NoImages,
    /// Des images existent mais toutes ont deja ete vues.
    AllSeen,
    /// Nombre d'images encore non vues a proposer.
    Remaining(usize),
}

/// Determine l'etat de rotation a partir du total d'images scannees (hors
/// bannies) et du nombre d'images non encore vues. Fonction pure (testable).
fn rotation_status(total: usize, unseen: usize) -> RotationStatus {
    if total == 0 {
        RotationStatus::NoImages
    } else if unseen == 0 {
        RotationStatus::AllSeen
    } else {
        RotationStatus::Remaining(unseen)
    }
}
```

- [ ] **Step 4: Lancer pour voir passer**

Run: `cargo test rotation_status`
Expected: les 3 tests PASS.

- [ ] **Step 5: Ajouter les champs d'etat a l'App**

Dans `src/main.rs`, ajouter en tete du fichier l'import :

```rust
use std::collections::HashSet;
```

(le placer pres de `use std::path::PathBuf;`).

Ajouter dans la struct `App` (apres le champ `playlist: Option<Playlist>,`) les champs :

```rust
    /// Historique persiste des images deja affichees.
    state: state::State,
    /// Chemin du fichier d'etat (a cote de l'executable).
    state_path: PathBuf,
    /// Ensemble en memoire des images vues, pour des tests d'appartenance O(1).
    seen: HashSet<PathBuf>,
    /// Images non bannies scannees par dossier (parallele a config.folders),
    /// rempli au refresh ; sert au compteur vues/total sans relecture disque.
    folder_images: Vec<Vec<PathBuf>>,
```

Dans `App::new`, apres le chargement de `config` (`let config = Config::load(&config_path);`), ajouter :

```rust
        let state_path = state_path();
        let state = state::State::load(&state_path);
        let seen: HashSet<PathBuf> = state.seen.iter().cloned().collect();
```

Et dans le litteral `Self { ... }`, apres `playlist: None,`, ajouter :

```rust
            state,
            state_path,
            seen,
            folder_images: Vec::new(),
```

Ajouter la fonction chemin pres de `config_path()` :

```rust
/// Chemin du fichier d'etat (a cote de l'executable).
fn state_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("state.json")))
        .unwrap_or_else(|| PathBuf::from("state.json"))
}
```

- [ ] **Step 6: Ajouter le helper de sauvegarde d'etat**

Dans `impl App`, pres de `persist` (qui sauvegarde la config), ajouter un helper symetrique pour l'etat :

```rust
    /// Synchronise `state.seen` depuis l'ensemble en memoire et sauvegarde
    /// l'etat. Tout echec d'ecriture est signale dans la barre de statut.
    fn persist_state(&mut self) {
        let mut seen: Vec<PathBuf> = self.seen.iter().cloned().collect();
        seen.sort();
        self.state.seen = seen;
        if let Err(e) = self.state.save(&self.state_path) {
            self.status = format!("Erreur sauvegarde etat: {e}");
        }
    }
```

- [ ] **Step 7: Compiler (champs encore inutilises tolereront un warning ?)**

Run: `cargo build`
Expected: compile. Si `folder_images`, `seen` ou `persist_state` declenchent un warning "jamais lu/utilise", c'est attendu a ce stade ; ils seront cables aux taches 4 et 5 dans la meme session de travail. Ne pas ajouter d'`#[allow(dead_code)]` : passer directement a la tache 4 sans commit intermediaire si le warning bloque, OU committer avec le warning tolere. Pour garder des commits propres, regrouper cette tache 3 avec la tache 4 dans le meme commit (voir tache 4, step final).

- [ ] **Step 8: Verifier les tests purs**

Run: `cargo test rotation_status state scanner`
Expected: tout vert.

(Pas de commit ici : le commit a lieu en fin de tache 4 pour eviter un etat intermediaire avec champs inutilises.)

---

## Task 4: refresh, apply_next et replace_on_screen pilotent l'historique

**Files:**
- Modify: `src/main.rs` (`refresh`, `apply_next`, `replace_on_screen`)

- [ ] **Step 1: Reecrire refresh (filtre les vues, purge les orphelins, cache par dossier)**

Dans `src/main.rs`, remplacer la methode `refresh` actuelle :

```rust
    fn refresh(&mut self) {
        let banned = &self.config.banned;
        let paths: Vec<PathBuf> = scan_folders(&self.config.folders)
            .into_iter()
            .filter(|p| !banned.contains(p))
            .collect();
        let count = paths.len();
        self.playlist = Some(Playlist::new(paths));
        self.status = format!("{count} image(s) trouvée(s)");
    }
```

par :

```rust
    /// (Re)scanne les dossiers et reconstruit la playlist avec les seules images
    /// non bannies et non vues. Met a jour le cache par dossier, purge de
    /// l'historique les images qui ont disparu, puis fixe le statut.
    fn refresh(&mut self) {
        let banned = &self.config.banned;

        // Scan par dossier : conserve la correspondance pour le compteur UI.
        let mut all: Vec<PathBuf> = Vec::new();
        self.folder_images = self
            .config
            .folders
            .iter()
            .map(|folder| {
                let imgs: Vec<PathBuf> = scan_folders(std::slice::from_ref(folder))
                    .into_iter()
                    .filter(|p| !banned.contains(p))
                    .collect();
                all.extend(imgs.iter().cloned());
                imgs
            })
            .collect();

        // Purge des orphelins : ne garder dans `seen` que des images encore
        // presentes au scan (fichier supprime ou dossier retire de la config).
        let present: HashSet<&PathBuf> = all.iter().collect();
        let before = self.seen.len();
        self.seen.retain(|p| present.contains(p));
        if self.seen.len() != before {
            self.persist_state();
        }

        // Images encore a voir = scannees, non vues.
        let unseen: Vec<PathBuf> = all
            .iter()
            .filter(|p| !self.seen.contains(*p))
            .cloned()
            .collect();
        let total = all.len();
        let remaining = unseen.len();
        self.playlist = Some(Playlist::new(unseen));

        self.status = match rotation_status(total, remaining) {
            RotationStatus::NoImages => "Aucune image. Clique sur Rafraîchir.".into(),
            RotationStatus::AllSeen => "Toutes les images ont été vues. Recommencer ?".into(),
            RotationStatus::Remaining(n) => format!("{n} image(s) à voir"),
        };
    }
```

- [ ] **Step 2: Reecrire apply_next (marque les vues, arret a l'epuisement)**

Remplacer la methode `apply_next` actuelle :

```rust
    fn apply_next(&mut self) {
        let Some(pl) = self.playlist.as_mut() else {
            return;
        };
        if pl.is_empty() {
            self.status = "Aucune image. Clique sur Rafraîchir.".into();
            self.running = false;
            return;
        }
        if let Some(batch) = pl.next_batch(self.monitor_count as usize) {
            self.previous_batch = std::mem::take(&mut self.current_batch);
            for (i, path) in batch.iter().enumerate() {
                if let Err(e) = wallpaper::set_wallpaper(&self.dw, i as u32, path) {
                    self.status = format!("Erreur: {e}");
                    return;
                }
            }
            self.current_batch = batch;
            self.status = "Fond(s) appliqué(s)".into();
        }
    }
```

par :

```rust
    /// Applique un batch d'images (une par moniteur) immédiatement, marque les
    /// images affichées comme vues et persiste l'historique. À l'épuisement,
    /// arrête la rotation et l'indique.
    fn apply_next(&mut self) {
        let Some(pl) = self.playlist.as_mut() else {
            return;
        };
        let Some(batch) = pl.next_batch(self.monitor_count as usize) else {
            // Plus aucune image non vue : arrêt complet.
            self.running = false;
            self.status = "Toutes les images ont été vues. Recommencer ?".into();
            return;
        };
        self.previous_batch = std::mem::take(&mut self.current_batch);
        for (i, path) in batch.iter().enumerate() {
            if let Err(e) = wallpaper::set_wallpaper(&self.dw, i as u32, path) {
                self.status = format!("Erreur: {e}");
                return;
            }
        }
        for path in &batch {
            self.seen.insert(path.clone());
        }
        self.persist_state();
        self.current_batch = batch;
        // Si la playlist est maintenant épuisée (dernier lot, éventuellement
        // partiel), on le signale et on arrête la rotation.
        if self.playlist.as_ref().map(|p| p.is_exhausted()).unwrap_or(true) {
            self.running = false;
            self.status = "Dernières images. Toutes les images ont été vues.".into();
        } else {
            self.status = "Fond(s) appliqué(s)".into();
        }
    }
```

- [ ] **Step 3: Mettre a jour replace_on_screen (marque la vue)**

Remplacer la methode `replace_on_screen` actuelle :

```rust
    fn replace_on_screen(&mut self, i: usize) {
        if let Some(pl) = self.playlist.as_mut() {
            if let Some(mut batch) = pl.next_batch(1) {
                let path = batch.remove(0);
                if wallpaper::set_wallpaper(&self.dw, i as u32, &path).is_ok()
                    && i < self.current_batch.len()
                {
                    self.current_batch[i] = path;
                }
            }
        }
    }
```

par :

```rust
    /// Tire une nouvelle image non vue pour l'écran `i` et l'applique. Marque
    /// l'image vue et persiste l'historique. Sans image disponible, ne fait rien.
    fn replace_on_screen(&mut self, i: usize) {
        let Some(pl) = self.playlist.as_mut() else {
            return;
        };
        let Some(mut batch) = pl.next_batch(1) else {
            return;
        };
        let path = batch.remove(0);
        if wallpaper::set_wallpaper(&self.dw, i as u32, &path).is_ok()
            && i < self.current_batch.len()
        {
            self.current_batch[i] = path.clone();
        }
        self.seen.insert(path);
        self.persist_state();
    }
```

- [ ] **Step 4: Compiler et lancer la suite**

Run: `cargo build` puis `cargo test`
Expected: compile sans warning de champ inutilise (sauf `folder_images` qui n'est lu qu'a la tache 5 ; il est ecrit ici donc plus de warning "jamais lu" si l'UI ne le lit pas encore — pour eviter ce warning, la tache 5 suit immediatement. Si le warning subsiste, ne pas committer avant la tache 5). Tous les tests PASS.

Note : `is_empty` de `Playlist` n'est plus appele par l'App ; il reste utilise par ses propres tests scanner, donc pas de suppression.

- [ ] **Step 5: Verification manuelle rapide (optionnelle mais recommandee)**

Run: `cargo run`
Verifier : ajouter un dossier de quelques images, Demarrer, observer la rotation, puis l'arret avec le message "Toutes les images ont été vues" une fois le tour fait. Fermer. Verifier qu'un fichier `state.json` est cree a cote de l'executable (`target/debug/state.json`) et contient les chemins vus.

- [ ] **Step 6: Commit (regroupe taches 3 et 4)**

```bash
git add src/main.rs
git commit -m "feat(rotation): historique des images vues, arret a l'epuisement"
```

---

## Task 5: Interface — compteur vues/total et reinitialisation

**Files:**
- Modify: `src/main.rs` (bloc UI de la liste des dossiers, dans `eframe::App::update`)

- [ ] **Step 1: Afficher le compteur vues/total et un bouton Recommencer par dossier**

Dans `src/main.rs`, dans le bloc qui liste les dossiers (actuellement) :

```rust
            ui.add_space(4.0);
            ui.label("Dossiers :");
            let mut to_remove = None;
            egui::ScrollArea::vertical()
                .max_height(140.0)
                .show(ui, |ui| {
                    for (i, f) in self.config.folders.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.small_button("✕").clicked() {
                                to_remove = Some(i);
                            }
                            let full = f.display().to_string();
                            // Troncature manuelle (debut elide) : l'option
                            // `Label::truncate()` d'egui provoque une boucle de
                            // repaint permanente (la largeur du galley oscille).
                            // On garde le chemin complet au survol.
                            ui.label(elide_start(&full, 52)).on_hover_text(&full);
                        });
                    }
                });
            if let Some(i) = to_remove {
                self.config.folders.remove(i);
                self.persist();
            }
```

le remplacer par (ajout du compteur, de l'etiquette epuise et du bouton Recommencer par dossier ; les images du dossier viennent du cache `folder_images`) :

```rust
            ui.add_space(4.0);
            ui.label("Dossiers :");
            let mut to_remove = None;
            let mut reset_folder = None;
            egui::ScrollArea::vertical()
                .max_height(140.0)
                .show(ui, |ui| {
                    for (i, f) in self.config.folders.iter().enumerate() {
                        // Compteur vues/total derive du cache et de l'ensemble seen
                        // (aucune relecture disque). Cache vide avant le 1er refresh.
                        let images = self.folder_images.get(i);
                        let total = images.map(|v| v.len()).unwrap_or(0);
                        let seen = images
                            .map(|v| v.iter().filter(|p| self.seen.contains(*p)).count())
                            .unwrap_or(0);
                        ui.horizontal(|ui| {
                            if ui.small_button("✕").clicked() {
                                to_remove = Some(i);
                            }
                            let full = f.display().to_string();
                            // Troncature manuelle (debut elide) : `Label::truncate()`
                            // provoque une boucle de repaint permanente. Chemin
                            // complet au survol.
                            ui.label(elide_start(&full, 40)).on_hover_text(&full);
                            // Compteur vues/total ; "epuise" quand tout est vu.
                            if total > 0 && seen >= total {
                                ui.colored_label(
                                    egui::Color32::from_rgb(180, 140, 0),
                                    format!("epuise {seen}/{total}"),
                                );
                            } else {
                                ui.label(format!("{seen}/{total}"));
                            }
                            // Recommencer ce dossier : actif seulement si des
                            // images de ce dossier sont vues.
                            if seen > 0 && ui.small_button("Recommencer").clicked() {
                                reset_folder = Some(i);
                            }
                        });
                    }
                });
            if let Some(i) = to_remove {
                self.config.folders.remove(i);
                // Garder le cache aligne sur la liste des dossiers.
                if i < self.folder_images.len() {
                    self.folder_images.remove(i);
                }
                self.persist();
            }
            if let Some(i) = reset_folder {
                if let Some(images) = self.folder_images.get(i) {
                    for p in images.clone() {
                        self.seen.remove(&p);
                    }
                }
                self.persist_state();
                self.refresh();
            }
```

- [ ] **Step 2: Ajouter le bouton global de reinitialisation**

Toujours dans `update`, juste apres le bloc de la liste des dossiers ci-dessus (avant le `ui.separator();` qui precede le champ Intervalle), ajouter :

```rust
            if ui.button("Tout réinitialiser le cycle").clicked() {
                self.seen.clear();
                self.persist_state();
                self.refresh();
                self.status = "Cycle réinitialisé.".into();
            }
```

- [ ] **Step 3: Compiler et lancer la suite**

Run: `cargo build` puis `cargo test`
Expected: compile sans warning ; tous les tests PASS. `folder_images` est desormais lu (compteur), plus de warning.

- [ ] **Step 4: Verifier clippy**

Run: `cargo clippy`
Expected: aucun warning.

- [ ] **Step 5: Verification manuelle**

Run: `cargo run`
Verifier : compteur `vues/total` qui progresse pendant la rotation ; un dossier passe a "epuise" ; bouton "Recommencer" sur un dossier remet son compteur a 0 et relance ; "Tout réinitialiser le cycle" repart de zero ; le message d'arret apparait quand tout est vu. Verifier la persistance : fermer puis relancer, les compteurs refletent l'historique sauvegarde (apres un Rafraichir si necessaire).

- [ ] **Step 6: Commit**

```bash
git add src/main.rs
git commit -m "feat(ui): compteur vues/total par dossier et reinitialisation du cycle"
```

---

## Task 6: Mise a jour de la memoire projet et synthese

**Files:**
- Modify: `<session>\.claude\projects\C--<session>\memory\MEMORY.md` et fichier memoire dedie

- [ ] **Step 1: Consigner la fonctionnalite en memoire projet**

Creer un fichier memoire `epuisement-historique-images.md` (type project) resumant : historique des vues persiste dans `state.json` (separe de `config.json`), playlist qui s'arrete a l'epuisement, compteur vues/total par dossier, reinitialisation manuelle (par dossier + globale), image neuve reactive son dossier. Ajouter la ligne d'index correspondante dans `MEMORY.md`. (Hors depot git du projet : pas de commit git.)

- [ ] **Step 2: Verification finale globale**

Run: `cargo test` puis `cargo clippy` puis `cargo fmt --check`
Expected: tout vert, aucun warning, format conforme.

---

## Self-Review (auteur du plan)

- **Couverture spec :** persistance (Tache 1), playlist sans remelange (Tache 2), filtrage des vues + purge orphelins + statut 3 cas (Taches 3-4), marquage des vues au tirage et a la substitution d'ecran (Tache 4), lot partiel quand moins d'images que d'ecrans (Tache 2 + apply_next Tache 4), compteur vues/total + epuise (Tache 5), reinitialisation par dossier et globale (Tache 5), image neuve reactivant le dossier (consequence du filtrage au refresh, verifiee manuellement Tache 5). Couvert.
- **Coherence des types :** `State.seen: Vec<PathBuf>`, `App.seen: HashSet<PathBuf>`, `persist_state` synchronise les deux ; `rotation_status(total, unseen) -> RotationStatus` employe identiquement aux taches 3 et 4 ; `Playlist::next_batch -> Option<Vec<PathBuf>>` et `Playlist::is_exhausted -> bool` employes coherents taches 2 et 4.
- **Pas de placeholder :** chaque etape de code montre le code complet ; commandes et resultats attendus explicites. Seule la Tache 6 step 1 (memoire, hors code) decrit un contenu redactionnel.
