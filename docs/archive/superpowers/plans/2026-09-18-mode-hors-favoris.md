# Mode Hors favoris Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Mode source « Hors favoris » : scan du profil réel moins `State::favoris`, mutex avec « Jouer les favoris », surfaces Paramètres / compacte / tray / ACP alignées sur l’état.

**Architecture:** Bool `Config::hors_favoris_actif` (défaut false). Playlist = branche scan de `calculer_avec` + filtre d’exclusion. Historique inchangé (`CleHistorique::Profil`). Point unique `App::basculer_hors_favoris` (même post-traitement que `basculer_favoris`). ACP `source.set_exclude_favorites_mode` sans I/O dans `acp/`.

**Tech Stack:** Rust, egui, tray muda, named pipe ACP v1. Pas de nouvelle crate.

**Spec:** `docs/archive/superpowers/specs/2026-09-18-mode-hors-favoris-design.md`

**Branche:** `feat/mode-hors-favoris` depuis `origin/main`. Pas de commit sur `main`.

**Tests:** `cargo test --locked <filtre>` uniquement. **Interdit :** `cargo test --lib` (crate binaire, pas de `[lib]`).

---

## Fichiers

| Fichier | Rôle |
|---|---|
| Modify `src/refresh.rs` | Champ `hors_favoris_actif`, filtre scan, tests |
| Modify `src/config.rs` | Champ persisté, Default, load mutex, canari JSON, migration |
| Modify `src/i18n/mod.rs` + `fr.rs` `en.rs` `es.rs` `pt.rs` `zh.rs` `hi.rs` | `LibHorsFavoris`, `ProfilHorsFavoris` |
| Modify `src/main.rs` | `EntreesRefresh` + chrome vide inchangé |
| Modify `src/app_profils.rs` | `basculer_hors_favoris`, mutex, `basculer_profil` coupe les deux |
| Modify `src/app_media/actions.rs` | `refresh()` si étoile en mode hors favoris |
| Modify `src/ui_parametres/profils.rs` | Case Hors favoris |
| Modify `src/ui_bas/compact.rs` | Libellé compacte |
| Modify `src/tray/specs_profils.rs` + `menus.rs` + `app_update/tray.rs` | 3ᵉ cible tray |
| Modify `src/acp/*` | Décision, parse, dispatch, projection `exclude_favorites` |
| Modify `docs/archive/BACKLOG-PROFIL-HORS-FAVORIS.md` | Chantier ouvert / livré en fin de PR |
| Modify `docs/specs/2026-09-10-acp-poc-invariants.md` | Cap admise |

Ne pas toucher : `CleHistorique`, `cle_courante`, `ui_bas/etendu.rs` `profil_libelle`, chantier compacte Favoris clos, `favoris::source_playlist` (mode Favoris).

---

### Task 1: Filtre refresh (TDD)

**Files:**
- Modify: `src/refresh.rs`

- [ ] **Step 1: Écrire les tests qui ne compilent pas encore (`hors_favoris_actif` absent)**

Dans `src/refresh.rs` module `tests`, après `entrees` / `entrees_favoris`, ajouter une fabrique et trois tests :

```rust
    fn entrees_hors_favoris(
        folders: Vec<&str>,
        banned: Vec<&str>,
        seen: Vec<&str>,
        unreadable: Vec<&str>,
        favoris: Vec<&str>,
    ) -> EntreesRefresh {
        EntreesRefresh {
            favoris: favoris.into_iter().map(PathBuf::from).collect(),
            hors_favoris_actif: true,
            ..entrees(folders, false, banned, seen, unreadable)
        }
    }

    #[test]
    fn mode_hors_favoris_ecarte_les_chemins_deja_favoris() {
        let e = entrees_hors_favoris(
            vec!["C:/a"],
            vec![],
            vec![],
            vec![],
            vec!["C:/a/fav.jpg"],
        );
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> {
            vec![
                PathBuf::from("C:/a/fav.jpg"),
                PathBuf::from("C:/a/libre.jpg"),
            ]
        };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(r.total, 1);
        assert_eq!(r.unseen, vec![PathBuf::from("C:/a/libre.jpg")]);
        assert_eq!(r.folder_images, vec![vec![PathBuf::from("C:/a/libre.jpg")]]);
    }

    #[test]
    fn mode_hors_favoris_respecte_seen() {
        let e = entrees_hors_favoris(
            vec!["C:/a"],
            vec![],
            vec!["C:/a/vue.jpg"],
            vec![],
            vec![],
        );
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> {
            vec![
                PathBuf::from("C:/a/vue.jpg"),
                PathBuf::from("C:/a/nonvue.jpg"),
            ]
        };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(r.total, 2);
        assert_eq!(r.unseen, vec![PathBuf::from("C:/a/nonvue.jpg")]);
    }

    #[test]
    fn mode_favoris_gagne_si_les_deux_flags() {
        // Garde-fou : branche favoris d'abord (scan jamais appelé).
        let mut e = entrees_favoris(
            vec!["C:/a"],
            vec![],
            vec![],
            vec![],
            vec!["C:/fav/x.jpg"],
        );
        e.hors_favoris_actif = true;
        let appels = std::cell::Cell::new(0usize);
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> {
            appels.set(appels.get() + 1);
            vec![PathBuf::from("C:/a/sentinelle.jpg")]
        };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(appels.get(), 0);
        assert_eq!(r.unseen, vec![PathBuf::from("C:/fav/x.jpg")]);
    }
```

Mettre à jour `entrees()` pour initialiser `hors_favoris_actif: false`.

- [ ] **Step 2: Compiler les tests (échec attendu)**

Run: `cargo test --locked --bin vitral mode_hors_favoris -- --nocapture`

Expected: erreur de compilation (`no field hors_favoris_actif`).

- [ ] **Step 3: Champ + filtre**

Sur `EntreesRefresh`, après `favoris_actif` :

```rust
    /// Mode « hors favoris » : scan du profil réel, chemins de `favoris` exclus.
    /// Ignoré si `favoris_actif` (la branche Favoris gagne).
    pub(crate) hors_favoris_actif: bool,
```

Dans `calculer_avec`, branche `else`, sur le `filter` du scan, après banned/unreadable :

```rust
                    let imgs: Vec<PathBuf> = scan(folder, entrees.recursive)
                        .into_iter()
                        .filter(|p| !entrees.banned.contains(p) && !entrees.unreadable.contains(p))
                        .filter(|p| {
                            !entrees.hors_favoris_actif || !entrees.favoris.contains(*p)
                        })
                        .collect();
```

- [ ] **Step 4: Relancer les tests**

Run: `cargo test --locked --bin vitral mode_hors_favoris -- --nocapture`

Expected: PASS. Puis `cargo test --locked --bin vitral refresh:: -- --nocapture` PASS (non-régression).

- [ ] **Step 5: Commit**

```
git add src/refresh.rs
git commit -m "feat(refresh): exclure les favoris du scan en mode hors favoris"
```

---

### Task 2: Persist config

**Files:**
- Modify: `src/config.rs`

- [ ] **Step 1: Tests migration + mutex au load**

Après `config_sans_favoris_actif_migre_vers_false` :

```rust
    #[test]
    fn config_sans_hors_favoris_actif_migre_vers_false() {
        let path = temp_path("hors_favoris_actif_migr");
        std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
        let loaded = Config::load(&path);
        assert!(!loaded.hors_favoris_actif);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_hors_favoris_actif_true() {
        let path = temp_path("hors_favoris_actif_rt");
        let config = Config {
            hors_favoris_actif: true,
            ..Config::default()
        };
        config.save(&path).unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.hors_favoris_actif);
        assert!(!loaded.favoris_actif);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_deux_modes_garde_favoris_et_coupe_hors() {
        let path = temp_path("deux_modes_mutex");
        std::fs::write(
            &path,
            r#"{"folders":[],"interval_secs":300,"favoris_actif":true,"hors_favoris_actif":true}"#,
        )
        .unwrap();
        let loaded = Config::load(&path);
        assert!(loaded.favoris_actif);
        assert!(!loaded.hors_favoris_actif);
        let _ = std::fs::remove_file(&path);
    }
```

Dans `les_cles_json_de_config_sont_exactement_celles_attendues`, ajouter `"hors_favoris_actif"` à `attendues`.

- [ ] **Step 2: `cargo test --locked --bin vitral config_sans_hors_favoris -- --nocapture`**

Expected: FAIL compile (`hors_favoris_actif`).

- [ ] **Step 3: Champ + Default + load**

Sur `Config`, après `favoris_actif` :

```rust
    /// Mode « Hors favoris » : rotation = scan du profil réel moins `State::favoris`.
    /// Mutex avec `favoris_actif` (voir `Config::load` et `App::basculer_hors_favoris`).
    #[serde(default)]
    pub hors_favoris_actif: bool,
```

`Default` : `hors_favoris_actif: false`.

Tous les littéraux `Config { ... favoris_actif: ... }` du fichier : ajouter `hors_favoris_actif: false` (sauf le test round-trip qui pose `true`). Les `..Config::default()` n’ont rien à changer.

Dans `Config::load`, après `profil::normaliser` :

```rust
        if config.favoris_actif {
            config.hors_favoris_actif = false;
        }
```

- [ ] **Step 4: Tests persist**

Run: `cargo test --locked --bin vitral hors_favoris_actif -- --nocapture`

Expected: PASS. Puis `cargo test --locked --bin vitral les_cles_json_de_config -- --nocapture` PASS.

- [ ] **Step 5: Commit**

```
git add src/config.rs
git commit -m "feat(config): persister hors_favoris_actif (mutex au load)"
```

---

### Task 3: i18n

**Files:**
- Modify: `src/i18n/mod.rs`, `src/i18n/fr.rs`, `src/i18n/en.rs`, `src/i18n/es.rs`, `src/i18n/pt.rs`, `src/i18n/zh.rs`, `src/i18n/hi.rs`

- [ ] **Step 1: Test FR distinct**

Dans `src/i18n/mod.rs` tests, après `jouer_les_favoris_distinct_du_filtre_et_de_l_onglet` :

```rust
    #[test]
    fn hors_favoris_distinct_de_jouer_les_favoris() {
        assert_eq!(tr(Lang::Fr, TrKey::LibHorsFavoris), "Hors favoris");
        assert_eq!(tr(Lang::Fr, TrKey::ProfilHorsFavoris), "Hors favoris");
        assert_ne!(
            tr(Lang::Fr, TrKey::LibHorsFavoris),
            tr(Lang::Fr, TrKey::LibJouerFavoris)
        );
    }
```

- [ ] **Step 2: Compiler (FAIL, variantes manquantes)**

Run: `cargo test --locked --bin vitral hors_favoris_distinct -- --nocapture`

- [ ] **Step 3: Clés**

Enum, après `LibJouerFavoris` :

```rust
    ProfilHorsFavoris,
    LibHorsFavoris,
```

`TrKey::ALL` : mêmes deux clés juste après `LibJouerFavoris`.

Traductions (match exhaustif, le compilateur impose toutes les langues) :

| Lang | `LibHorsFavoris` / `ProfilHorsFavoris` |
|---|---|
| fr | `Hors favoris` / `Hors favoris` |
| en | `Exclude favorites` / `Not favorites` |
| es | `Fuera de favoritos` / `Fuera de favoritos` |
| pt | `Fora dos favoritos` / `Fora dos favoritos` |
| zh | `排除收藏` / `非收藏` |
| hi | `पसंदीदा छोड़ें` / `पसंदीदा छोड़कर` |

- [ ] **Step 4: Tests i18n**

Run: `cargo test --locked --bin vitral hors_favoris_distinct -- --nocapture`

Expected: PASS. `cargo test --locked --bin vitral i18n:: -- --nocapture` PASS.

- [ ] **Step 5: Commit**

```
git add src/i18n
git commit -m "feat(i18n): libellés Hors favoris"
```

---

### Task 4: Bascule App + mutex + refresh armé

**Files:**
- Modify: `src/app_profils.rs`
- Modify: `src/main.rs` (`refresh()` clone `hors_favoris_actif`)
- Modify: `src/acp/profile.rs` (`decider_set_active` voit aussi hors favoris)

- [ ] **Step 1: Tests App**

Dans `src/app_profils.rs`, module existant des tests favoris, ajouter (après imports `DecisionFavoris`) un second type **ou** réutiliser `DecisionFavoris` pour hors favoris — **utiliser le même enum** `DecisionFavoris` (deux issues identiques). Si le nom gêne, aliaser `pub(crate) type DecisionHorsFavoris = DecisionFavoris` dans `favorites.rs` n’est pas requis : documenter en commentaire sur `basculer_hors_favoris`.

```rust
    #[test]
    fn appliquer_pose_hors_favoris_et_coupe_favoris() {
        let mut app = fixture_test();
        let _ = app.basculer_favoris(true);
        assert!(app.config.favoris_actif);
        assert_eq!(
            app.basculer_hors_favoris(true),
            DecisionFavoris::Appliquer { enabled: true }
        );
        assert!(app.config.hors_favoris_actif);
        assert!(!app.config.favoris_actif);
        assert_eq!(
            app.basculer_hors_favoris(true),
            DecisionFavoris::DejaDansLEtat
        );
    }

    #[test]
    fn basculer_favoris_coupe_hors_favoris() {
        let mut app = fixture_test();
        let _ = app.basculer_hors_favoris(true);
        let _ = app.basculer_favoris(true);
        assert!(app.config.favoris_actif);
        assert!(!app.config.hors_favoris_actif);
    }
```

Dans `tests_profil_acp`, `installer_deux_profils` : `app.config.hors_favoris_actif = false`.

Ajouter :

```rust
    #[test]
    fn appliquer_si_meme_nom_en_hors_favoris() {
        let mut app = fixture_test();
        installer_deux_profils(&mut app);
        let _ = app.basculer_hors_favoris(true);
        assert!(app.config.hors_favoris_actif);
        assert_eq!(
            app.basculer_profil("Travail"),
            DecisionProfil::Appliquer {
                name: "Travail".to_owned()
            }
        );
        assert!(!app.config.hors_favoris_actif);
        assert!(!app.config.favoris_actif);
    }
```

`decider_set_active` — signature :

```rust
pub(crate) fn decider_set_active(
    profil_actif: &str,
    favoris_actif: bool,
    hors_favoris_actif: bool,
    name: &str,
    connu: bool,
) -> DecisionProfil {
    if !connu {
        return DecisionProfil::Inconnu;
    }
    if name == profil_actif && !favoris_actif && !hors_favoris_actif {
        DecisionProfil::DejaDansLEtat
    } else {
        DecisionProfil::Appliquer {
            name: name.to_owned(),
        }
    }
}
```

Mettre à jour **tous** les appels dans `profile.rs` tests (ajouter `false` ou `true` selon le cas) et `basculer_profil`.

Test unitaire profile :

```rust
    #[test]
    fn appliquer_si_meme_nom_en_hors_favoris() {
        assert_eq!(
            decider_set_active("Travail", false, true, "Travail", true),
            DecisionProfil::Appliquer {
                name: "Travail".to_owned()
            }
        );
    }

    #[test]
    fn deja_si_meme_nom_hors_des_deux_modes() {
        assert_eq!(
            decider_set_active("Travail", false, false, "Travail", true),
            DecisionProfil::DejaDansLEtat
        );
    }
```

Renommer l’ancien `deja_si_meme_nom_hors_favoris` de `profile.rs` s’il collisionne (c’était « hors du mode Favoris », pas le nouveau mode) : garder le nom historique, juste passer `hors_favoris_actif: false`.

- [ ] **Step 2: FAIL compile**

Run: `cargo test --locked --bin vitral appliquer_pose_hors_favoris -- --nocapture`

- [ ] **Step 3: Implémenter**

`refresh()` dans `src/main.rs` :

```rust
            favoris_actif: self.config.favoris_actif,
            hors_favoris_actif: self.config.hors_favoris_actif,
```

`basculer_favoris` : après `self.config.favoris_actif = enabled;` si `enabled { self.config.hors_favoris_actif = false; }`

`basculer_profil` : `decider_set_active(..., self.config.favoris_actif, self.config.hors_favoris_actif, ...)` et dans `Appliquer`, **en plus** de `favoris_actif = false` : `self.config.hors_favoris_actif = false`.

Nouvelle méthode (même post-traitement que `basculer_favoris`) :

```rust
    pub(crate) fn basculer_hors_favoris(&mut self, actif: bool) -> crate::acp::DecisionFavoris {
        use crate::acp::DecisionFavoris;
        match crate::acp::decider_set_favorites_mode(self.config.hors_favoris_actif, actif) {
            DecisionFavoris::DejaDansLEtat => DecisionFavoris::DejaDansLEtat,
            DecisionFavoris::Appliquer { enabled } => {
                let cle_avant =
                    historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
                self.config.hors_favoris_actif = enabled;
                if enabled {
                    self.config.favoris_actif = false;
                }
                self.media.folder_images.clear();
                self.persist();
                self.changer_source_historique(cle_avant);
                self.media.folder_infos_dirty = true;
                self.refresh();
                DecisionFavoris::Appliquer { enabled }
            }
        }
    }
```

Note : `cle_courante` ignore `hors_favoris_actif` (décision historique A). `changer_source_historique` est un no-op de clé si on reste sur le même profil réel (entrer/sortir du mode hors favoris **sans** Favoris). C’est voulu.

- [ ] **Step 4: Tests**

Run: `cargo test --locked --bin vitral appliquer_pose_hors_favoris -- --nocapture`

Expected: PASS.

Run: `cargo test --locked --bin vitral app_profils:: -- --nocapture`

Expected: PASS.

Run: `cargo test --locked --bin vitral acp::profile -- --nocapture`

Expected: PASS.

- [ ] **Step 5: Commit**

```
git add src/app_profils.rs src/main.rs src/acp/profile.rs
git commit -m "feat(profils): basculer hors favoris en mutex avec favoris"
```

---

### Task 5: Étoile pendant le mode → refresh

**Files:**
- Modify: `src/app_media/actions.rs`

- [ ] **Step 1: Test**

Chercher le module de tests de `actions.rs`. S’il n’y a pas de fixture refresh observable, tester via `app_profils` / `fixture_test` : après `basculer_hors_favoris(true)`, `basculer_favori` sur un chemin non vide doit laisser `hors_favoris_actif` et armer un scan (`refresh_rx` Some). Ajouter dans `app_profils.rs` (même `fixture_test`) si `actions.rs` n’a pas de tests App :

```rust
    #[test]
    fn etoile_en_hors_favoris_arme_un_refresh() {
        let mut app = fixture_test();
        let _ = app.basculer_hors_favoris(true);
        app.media.refresh_rx = None;
        let path = std::path::PathBuf::from("C:/a/libre.jpg");
        let _ = app.basculer_favori(&path);
        assert!(app.media.refresh_rx.is_some());
        assert!(app.state.favoris.contains(&path));
    }

    #[test]
    fn etoile_hors_mode_n_arme_pas_un_refresh() {
        let mut app = fixture_test();
        app.media.refresh_rx = None;
        let path = std::path::PathBuf::from("C:/a/libre.jpg");
        let _ = app.basculer_favori(&path);
        assert!(app.media.refresh_rx.is_none());
    }
```

(`basculer_hors_favoris` arme déjà un refresh : le test pose `refresh_rx = None` **après**.)

- [ ] **Step 2: FAIL** (étoile n’arme pas)

Run: `cargo test --locked --bin vitral etoile_en_hors_favoris -- --nocapture`

- [ ] **Step 3: Dans `basculer_favori`**

```rust
            crate::favoris::ActionFavori::Ajouter | crate::favoris::ActionFavori::Retirer => {
                self.persist_state();
                self.poser_detaille_favori(action, path);
                if self.config.hors_favoris_actif {
                    self.refresh();
                }
            }
```

- [ ] **Step 4: PASS** les deux tests `etoile_*`.

- [ ] **Step 5: Commit**

```
git add src/app_media/actions.rs src/app_profils.rs
git commit -m "fix(favoris): refresh si étoile en mode hors favoris"
```

---

### Task 6: Paramètres + compacte

**Files:**
- Modify: `src/ui_parametres/profils.rs`
- Modify: `src/ui_bas/compact.rs`

- [ ] **Step 1: Compacte — extraire le libellé**

Dans `bande_statut` (`compact.rs`), remplacer le `match historique::cle_courante` par :

```rust
    let profil_libelle = if app.config.favoris_actif {
        tr(lang, TrKey::ProfilFavoris).to_string()
    } else if app.config.hors_favoris_actif {
        tr(lang, TrKey::ProfilHorsFavoris).to_string()
    } else {
        app.config
            .profils
            .iter()
            .find(|p| p.nom == app.config.profil_actif)
            .map(|p| profil::libelle(p, lang))
            .unwrap_or_else(|| app.config.profil_actif.clone())
    };
```

Laisser `cle_courante` pour le compteur / historique ailleurs dans la même fonction s’il est encore utilisé ; s’il ne sert plus qu’au libellé, ne plus l’appeler ici. **Ne pas modifier `etendu.rs`.**

- [ ] **Step 2: Case Paramètres**

Dans `poser` (`profils.rs`) : `let mut action_hors = None;` à côté de `action_favoris`. Après la checkbox Favoris :

```rust
            {
                let mut hors = app.config.hors_favoris_actif;
                if setting_checkbox(
                    ui,
                    &mut hors,
                    tr(app.interface.lang, TrKey::LibHorsFavoris),
                ) {
                    action_hors = Some(hors);
                }
            }
```

Après `if let Some(actif) = action_favoris { app.basculer_favoris(actif); }` :

```rust
        if let Some(actif) = action_hors {
            app.basculer_hors_favoris(actif);
        }
```

Si les deux `Some` la même frame (pathologique), Favoris puis Hors : le second gagne. Acceptable.

- [ ] **Step 3: Compile**

Run: `cargo test --locked --bin vitral i18n::tests::hors_favoris_distinct -- --nocapture`

Expected: PASS + compile UI.

- [ ] **Step 4: Commit**

```
git add src/ui_parametres/profils.rs src/ui_bas/compact.rs
git commit -m "feat(ui): case et libellé compacte Hors favoris"
```

---

### Task 7: Tray

**Files:**
- Modify: `src/tray/specs_profils.rs`
- Modify: `src/tray/menus.rs`
- Modify: `src/app_update/tray.rs`

- [ ] **Step 1: Tests `profil_specs`**

Étendre la signature :

```rust
pub(crate) fn profil_specs(
    lang: Lang,
    profils: &[Profil],
    actif: &str,
    favoris_actif: bool,
    hors_favoris_actif: bool,
) -> Vec<SpecProfil>
```

`CibleProfil` :

```rust
    Favoris,
    HorsFavoris,
    Reel(String),
```

Cochage :

```rust
            coche: !favoris_actif && !hors_favoris_actif && p.nom == actif,
```

Pousser Favoris puis Hors favoris :

```rust
    specs.push(SpecProfil {
        libelle: tr(lang, TrKey::LibJouerFavoris).to_string(),
        coche: favoris_actif,
        cible: CibleProfil::Favoris,
    });
    specs.push(SpecProfil {
        libelle: tr(lang, TrKey::LibHorsFavoris).to_string(),
        coche: hors_favoris_actif,
        cible: CibleProfil::HorsFavoris,
    });
```

Mettre à jour **tous** les appels `profil_specs(..., bool)` avec un 5ᵉ argument `false` (ou `true` dans les nouveaux tests).

Remplacer `liste_vide_donne_une_seule_entree_favoris` :

```rust
    #[test]
    fn liste_vide_donne_favoris_puis_hors_favoris() {
        let specs = profil_specs(Lang::Fr, &[], "", false, false);
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].cible, CibleProfil::Favoris);
        assert_eq!(specs[1].cible, CibleProfil::HorsFavoris);
        assert!(!specs[0].coche);
        assert!(!specs[1].coche);
    }

    #[test]
    fn mode_hors_favoris_coche_uniquement_hors() {
        let profils = vec![profil("Travail")];
        let specs = profil_specs(Lang::Fr, &profils, "Travail", false, true);
        assert!(!specs[0].coche);
        assert!(!specs[1].coche);
        assert!(specs[2].coche);
        assert_eq!(specs[2].cible, CibleProfil::HorsFavoris);
    }
```

`ordre_reels_dabord_puis_favoris_en_dernier` : dernier index = HorsFavoris, avant-dernier = Favoris.

`set_profils` : ajouter `hors_favoris_actif: bool` et le passer à `profil_specs`.

`sync_profils` : passer `app.config.hors_favoris_actif`.

Dispatcher :

```rust
                    tray::CibleProfil::HorsFavoris => {
                        app.basculer_hors_favoris(!app.config.hors_favoris_actif);
                    }
```

Compiler : `match` exhaustif sur `CibleProfil` (événements tray / construction). Corriger tout site oublié que `cargo test` signalera.

- [ ] **Step 2: FAIL puis implémenter comme ci-dessus**

- [ ] **Step 3: Tests**

Run: `cargo test --locked --bin vitral profil_specs -- --nocapture`

Expected: PASS.

Run: `cargo test --locked --bin vitral tray:: -- --nocapture`

Expected: PASS.

- [ ] **Step 4: Commit**

```
git add src/tray src/app_update/tray.rs
git commit -m "feat(tray): entrée Hors favoris mutex avec Favoris"
```

---

### Task 8: ACP

**Files:**
- Modify: `src/acp/contract.rs` (`CAP_SET_EXCLUDE_FAVORITES_MODE`, `Commande::SetExcludeFavoritesMode`, parse + tests)
- Modify: `src/acp/pipe.rs` (nom cap audit)
- Modify: `src/acp/mod.rs` (`executer_job` + `corps_depuis_app`)
- Modify: `src/acp/projection.rs` (`SourceKind::ExcludeFavorites`, champ `hors_favoris_actif`)
- Modify: `docs/specs/2026-09-10-acp-poc-invariants.md`

- [ ] **Step 1: Tests parse**

Dans `contract.rs`, après les tests Favoris :

```rust
    #[test]
    fn set_exclude_favorites_mode_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"h1","capability":"source.set_exclude_favorites_mode","params":{"enabled":true}}"#;
        let q = parser_requete(ligne).expect("exclude");
        assert_eq!(
            q.commande,
            Commande::SetExcludeFavoritesMode { enabled: true }
        );
    }

    #[test]
    fn exclude_favorites_enabled_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"source.set_exclude_favorites_mode","params":{"enabled":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }
```

Constante : `pub(crate) const CAP_SET_EXCLUDE_FAVORITES_MODE: &str = "source.set_exclude_favorites_mode";`

`Commande` : `SetExcludeFavoritesMode { enabled: bool }` après `SetFavoritesMode`.

Parse : même forme que Favoris (`extraire_bool(params, "enabled")`).

`pipe.rs` : `Commande::SetExcludeFavoritesMode { .. } => "source.set_exclude_favorites_mode"`.

`executer_job` : clone du bras Favoris en appelant `app.basculer_hors_favoris(enabled)`.

Projection :

```rust
pub(crate) enum SourceKind {
    Profile,
    Favorites,
    #[serde(rename = "exclude_favorites")]
    ExcludeFavorites,
}
```

(`rename_all = "lowercase"` donnerait `excludefavorites` : le `rename` explicite est obligatoire.)

`EntreeProjection` : `hors_favoris_actif: bool`. `projeter` :

```rust
            kind: if e.favoris_actif {
                SourceKind::Favorites
            } else if e.hors_favoris_actif {
                SourceKind::ExcludeFavorites
            } else {
                SourceKind::Profile
            },
```

`base()` test : `hors_favoris_actif: false`. Test :

```rust
    #[test]
    fn kind_exclude_favorites() {
        let mut e = base();
        e.hors_favoris_actif = true;
        let json = serde_json::to_string(&projeter(e)).expect("json");
        assert!(json.contains("\"kind\":\"exclude_favorites\""));
    }
```

`corps_depuis_app` : passer `hors_favoris_actif: app.config.hors_favoris_actif`.

Docs invariants : ajouter la ligne cap à côté de `set_favorites_mode` (même sémantique no-op / persist dans le cas d’usage). Section 7 : `capability` inclut `source.set_exclude_favorites_mode` ; `params` `{ "enabled": bool }`.

- [ ] **Step 2–4: TDD parse → impl →**

Run: `cargo test --locked --bin vitral set_exclude_favorites -- --nocapture`

Run: `cargo test --locked --bin vitral kind_exclude_favorites -- --nocapture`

Run: `cargo test --locked --bin vitral acp:: -- --nocapture`

Expected: PASS.

- [ ] **Step 5: Commit**

```
git add src/acp docs/specs/2026-09-10-acp-poc-invariants.md
git commit -m "feat(acp): source.set_exclude_favorites_mode"
```

---

### Task 9: Backlog + recette agent

**Files:**
- Modify: `docs/archive/BACKLOG-PROFIL-HORS-FAVORIS.md`

- [ ] **Step 1:** Statut **chantier ouvert** (puis **fait** seulement après Task 10 verte). Relance : pointer la spec + ce plan.

- [ ] **Step 2: Recette ACP (agent, pas checklist humaine)** — après Task 8, Vitral lancé, pipe `\\.\pipe\vitral-acp-v1` :

```json
{"protocol_version":1,"request_id":"h1","capability":"source.set_exclude_favorites_mode","params":{"enabled":true}}
```

Attendu : `applied`, `source.kind` = `exclude_favorites`. Pool mixte : aucun chemin de `favoris` dans la rotation. `set_favorites_mode` true ensuite : Favoris, `hors_favoris_actif` false. Décoche exclude : playlist complète.

Ne pas inventer une recette concurrence.

- [ ] **Step 3: Commit docs** quand le code est vert :

```
git add docs/archive/BACKLOG-PROFIL-HORS-FAVORIS.md
git commit -m "docs: ouvrir le chantier mode hors favoris"
```

(Le commit « clôturer » attend la recette.)

---

### Task 10: Filet de compile

- [ ] **Step 1:** `cargo test --locked --bin vitral -- --nocapture` (ou le filtre CI habituel du dépôt si un script `test` existe). Corriger les `Config {` / `match CibleProfil` / `Commande` oubliés.

Expected: PASS.

- [ ] **Step 2:** Commit de rustine si besoin, message `fix: sites oubliés hors favoris`.

---

## Couverture spec

| Critère spec | Task |
|---|---|
| Playlist scan − favoris, img+vid | 1 |
| Persist + mutex JSON | 2 |
| Libellés | 3, 6 |
| Mutex runtime + profil réel coupe les deux | 4 |
| Étoile sort de la suite | 5 |
| Compacte dédiée, étendu inchangé | 6 |
| Tray | 7 |
| ACP miroir | 8 |
| Chrome vide = aucune source | 1 (total 0) + chrome existant `StatutAucuneImage` |
| Pas de `CleHistorique` 3ᵉ | (hors fichiers historique.rs) |
