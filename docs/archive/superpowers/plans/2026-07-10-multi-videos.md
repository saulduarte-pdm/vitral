# Multi-videos : plan d'implementation TDD

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Branche :** multi-videos  
**Commit de depart :** 0c7eee4 (spec multi-videos)  
**Spec de reference :** docs/archive/specs/2026-07-10-multi-videos.md  
**Suite actuelle :** 84 tests, tous verts.

**Invariants a respecter tout au long du chantier :**

- `cargo test` (jamais `cargo test --lib`) -- le crate est un binaire.
- `cargo fmt` + `cargo clippy --all-targets -- -D warnings` verts apres chaque tache.
- Suite complete verte (84 + nouveaux) en critere de done de chaque tache.
- Pas d'emoji (code, doc, plan). Pas d'accents dans les identifiants Rust.
- windows 0.58 : `FindWindowW`/`FindWindowExW`/`CreateWindowExW` renvoient `Result<HWND>` ; `HWND.0` est `*mut c_void` -- double cast `host.0 as usize as isize` pour `--wid`.
- La callback `raise_event_proc` s'execute sur le thread principal pendant le pompage de messages : `try_lock` uniquement, jamais `Mutex::lock` bloquant, pas d'allocation non triviale.
- La garde no-op de `raise_host` (aucun `SetWindowPos` si l'hote est deja juste sous `SHELLDLL_DefView`) NE DOIT PAS etre modifiee ou supprimee.
- Aucun `#[allow(dead_code)]` residuel en fin de chantier (temporaires autorises si retires dans une tache ulterieure explicitement designee).

---

## Vue d'ensemble des dependances

```
T1 (config.rs)
  |
  +-- T2 (workerw.rs : RAISE_TARGETS + HOOK_HANDLE)
  |     |
  |     +-- T3 (plan_batch : slots_video)
  |           |
  |           +-- T4 (main.rs : videos Vec, apply_next, kill_all/kill_on_screen, ban, recycle)
  |                 |
  |                 +-- T5 (correction 4.8 : unreadable)
  |                 |
  |                 +-- T6 (UI : setting_checkbox + persist)
  |
  +-- T7 (scenarios de test manuel)
```

T1 est independante. T2 peut etre menee en parallele avec T3 a condition que T1 soit terminee. T4 depend de T2 et T3. T5 et T6 dependent de T4. T7 ne modifie pas de code ; elle valide T4-T6 sur bureau reel.

---

## Tache 1 : config.rs -- champ multi_videos

**Fichiers a modifier :** `src/config.rs`  
**Commande de test :** `cargo test config`

### Contexte

`Config` (src/config.rs:67) contient actuellement les champs `folders`, `interval_secs`, `banned`, `hotkeys`, `recursive`, `theme`, `folder_sort`. Le champ `multi_videos: bool` doit s'inserer apres `folder_sort` avec `#[serde(default)]`. La valeur par defaut `false` est fournie par `bool::default()` sans fonction auxiliaire (contrairement a `default_recursive` qui renvoie `true`). Aucune modification de `Config::default()` n'est necessaire.

- [ ] **Etape 1 : ecrire les tests qui echouent**

Ajouter dans le bloc `#[cfg(test)]` de `src/config.rs`, apres le test `round_trip_preserve_folder_sort_nom` :

```rust
#[test]
fn config_sans_multi_videos_migre_vers_false() {
    let path = temp_path("multi_videos_migr");
    std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
    let loaded = Config::load(&path);
    assert!(!loaded.multi_videos);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn round_trip_preserve_multi_videos_true() {
    let path = temp_path("multi_videos_rt");
    let config = Config {
        folders: vec![],
        interval_secs: 300,
        banned: vec![],
        hotkeys: Hotkeys::default(),
        recursive: true,
        theme: ThemeMode::Auto,
        folder_sort: FolderSort::Ajout,
        multi_videos: true,
    };
    config.save(&path).unwrap();
    let loaded = Config::load(&path);
    assert!(loaded.multi_videos);
    let _ = std::fs::remove_file(&path);
}
```

Lancer : `cargo test config`  
Resultat attendu : erreur de compilation (champ `multi_videos` inexistant dans `Config`).

- [ ] **Etape 2 : implementation**

Dans `src/config.rs`, struct `Config` (apres `folder_sort` ligne 86), ajouter :

```rust
/// Autorise jusqu'a une video par ecran (defaut : false = une video au total).
#[serde(default)]
pub multi_videos: bool,
```

Dans `impl Default for Config`, ajouter `multi_videos: false,` dans le bloc `Self { ... }`.

Adapter le test existant `round_trip_preserve_les_donnees` pour inclure le champ `multi_videos: false` dans la construction de `Config` (sinon erreur de compilation : champ manquant).  
Adapter le test existant `round_trip_preserve_folder_sort_nom` de meme.

- [ ] **Etape 3 : relancer et constater le vert**

`cargo test config`  
Resultat attendu : 2 nouveaux tests verts + tous les tests existants config verts.

- [ ] **Etape 4 : fmt, clippy, suite complete**

```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Critere de done : suite complete verte (86 tests).

---

## Tache 2 : workerw.rs -- hook global unique, RAISE_TARGETS Vec

**Fichiers a modifier :** `src/workerw.rs`  
**Commande de test :** `cargo test workerw`

### Contexte

`RAISE_TARGET: AtomicIsize` (src/workerw.rs:241) ne stocke qu'un seul HWND. Avec N sessions simultanees, seule la derniere installee serait re-raisee. La solution retenue (spec section 5) est :

- Remplacer `RAISE_TARGET` par `RAISE_TARGETS: std::sync::Mutex<Vec<isize>>` (liste de HWND).
- Ajouter `HOOK_HANDLE: AtomicIsize` pour gerer le hook global unique.
- `install_raise_hook` pousse dans la liste et installe le hook si besoin.
- `RaiseHook::Drop` retire de la liste et desinstalle le hook si la liste est vide.
- `raise_event_proc` itere sur la liste avec `try_lock`.

**Contrainte critique :** la garde no-op de `raise_host` (src/workerw.rs:211-213) ne doit pas etre modifiee. Elle evite la boucle infinie : notre `SetWindowPos` declenche `EVENT_OBJECT_REORDER`, qui rappelle `raise_host` via le hook ; la garde constate l'ordre correct et sort immediatement.

**Ce qui est testable en pur :** la fonction `evenement_declenche_raise` est deja testee (src/workerw.rs:349-366, 1 test). La logique de gestion de la liste peut etre extraite en fonctions pures distinctes pour tests supplementaires.

### Fonctions pures extractibles (testables sans Win32)

Extraire deux fonctions pures dans le meme module :

```rust
/// Ajoute `hwnd_raw` a la liste si absent. Renvoie true si le hook doit etre
/// installe (liste etait vide avant l'insertion).
fn liste_ajouter(targets: &mut Vec<isize>, hwnd_raw: isize) -> bool {
    let etait_vide = targets.is_empty();
    if !targets.contains(&hwnd_raw) {
        targets.push(hwnd_raw);
    }
    etait_vide
}

/// Retire `hwnd_raw` de la liste. Renvoie true si le hook doit etre desinstalle
/// (liste est vide apres le retrait).
fn liste_retirer(targets: &mut Vec<isize>, hwnd_raw: isize) -> bool {
    targets.retain(|&h| h != hwnd_raw);
    targets.is_empty()
}
```

Ces fonctions pures sont testables sans desktop.

- [ ] **Etape 1 : ecrire les tests qui echouent**

Ajouter dans `#[cfg(test)]` de `src/workerw.rs` :

```rust
#[test]
fn liste_ajouter_premiere_insertion_indique_hook_a_installer() {
    let mut v: Vec<isize> = Vec::new();
    let doit_installer = liste_ajouter(&mut v, 42);
    assert!(doit_installer);
    assert_eq!(v, vec![42]);
}

#[test]
fn liste_ajouter_deuxieme_insertion_ne_reinstalle_pas_le_hook() {
    let mut v: Vec<isize> = vec![42];
    let doit_installer = liste_ajouter(&mut v, 99);
    assert!(!doit_installer);
    assert_eq!(v.len(), 2);
}

#[test]
fn liste_ajouter_doublon_ignore() {
    let mut v: Vec<isize> = vec![42];
    liste_ajouter(&mut v, 42);
    assert_eq!(v.len(), 1);
}

#[test]
fn liste_retirer_dernier_element_indique_hook_a_desinstaller() {
    let mut v: Vec<isize> = vec![42];
    let doit_desinstaller = liste_retirer(&mut v, 42);
    assert!(doit_desinstaller);
    assert!(v.is_empty());
}

#[test]
fn liste_retirer_non_dernier_ne_desinstalle_pas_le_hook() {
    let mut v: Vec<isize> = vec![42, 99];
    let doit_desinstaller = liste_retirer(&mut v, 42);
    assert!(!doit_desinstaller);
    assert_eq!(v, vec![99]);
}

#[test]
fn liste_retirer_element_absent_laisse_liste_inchangee() {
    let mut v: Vec<isize> = vec![42];
    let doit_desinstaller = liste_retirer(&mut v, 99);
    assert!(!doit_desinstaller);
    assert_eq!(v, vec![42]);
}
```

Lancer : `cargo test workerw`  
Resultat attendu : erreur de compilation (symboles inexistants).

- [ ] **Etape 2 : implementation**

Dans `src/workerw.rs` :

1. Retirer `static RAISE_TARGET: AtomicIsize = AtomicIsize::new(0);` (ligne 241).

2. Ajouter les deux statiques :

```rust
/// Liste des HWND (en isize) des fenetres hotes a re-raiser depuis la callback.
/// Protegee par Mutex ; try_lock dans la callback (jamais lock bloquant).
static RAISE_TARGETS: std::sync::Mutex<Vec<isize>> = std::sync::Mutex::new(Vec::new());

/// Handle du hook WinEvent global (0 = aucun hook installe).
static HOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);
```

3. Ajouter les deux fonctions pures `liste_ajouter` et `liste_retirer` (code ci-dessus).

4. Modifier `raise_event_proc` :

```rust
unsafe extern "system" fn raise_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _id_thread: u32,
    _time: u32,
) {
    if !evenement_declenche_raise(event, id_object, id_child) {
        return;
    }
    let classe = classe_fenetre(hwnd);
    if classe != "WorkerW" && classe != "Progman" {
        return;
    }
    // try_lock acceptable : seul le thread principal ecrit dans la liste,
    // et il ne peut pas etre en train d'ecrire pendant que la callback
    // s'execute (la callback est livree via GetMessage du meme thread).
    if let Ok(targets) = RAISE_TARGETS.try_lock() {
        for &hwnd_raw in targets.iter() {
            raise_host(HWND(hwnd_raw as *mut core::ffi::c_void));
        }
    }
}
```

5. Modifier `RaiseHook` : le champ interne stocke le HWND retire a la destruction (plus seulement le hook handle). Nouvelle definition :

```rust
/// Hook WinEvent actif tant qu'au moins une session video est en cours.
/// Contient le HWND de la session proprietaire (pour le retirer de la liste
/// au Drop) et le handle du hook (partage, desinstalle seulement quand la
/// liste est vide).
pub struct RaiseHook {
    hwnd_raw: isize,
}
```

Note : le `HWINEVENTHOOK` n'est plus stocke dans `RaiseHook` car il est global (dans `HOOK_HANDLE`). Le Drop retire le HWND et desinstalle si besoin.

```rust
impl Drop for RaiseHook {
    fn drop(&mut self) {
        if let Ok(mut targets) = RAISE_TARGETS.lock() {
            if liste_retirer(&mut targets, self.hwnd_raw) {
                // Liste vide : desinstaller le hook global.
                let handle = HOOK_HANDLE.swap(0, Ordering::Relaxed);
                if handle != 0 {
                    unsafe {
                        let _ = UnhookWinEvent(HWINEVENTHOOK(handle as *mut core::ffi::c_void));
                    }
                }
            }
        }
    }
}
```

Note : `RAISE_TARGETS.lock()` (bloquant) est acceptable dans Drop car Drop s'execute sur le thread principal HORS callback WinEvent (il est appele explicitement via `kill()` ou a la destruction du `Vec`, jamais depuis `raise_event_proc`).

6. Modifier `install_raise_hook` :

```rust
pub fn install_raise_hook(host: HWND) -> Option<RaiseHook> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), PCWSTR::null()).ok()?;
        let mut pid = 0u32;
        let _ = GetWindowThreadProcessId(progman, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let hwnd_raw = host.0 as usize as isize;
        let doit_installer = {
            let mut targets = RAISE_TARGETS.lock().ok()?;
            liste_ajouter(&mut targets, hwnd_raw)
        };
        if doit_installer {
            // Premiere session : installer le hook global.
            let hook = SetWinEventHook(
                EVENT_OBJECT_CREATE,
                EVENT_OBJECT_REORDER,
                None,
                Some(raise_event_proc),
                pid,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
            if hook.is_invalid() {
                // Echec : retirer le HWND qu'on vient d'ajouter.
                if let Ok(mut targets) = RAISE_TARGETS.lock() {
                    liste_retirer(&mut targets, hwnd_raw);
                }
                return None;
            }
            HOOK_HANDLE.store(hook.0 as isize, Ordering::Relaxed);
        }
        Some(RaiseHook { hwnd_raw })
    }
}
```

Piege : `HWINEVENTHOOK.0` est `*mut c_void` dans windows 0.58, comme `HWND.0`. Stocker via `hook.0 as usize as isize` et restaurer via `HWINEVENTHOOK(handle as *mut core::ffi::c_void)`.

- [ ] **Etape 3 : relancer et constater le vert**

`cargo test workerw`  
Resultat attendu : 7 tests workerw verts (1 existant + 6 nouveaux).

- [ ] **Etape 4 : fmt, clippy, suite complete**

```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Critere de done : suite complete verte (92 tests).

---

## Tache 3 : plan_batch -- parametre slots_video

**Fichiers a modifier :** `src/main.rs`  
**Commande de test :** `cargo test plan_batch`

### Contexte

`plan_batch` (src/main.rs:202) prend actuellement `video_active: bool`. Il faut le remplacer par `slots_video: usize`. La logique interne remplace `video_in_lot: bool` par `slots_restants: usize`. Les 6 tests de la spec section 6 remplacent et completent le test existant `video_differee_si_video_active` (qui sera renomme ou supprime car le parametre change de type).

**Invariant de plan_batch :** la fonction n'attribue jamais deux videos au meme ecran. Cela est garanti par la boucle externe (une iteration par ecran distinct dans `screens`) et par `slots_restants` qui decremente a chaque video acceptee.

- [ ] **Etape 1 : ecrire les tests qui echouent**

Dans le module `#[cfg(test)]` de `src/main.rs` (bloc existant `plan_batch_tests`), retirer ou renommer le test `video_differee_si_video_active` (il utilise le parametre boleen) et ajouter les 6 tests suivants :

```rust
#[test]
fn plan_batch_slots_0_differe_les_videos() {
    // slots_video=0 : toute video est differee, les images passent.
    let chemins = vec![vid("v1"), img("a")];
    let mut idx = 0usize;
    let c = chemins.clone();
    let mut draw = || { if idx < c.len() { let p = c[idx].clone(); idx += 1; Some(p) } else { None } };
    let mut differes: Vec<PathBuf> = Vec::new();
    let mut defer = |p: PathBuf| differes.push(p);
    let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

    let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 0);
    // v1 differee, a acceptee sur ecran 0, ecran 1 sans media -> lot partiel
    assert_eq!(lot.len(), 1);
    assert_eq!(lot[0].1, img("a"));
    assert_eq!(differes.len(), 1);
    assert_eq!(differes[0], vid("v1"));
}

#[test]
fn plan_batch_slots_1_accepte_une_video() {
    // slots_video=1, source=[video, image], 2 ecrans.
    let chemins = vec![vid("v1"), img("a")];
    let mut idx = 0usize;
    let c = chemins.clone();
    let mut draw = || { if idx < c.len() { let p = c[idx].clone(); idx += 1; Some(p) } else { None } };
    let mut differes: Vec<PathBuf> = Vec::new();
    let mut defer = |p: PathBuf| differes.push(p);
    let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

    let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
    assert_eq!(lot.len(), 2);
    assert_eq!(lot[0].1, vid("v1"));
    assert_eq!(lot[1].1, img("a"));
    assert!(differes.is_empty());
}

#[test]
fn plan_batch_slots_n_accepte_n_videos() {
    // slots_video=3, source=[v, v, v, img], 3 ecrans -> 3 videos acceptees.
    let chemins = vec![vid("v1"), vid("v2"), vid("v3"), img("a")];
    let mut idx = 0usize;
    let c = chemins.clone();
    let mut draw = || { if idx < c.len() { let p = c[idx].clone(); idx += 1; Some(p) } else { None } };
    let mut differes: Vec<PathBuf> = Vec::new();
    let mut defer = |p: PathBuf| differes.push(p);
    let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

    let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1, 2], 3);
    assert_eq!(lot.len(), 3);
    assert!(lot.iter().all(|(_, p)| p.extension().and_then(|e| e.to_str()) == Some("mp4")));
    assert!(differes.is_empty());
}

#[test]
fn plan_batch_slots_epuises_differe_surplus() {
    // slots_video=1, source=[v, v], 2 ecrans -> premiere video acceptee,
    // deuxieme differee, lot partiel de taille 1.
    let chemins = vec![vid("v1"), vid("v2")];
    let mut idx = 0usize;
    let c = chemins.clone();
    let mut draw = || { if idx < c.len() { let p = c[idx].clone(); idx += 1; Some(p) } else { None } };
    let mut differes: Vec<PathBuf> = Vec::new();
    let mut defer = |p: PathBuf| differes.push(p);
    let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

    let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
    assert_eq!(lot.len(), 1);
    assert_eq!(lot[0].1, vid("v1"));
    assert_eq!(differes.len(), 1);
    assert_eq!(differes[0], vid("v2"));
}

#[test]
fn plan_batch_lot_partiel_a_l_epuisement() {
    // 1 seul chemin, 2 ecrans -> lot de taille 1 (epuisement de draw).
    let chemins = vec![img("a")];
    let mut idx = 0usize;
    let c = chemins.clone();
    let mut draw = || { if idx < c.len() { let p = c[idx].clone(); idx += 1; Some(p) } else { None } };
    let mut differes: Vec<PathBuf> = Vec::new();
    let mut defer = |p: PathBuf| differes.push(p);
    let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

    let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
    assert_eq!(lot.len(), 1);
}

#[test]
fn plan_batch_draw_vide_renvoie_lot_vide() {
    let mut draw = || None::<PathBuf>;
    let mut differes: Vec<PathBuf> = Vec::new();
    let mut defer = |p: PathBuf| differes.push(p);
    let is_v = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

    let lot = plan_batch(&mut draw, &mut defer, &is_v, &[0, 1], 1);
    assert!(lot.is_empty());
    assert!(differes.is_empty());
}
```

Les helpers `img` et `vid` existent deja dans `plan_batch_tests`. Les tests existants `lot_d_images_pures_passe_normalement`, `une_seule_video_acceptee_par_lot` et `pas_de_boucle_infinie_si_que_des_videos_et_video_active` doivent etre adaptes pour passer `slots_video: usize` au lieu de `video_active: bool`.

Lancer : `cargo test plan_batch`  
Resultat attendu : erreur de compilation (signature incompatible).

- [ ] **Etape 2 : implementation**

Modifier la signature de `plan_batch` dans `src/main.rs` :

```rust
fn plan_batch(
    draw: &mut dyn FnMut() -> Option<PathBuf>,
    defer: &mut dyn FnMut(PathBuf),
    is_video: &dyn Fn(&Path) -> bool,
    screens: &[usize],
    slots_video: usize,
) -> Vec<(usize, PathBuf)>
```

Dans le corps, remplacer `let mut video_in_lot = false;` par `let mut slots_restants = slots_video;`.

Remplacer la condition de refus (ligne 226 actuelle) :

```rust
if is_video(&chemin) && (video_active || video_in_lot) {
```

par :

```rust
if is_video(&chemin) && slots_restants == 0 {
```

Remplacer `video_in_lot = true;` par `slots_restants -= 1;`.

Adapter l'appel dans `apply_next` (src/main.rs:560-566) : remplacer `video_active` par `slots_video`. Le calcul de `slots_video` (dans `apply_next`, avant l'appel) est :

```rust
let slots_video = if self.config.multi_videos {
    screens.len()
} else {
    if self.videos.is_empty() { 1 } else { 0 }
};
```

Note : `self.videos` n'existe pas encore a cette tache (c'est T4). Provisoirement, remplacer l'ancien `let video_active = self.video.is_some();` par :

```rust
let slots_video: usize = if self.video.is_some() { 0 } else { 1 };
```

Cela maintient le comportement mono-video actuel. La generalisation multi-videos sera faite en T4.

Adapter les tests existants dans `plan_batch_tests` qui passaient `false`/`true` : remplacer `false` par `1` (un slot disponible) et `true` par `0` (aucun slot).

- [ ] **Etape 3 : relancer et constater le vert**

`cargo test plan_batch`  
Resultat attendu : 6 nouveaux tests verts + tests existants adaptes verts.

- [ ] **Etape 4 : fmt, clippy, suite complete**

```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Critere de done : suite complete verte (98 tests environ).

---

## Tache 4 : main.rs -- videos Vec, apply_next generalise, kill_all/kill_on_screen, ban, recycle

**Fichiers a modifier :** `src/main.rs`  
**Commande de test :** `cargo test` (suite complete -- la logique est glue Win32 sauf plan_batch deja teste)

### Contexte

C'est la tache centrale. Elle remplace `video: Option<VideoSession>` par `videos: Vec<VideoSession>`, adapte `apply_next` pour gerer N sessions, refond les methodes de destruction, et met a jour `ban` et `recycle`. Aucun nouveau test pur n'est possible pour la logique Win32 ; la verification se fait par compilation + suite verte + test manuel (T7).

**Perimetre exact des modifications (par ordre de dependance) :**

**4.1 -- Remplacement du champ `App::video`**

Dans la struct `App` (src/main.rs autour de ligne 129-130), remplacer :

```rust
video: Option<video::VideoSession>,
```

par :

```rust
/// Sessions video actives (au plus une par ecran ; vide si aucune video ne tourne).
videos: Vec<video::VideoSession>,
```

Dans `App::new`, remplacer `video: None,` par `videos: Vec::new(),`.

**4.2 -- kill_all_videos et kill_video_on_screen**

Remplacer `kill_active_video` (src/main.rs:466-470) par deux methodes :

```rust
/// Tue toutes les sessions video actives (mpv + fenetre hote).
/// Utilisee pour : pause, quit, Fond suivant global, ecran noir global.
fn kill_all_videos(&mut self) {
    for mut v in self.videos.drain(..) {
        v.kill();
    }
}

/// Tue la session video sur l'ecran `screen` si elle existe.
/// Utilisee pour : ban et recyclage d'une video sur un ecran precis.
fn kill_video_on_screen(&mut self, screen: usize) {
    if let Some(pos) = self.videos.iter().position(|v| v.screen == screen) {
        let mut session = self.videos.swap_remove(pos);
        session.kill();
    }
}
```

Adapter tous les sites d'appel de `kill_active_video` vers `kill_all_videos` :
- `apply_next` ligne 537 (fin de video detectee) -- voir 4.3 ci-dessous.
- `handle_hotkey` Next : src/main.rs:798 -> `self.kill_all_videos()`.
- `handle_hotkey` Pause : src/main.rs:804 -> `self.kill_all_videos()`.
- Dispatch `TrayAction::StartStop` (branche arret).
- Dispatch `TrayAction::Pause` (branche arret).
- Dispatch `TrayAction::Blackout`.
- Dispatch `TrayAction::Quit`.
- Bouton StartStop dans l'UI (branche arret).

**4.3 -- apply_next**

Modifications dans la methode `apply_next` :

*Detection de fin par session* (remplacement de src/main.rs:521-537) :

```rust
// Detecter les sessions terminees et les traiter.
let mut terminees: Vec<(bool, std::time::Duration, PathBuf)> = Vec::new();
self.videos.retain_mut(|v| {
    if let Some(succes) = v.finished_success() {
        terminees.push((succes, v.elapsed(), v.path.clone()));
        false // retirer du Vec
    } else {
        true // conserver
    }
});
for (succes, duree, chemin) in terminees {
    if video::failed_fast(succes, duree) {
        self.unreadable.insert(chemin);
        self.persist_state();
    }
    // La session est deja retiree du Vec par retain_mut ; le Drop la tue.
}
```

Note : `retain_mut` est stable depuis Rust 1.61. Verifier sa disponibilite dans la toolchain du projet (`rust-toolchain.toml` ou edition). Alternative si absent : boucle avec `drain_filter` ou collecte des indices.

*Ecrans exclus* (remplacement de src/main.rs:541-542) :

```rust
let ecrans_video: std::collections::HashSet<usize> =
    self.videos.iter().map(|v| v.screen).collect();
let screens: Vec<usize> = (0..n).filter(|i| !ecrans_video.contains(i)).collect();
```

*Calcul de slots_video* (a ajouter avant l'appel a `plan_batch`) :

```rust
let slots_video = if self.config.multi_videos {
    screens.len()
} else if self.videos.is_empty() {
    1
} else {
    0
};
```

(Forme else-if pour eviter le lint clippy collapsible_else_if.)

Remplacer l'ancienne ligne `let video_active = self.video.is_some();` par ce calcul.

*Garde epuisement* (src/main.rs:586 actuel) :

Remplacer `self.video.is_none()` par `self.videos.is_empty()`.

Remplacer `self.video.is_some()` (branche blacken_screens) par `!self.videos.is_empty()`.

*Spawn multiple* (src/main.rs:613) :

Remplacer `self.video = Some(session);` par `self.videos.push(session);`.

*Status de fin* (src/main.rs apres la boucle d'application) :

Remplacer les occurrences de `self.video.is_none()` dans le calcul du statut par `self.videos.is_empty()`.

**4.4 -- ban et recycle**

`ban` (src/main.rs:757) : remplacer :

```rust
if self.video.as_ref().map(|v| v.path == path).unwrap_or(false) {
    self.kill_active_video();
}
```

par :

```rust
if let Some(pos) = self.videos.iter().position(|v| v.path == path) {
    let screen = self.videos[pos].screen;
    self.kill_video_on_screen(screen);
}
```

`recycle` (src/main.rs:813) : meme transformation.

**4.5 -- raise periodique dans apply_next**

La boucle de re-raise existante (qui appelle `v.raise()` apres le spawn) doit etre adaptee pour iterer sur `self.videos` :

```rust
for v in &self.videos {
    v.raise();
}
```

Localiser le site exact dans apply_next (apres application du lot). Si ce raise periodique est dans `update` et non dans `apply_next`, l'adapter en consequence.

- [ ] **Etape 1 : (pas de nouveau test pur)**

La suite existante sert de filet : toute regression dans la logique non-Win32 sera capturee par les tests `plan_batch` (deja verts apres T3).

- [ ] **Etape 2 : implementation**

Appliquer les modifications 4.1 a 4.5 dans l'ordre ci-dessus. Chaque modification doit laisser le code en etat compilable avant de passer a la suivante (utiliser `cargo check` a chaque etape intermediaire).

- [ ] **Etape 3 : fmt, clippy, suite complete**

```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Critere de done : suite complete verte (meme nombre qu'apres T3 -- aucun nouveau test pur dans T4). Aucun `#[allow(dead_code)]` residuel.

---

## Tache 5 : correction 4.8 -- unreadable reserve aux fichiers en cause

**Fichiers a modifier :** `src/main.rs`  
**Commande de test :** `cargo test` (relecture de code, pas de test pur possible)

### Contexte

Spec section 4.8 : aujourd'hui trois branches d'erreur du spawn video insèrent dans `unreadable` (src/main.rs:626, 634, 638) :

- Ligne ~626 : echec `VideoSession::spawn` -> `self.unreadable.insert(chemin.clone())`.
- Ligne ~634 : echec `create_host` -> `self.unreadable.insert(chemin.clone())`.
- Ligne ~638 : mpv.exe introuvable -> `self.unreadable.insert(chemin.clone())`.

Apres T4, ces lignes se trouvent dans la boucle `for (ecran, chemin) in &lot` de `apply_next`. Les numeros de ligne auront change ; localiser par grep.

**Nouveau comportement :**

- Echec `create_host` : retirer `self.unreadable.insert(chemin.clone())`. Conserver `last_err`.
- Echec `VideoSession::spawn` : retirer `self.unreadable.insert(chemin.clone())`. Conserver `last_err` et `workerw::destroy_host(host)`.
- Echec mpv.exe introuvable (`None, _`) : conserver `self.unreadable.insert(chemin.clone())` (comportement existant de la spec 2026-07-09, inchange).

Ces suppressions sont des suppressions litterales de deux lignes `self.unreadable.insert(...)`. Aucun code supplementaire n'est ajoute. La correction est verifiee par relecture.

- [ ] **Etape 1 : localiser par grep**

```
cargo build 2>&1 | head -5
```

Puis grep dans src/main.rs pour les trois occurrences `unreadable.insert` dans le bloc video de la boucle d'application du lot.

- [ ] **Etape 2 : supprimer les deux insertions incorrectes**

Supprimer les lignes `self.unreadable.insert(chemin.clone())` dans les branches `create_host` Err et `spawn` Err. Laisser la branche mpv introuvable inchangee.

- [ ] **Etape 3 : fmt, clippy, suite complete**

```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Critere de done : suite complete verte. Relecture de la branche video de `apply_next` : seule la branche `(None, _)` (mpv introuvable) contient encore `self.unreadable.insert`.

---

## Tache 6 : UI -- setting_checkbox multi_videos + persist

**Fichiers a modifier :** `src/main.rs`  
**Commande de test :** `cargo test` (UI non testable unitairement ; verification par compilation + test manuel T7)

### Contexte

`setting_checkbox` (src/ds/widgets.rs:51-53) prend `&mut bool` et renvoie `true` si la valeur a change. Il est utilise pour "Inclure les sous-dossiers" (src/main.rs:1289-1292). La nouvelle case doit etre inseree apres ce bloc, avant le separateur et le label de statut de bas de panneau. Le libelle exact est defini dans la spec section 2 : "Plusieurs videos simultanees (au plus une par ecran)".

Apres modification de la case, `self.persist()` est appele (la config doit etre ecrite sur disque). Aucun `refresh()` n'est necessaire : le nouveau comportement prend effet au prochain `apply_next` automatiquement.

- [ ] **Etape 1 : (pas de test pur)**

La compilation est le seul critere automatique.

- [ ] **Etape 2 : implementation**

Apres le bloc `setting_checkbox` pour "Inclure les sous-dossiers" (src/main.rs:1289-1292), ajouter :

```rust
let mut multi_videos = self.config.multi_videos;
if setting_checkbox(ui, &mut multi_videos, "Plusieurs videos simultanees (au plus une par ecran)") {
    self.config.multi_videos = multi_videos;
    self.persist();
}
```

- [ ] **Etape 3 : fmt, clippy, suite complete**

```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Critere de done : suite complete verte. Aucun `#[allow(dead_code)]` residuel dans tout le projet.

---

## Tache 7 : scenarios de test manuel

**Fichiers a modifier :** aucun  
**Prerequis :** T1 a T6 termines, `cargo test` vert, binaire reconstruit (`cargo build --release`).

Ces scenarios valident le comportement sur bureau reel (multi-ecrans, mpv, WorkerW). Ils ne sont pas automatisables.

### Preparation

- Au moins deux ecrans connectes.
- Dossier de test contenant des images et au moins 2 fichiers video courts (< 30 s) reconnus (mp4 ou webm).
- `mpv.exe` present a cote du binaire.
- Lancer le binaire en mode normal (pas `--tray`).

### Scenario 7.1 -- mode mono-video (case decochee, comportement de reference)

1. Ouvrir les reglages, verifier que "Plusieurs videos simultanees" est decochee.
2. Lancer la rotation. Attendre un tick incluant une video.
3. Verifier : une seule fenetre mpv est visible, sur un seul ecran.
4. Attendre la fin de la video. Verifier : l'ecran repasse a une image, la rotation continue.
5. Verifier : les autres ecrans (images) ont tourne normalement pendant la lecture de la video.

### Scenario 7.2 -- mode multi-videos (case cochee, comportement cible)

1. Cocher "Plusieurs videos simultanees".
2. Lancer la rotation avec suffisamment de videos dans le dossier (>= nombre d'ecrans).
3. Attendre un tick. Verifier : jusqu'a N fenetres mpv (N = nombre d'ecrans), une par ecran.
4. Verifier : aucun ecran n'affiche deux videos simultanees.
5. Attendre la fin d'une video. Verifier : cet ecran repasse a une image au tick suivant.
6. Verifier : les autres videos continuent sans etre interrompues.

### Scenario 7.3 -- cochage/decochage a chaud

1. Demarrer avec la case cochee, 2 videos actives.
2. Decocher la case. Verifier : les 2 videos en cours continuent (pas de kill immediat).
3. Attendre la fin naturelle des deux videos. Verifier : le tick suivant ne lance qu'une seule video maximum.
4. Recocher la case. Verifier : au prochain tick avec videos, plusieurs sessions peuvent demarrer.

### Scenario 7.4 -- ban d'une video parmi N

1. Mode multi-videos, 2 videos actives sur 2 ecrans.
2. Ouvrir la revue courante. Bannir la video de l'ecran 1.
3. Verifier : mpv sur l'ecran 1 est tue, l'ecran repasse a une image ou au noir.
4. Verifier : la video de l'ecran 2 continue sans interruption.
5. Verifier : la video bannie n'apparait plus dans les ticks suivants.

### Scenario 7.5 -- epuisement du stock avec videos en cours

1. Dossier avec peu de fichiers (2 images, 1 video longue).
2. Mode multi-videos, lancer la rotation.
3. Attendre l'epuisement des images (ecrans sans video passent au noir).
4. Verifier : la video continue jusqu'a sa fin naturelle.
5. Verifier : apres la fin de la video, si le stock est epuise, arret et ecran noir global.

### Scenario 7.6 -- hook WinEvent avec N sessions

1. Mode multi-videos, N videos actives (N >= 2).
2. Changer manuellement le fond statique via les reglages Windows (declenche un EVENT_OBJECT_REORDER sur Progman).
3. Verifier : toutes les fenetres hote sont re-raisees (les N videos restent visibles).
4. Verifier : aucun ecran n'est recouvert par le fond statique.

---

## Points les plus risques

**R1 -- retain_mut sur self.videos dans apply_next (T4)**  
`retain_mut` n'est stable que depuis Rust 1.61. Si la toolchain est anterieure, il faut une alternative (boucle inverse avec `swap_remove`, ou `drain_filter` nightly). Verifier avec `rustc --version` avant d'implementer.

**R2 -- HOOK_HANDLE.0 : double cast *mut c_void <-> isize (T2)**  
`HWINEVENTHOOK.0` est `*mut c_void` (comme `HWND.0`) dans windows 0.58. Le stockage doit passer par `hook.0 as usize as isize` et la restauration par `HWINEVENTHOOK(handle as *mut core::ffi::c_void)`. Un cast direct `as isize` depuis un pointeur est undefined behaviour sur les architectures ou les pointeurs sont non signes.

**R3 -- Mutex::lock dans Drop de RaiseHook (T2)**  
Le Drop de `RaiseHook` est appele via `kill()` (thread principal, hors callback) ou via le Drop de `VideoSession` (meme thread). Il ne peut pas etre appele depuis `raise_event_proc` (la callback ne detient pas de `RaiseHook`). Le `Mutex::lock` bloquant dans Drop est donc sur. Toutefois, si une future evolution appelait Drop depuis un autre thread, le deadlock serait possible. Documenter cette hypothese dans un commentaire.

**R4 -- Garde no-op de raise_host avec N sessions (T2 + T4)**  
`raise_host` contient `if GetWindow(defview, GW_HWNDNEXT).ok() == Some(hwnd) { return; }`. Avec N hotes, seul le premier est juste sous `defview` ; les autres sont plus bas dans le z-order. Le hook appellera `raise_host` pour chacun. Chaque appel repositionne son hote juste sous `defview`, ce qui declenche un nouveau `REORDER`, relancant le hook. La garde stoppe la boucle quand l'hote est deja en bonne position. Sur N hotes, la convergence est garantie mais peut necessiter N iterations de hook. Valider experimentalement en scenario 7.6.

**R5 -- swap_remove dans kill_video_on_screen (T4)**  
`Vec::swap_remove` change l'ordre des elements restants. Cela n'est pas un probleme car `self.videos` est une collection non ordonnee de sessions ; aucun code ne suppose un ordre particulier. Documenter ce choix dans le commentaire de `kill_video_on_screen`.

**R6 -- HashSet non importe dans apply_next (T4)**  
`std::collections::HashSet` est deja utilise dans main.rs (champs `seen` et `unreadable`). Verifier que l'import `use std::collections::HashSet;` est present en tete de fichier avant d'utiliser `HashSet` dans `apply_next`. Si le type est utilise via son chemin complet, aucune modification d'import n'est necessaire.
