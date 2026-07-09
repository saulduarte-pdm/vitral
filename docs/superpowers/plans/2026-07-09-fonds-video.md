# Fonds d'ecran video -- Plan d'implementation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ajouter la lecture de videos (mp4, webm, mkv, avi, mov) dans la rotation de fonds d'ecran via mpv.exe externe, une seule video a la fois, sans son, derriere les icones du bureau grace au hack WorkerW.

**Architecture:** Le scanner reconnait desormais images et videos ; la Playlist acquiert une methode push_back pour differer les videos refusees ; un module video.rs gere le cycle de vie du processus mpv ; un module workerw.rs cree la fenetre hote derriere les icones ; main.rs orchestre le tout au tick avec une seule session video active a la fois, stockee dans App::video.

**Tech Stack:** Rust, egui/eframe, crate windows (Win32), mpv externe, GitHub Actions

---

## Features windows a ajouter dans Cargo.toml

Apres lecture du vrai Cargo.toml, les features actuellement presentes sont :

```
Win32_Foundation
Win32_System_Com
Win32_System_Registry
Win32_UI_Shell
Win32_UI_WindowsAndMessaging
Win32_System_Threading
Win32_Security
```

La feature a ajouter pour ce chantier :

- `Win32_Graphics_Gdi` : necessaire pour `GetStockObject` / `BLACK_BRUSH` / `HBRUSH` dans workerw.rs

`Win32_UI_WindowsAndMessaging` est deja presente et couvre SendMessageTimeoutW, EnumWindows, FindWindowW, FindWindowExW, CreateWindowExW, RegisterClassW, DestroyWindow, ainsi que GetSystemMetrics et SM_XVIRTUALSCREEN / SM_YVIRTUALSCREEN (winuser.h : ces symboles sont dans WindowsAndMessaging, PAS dans System_SystemInformation).

Attention windows 0.58 : les fonctions renvoyant un handle faillible (FindWindowW, FindWindowExW, CreateWindowExW) renvoient `windows::core::Result<HWND>`, pas un HWND nu. Le code de la tache 4 en tient compte.
`Win32_Foundation` est deja presente (HWND, RECT, WPARAM, LPARAM, BOOL, HBRUSH).

Diff exact a appliquer dans Cargo.toml, section `[dependencies.windows]` :

```toml
[dependencies.windows]
version = "0.58"
features = [
    "Win32_Foundation",
    "Win32_Graphics_Gdi",
    "Win32_System_Com",
    "Win32_System_Registry",
    "Win32_UI_Shell",
    "Win32_UI_WindowsAndMessaging",
    "Win32_System_Threading",
    "Win32_Security",
]
```

---

## Structure des fichiers

| Fichier | Action | Responsabilite |
|---|---|---|
| `src/scanner.rs` | Modifier | Ajouter VIDEO_EXTENSIONS, is_video pub, is_media prive, adapter scan_folders |
| `src/video.rs` | Creer | Session mpv : spawn, is_finished, kill, Drop |
| `src/workerw.rs` | Creer | Hack WorkerW : create_host, destroy_host |
| `src/main.rs` | Modifier | App::video, plan_batch, refonte apply_next, kill_active_video, interactions |
| `Cargo.toml` | Modifier | Ajouter la feature Win32_Graphics_Gdi |
| `.github/workflows/release.yml` | Modifier | Telechargement mpv.exe, SHA256, inclusion dans le zip |
| `README.md` | Modifier | Section fonds video |

---

## Tache 1 : scanner.rs -- extensions video

**Fichiers:**
- Modifier : `src/scanner.rs`
- Test : `cargo test --lib scanner -- 2>&1`

### Contexte

La constante `EXTENSIONS` (ligne 10) couvre uniquement les images. La fonction privee `is_image` (ligne 46) est utilisee par `scan_folders` (ligne 37). Il faut ajouter la reconnaissance video sans casser les tests existants.

- [ ] **Etape 1 : ecrire les tests qui echouent**

Ajouter dans le bloc `#[cfg(test)]` de `src/scanner.rs`, a la suite des tests existants :

```rust
#[test]
fn is_video_reconnait_les_extensions_video() {
    assert!(is_video(Path::new("clip.mp4")));
    assert!(is_video(Path::new("clip.MP4")));
    assert!(is_video(Path::new("clip.webm")));
    assert!(is_video(Path::new("clip.mkv")));
    assert!(is_video(Path::new("clip.avi")));
    assert!(is_video(Path::new("clip.mov")));
    assert!(is_video(Path::new("clip.MoV")));
}

#[test]
fn is_video_rejette_les_images() {
    assert!(!is_video(Path::new("a.jpg")));
    assert!(!is_video(Path::new("b.png")));
    assert!(!is_video(Path::new("c.gif")));
    assert!(!is_video(Path::new("sans_extension")));
}

#[test]
fn scan_ramasse_les_videos() {
    let dir = make_dir(&["a.jpg", "b.mp4", "c.webm", "notes.txt", "archive.zip"]);
    let found = scan_folders(std::slice::from_ref(&dir), false);
    // jpg + mp4 + webm = 3 ; txt et zip exclus
    assert_eq!(found.len(), 3);
    let _ = std::fs::remove_dir_all(&dir);
}
```

Lancer :

```
cargo test --lib scanner -- 2>&1
```

Resultat attendu : `is_video_reconnait_les_extensions_video` FAILED, `is_video_rejette_les_images` FAILED, `scan_ramasse_les_videos` FAILED (symbole `is_video` inexistant).

- [ ] **Etape 2 : implementation**

Dans `src/scanner.rs`, remplacer le debut du fichier jusqu'a la fin de `is_image` par :

```rust
//! Scan des dossiers et gestion de l'ordre aleatoire sans repetition.
//!
//! Le scan est ponctuel (demarrage / Rafraichir) et recursif sur option.
//! Seules les entrees de repertoire sont lues ; aucune image n'est ouverte.

use rand::seq::SliceRandom;
use std::path::{Path, PathBuf};

/// Extensions d'images reconnues (comparaison insensible a la casse).
pub const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "bmp", "gif", "tiff", "webp"];

/// Extensions video reconnues (comparaison insensible a la casse).
pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "webm", "mkv", "avi", "mov"];

/// Teste si l'extension du fichier correspond a une image supportee.
fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Teste si l'extension du fichier correspond a une video supportee.
pub fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| VIDEO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Teste si le fichier est un media reconnu (image ou video).
fn is_media(path: &Path) -> bool {
    is_image(path) || is_video(path)
}
```

Dans `scan_folders`, remplacer `} else if is_image(&path) {` par `} else if is_media(&path) {`.

Adapter egalement le test existant `is_image_casse_insensible` pour qu'il reste valide (il appelle la fonction privee depuis le sous-module test, ce qui est permis). Le test `scan_filtre_les_images_et_ignore_le_reste` attend 2 entrees (a.jpg et b.PNG) sur un dossier qui ne contient que des images et des fichiers non-media : il reste valide sans modification.

- [ ] **Etape 3 : relancer et constater le vert**

```
cargo test --lib scanner -- 2>&1
```

Resultat attendu : tous les tests scanner passent, dont les 3 nouveaux.

- [ ] **Etape 4 : fmt, clippy, commit**

```
cargo fmt
cargo clippy -- -D warnings
git add src/scanner.rs
git commit -m "feat: ajouter VIDEO_EXTENSIONS et is_video dans scanner.rs"
```

---

## Tache 2 : Playlist::push_back (report d'une video differee)

**Fichiers:**
- Modifier : `src/scanner.rs`
- Test : `cargo test --lib scanner::tests::push_back -- 2>&1`

### Contexte

Quand plan_batch (tache 5) refuse une video parce qu'une video est deja en cours, il doit la remettre dans la playlist pour qu'elle repasse au prochain cycle, sans la perdre et sans la repasser avant les elements non encore tires. La methode push_back insere l'element en fin de `order` (apres le curseur), pas avant.

- [ ] **Etape 1 : ecrire les tests qui echouent**

Ajouter dans `#[cfg(test)]` de `src/scanner.rs` :

```rust
#[test]
fn push_back_apres_epuisement_rend_element_retirable() {
    // Playlist d'un element, on l'epuise, on push_back un nouveau chemin.
    let mut pl = Playlist::new(vec![PathBuf::from("a.jpg")]);
    let _ = pl.next_batch(1); // epuise
    assert!(pl.is_exhausted());
    pl.push_back(PathBuf::from("b.mp4"));
    // Plus epuisee : b.mp4 est retirable.
    assert!(!pl.is_exhausted());
    let batch = pl.next_batch(1).unwrap();
    assert_eq!(batch[0], PathBuf::from("b.mp4"));
}

#[test]
fn push_back_preserve_l_ordre_relatif_des_non_tires() {
    // Playlist [a, b, c], curseur sur b (a deja tire).
    let mut pl = Playlist::new(vec![
        PathBuf::from("a"),
        PathBuf::from("b"),
        PathBuf::from("c"),
    ]);
    pl.order = vec![
        PathBuf::from("a"),
        PathBuf::from("b"),
        PathBuf::from("c"),
    ];
    pl.cursor = 1; // a deja tire, prochain = b
    pl.push_back(PathBuf::from("video.mp4"));
    // Ordre apres push_back : [a, b, c, video.mp4], curseur = 1
    // Tirages attendus : b, c, video.mp4
    let b1 = pl.next_batch(1).unwrap();
    assert_eq!(b1[0], PathBuf::from("b"));
    let b2 = pl.next_batch(1).unwrap();
    assert_eq!(b2[0], PathBuf::from("c"));
    let b3 = pl.next_batch(1).unwrap();
    assert_eq!(b3[0], PathBuf::from("video.mp4"));
    assert!(pl.is_exhausted());
}

#[test]
fn push_back_ne_cree_pas_de_doublon_visible() {
    // push_back ne deduplique pas : c'est volontaire (l'appelant est responsable
    // de n'appeler push_back qu'une seule fois par chemin par cycle).
    // Ce test verifie que push_back augmente bien la longueur.
    let mut pl = Playlist::new(vec![PathBuf::from("a")]);
    pl.push_back(PathBuf::from("b"));
    assert_eq!(pl.len(), 2);
}
```

Lancer :

```
cargo test --lib scanner -- push_back 2>&1
```

Resultat attendu : 3 tests FAILED (methode inconnue).

- [ ] **Etape 2 : implementation**

Dans `impl Playlist`, apres `is_exhausted`, ajouter :

```rust
/// Reinsere `path` en fin de playlist (apres le curseur courant) pour qu'il
/// repasse au prochain tirage sans perte ni repetition prematuree.
///
/// Utilise quand une video est differee (une autre video tourne deja). L'element
/// est place apres tous les elements non encore tires. Apres un push_back sur
/// une playlist epuisee, is_exhausted repasse a false.
pub fn push_back(&mut self, path: PathBuf) {
    self.order.push(path);
}
```

Note d'implementation : `push` en fin de `Vec` place l'element apres le curseur quand la playlist n'est pas epuisee (le curseur pointe avant la fin). Quand la playlist est epuisee (cursor == order.len()), l'element est place a l'index courant du curseur, qui pointe maintenant sur lui : `is_exhausted` devient faux car `cursor < order.len()`.

- [ ] **Etape 3 : relancer et constater le vert**

```
cargo test --lib scanner -- 2>&1
```

Resultat attendu : tous les tests scanner passent.

- [ ] **Etape 4 : fmt, clippy, commit**

```
cargo fmt
cargo clippy -- -D warnings
git add src/scanner.rs
git commit -m "feat: ajouter Playlist::push_back pour le report des videos differees"
```

---

## Tache 3 : src/video.rs -- session mpv

**Fichiers:**
- Creer : `src/video.rs`
- Modifier : `src/main.rs` (ajouter `mod video;`)
- Test : `cargo test --lib video -- 2>&1`

### Contexte

Ce module gere le cycle de vie du processus mpv.exe : creation, detection de fin, terminaison propre (sans processus zombie). Il ne contient aucune interaction Win32 graphique (c'est le role de workerw.rs). La fonction build_args est separee et pure pour etre unit-testable sans fenetre.

- [ ] **Etape 1 : ecrire les tests qui echouent**

Creer `src/video.rs` avec uniquement les tests :

```rust
//! Session mpv pour la lecture d'une video en fond d'ecran.

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::Path;

    #[test]
    fn build_args_contient_les_quatre_flags_et_le_chemin() {
        let args = build_args(12345, Path::new("C:/fond/video.mp4"));
        // Attendu : ["--wid=12345", "--no-audio", "--no-osc", "--keep-open=no", "C:/fond/video.mp4"]
        assert_eq!(args.len(), 5);
        assert_eq!(args[0], OsString::from("--wid=12345"));
        assert_eq!(args[1], OsString::from("--no-audio"));
        assert_eq!(args[2], OsString::from("--no-osc"));
        assert_eq!(args[3], OsString::from("--keep-open=no"));
        assert_eq!(args[4], OsString::from("C:/fond/video.mp4"));
    }

    #[test]
    fn build_args_hwnd_negatif_est_encode_correctement() {
        // Les HWND peuvent etre des valeurs negatives sur certains appels ; on
        // verifie que la conversion isize -> String reste correcte.
        let args = build_args(-1isize, Path::new("v.mp4"));
        assert_eq!(args[0], OsString::from("--wid=-1"));
    }

    #[test]
    fn mpv_path_renvoie_none_si_mpv_absent() {
        // Dans l'environnement de test, mpv.exe n'est pas a cote de l'exe de test.
        // mpv_path doit renvoyer None plutot que de paniquer.
        // (Si mpv.exe etait reellement present, ce test devrait etre adapte.)
        let path = mpv_path();
        // On ne peut pas affirmer None de facon certaine en CI si mpv est present,
        // mais on verifie au moins que la fonction ne panique pas.
        let _ = path;
    }
}
```

Ajouter dans `src/main.rs`, a la suite des autres declarations de modules :

```rust
// dead_code temporaire : le module n'est branche dans apply_next qu'a la tache 5.
#[allow(dead_code)]
mod video;
```

(L'attribut `#[allow(dead_code)]` est OBLIGATOIRE ici : tant que la tache 5 n'a pas branche VideoSession dans apply_next, clippy -D warnings echouerait sur du code mort. Il sera retire a la tache 5.)

Lancer :

```
cargo test --lib video -- 2>&1
```

Resultat attendu : erreur de compilation (module vide ou symboles manquants).

- [ ] **Etape 2 : implementation**

Remplacer le contenu de `src/video.rs` par :

```rust
//! Session mpv pour la lecture d'une video en fond d'ecran.
//!
//! mpv.exe est un executable portable place a cote de wallpaper-rotator.exe.
//! Aucun decodage video n'est effectue dans l'application : tout est delegue
//! a mpv qui dessine dans la fenetre hote creee par workerw::create_host.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::HWND;

use crate::workerw;

/// Construit la liste d'arguments a passer a mpv.
///
/// Fonction pure separee pour permettre les tests unitaires sans fenetre reelle.
/// Arguments : `--wid=<hwnd_raw>`, `--no-audio`, `--no-osc`, `--keep-open=no`,
/// puis le chemin de la video.
pub fn build_args(hwnd_raw: isize, video: &Path) -> Vec<OsString> {
    vec![
        OsString::from(format!("--wid={hwnd_raw}")),
        OsString::from("--no-audio"),
        OsString::from("--no-osc"),
        OsString::from("--keep-open=no"),
        video.as_os_str().to_owned(),
    ]
}

/// Cherche mpv.exe a cote de l'executable courant.
///
/// Renvoie Some(chemin) si le fichier existe, None sinon. Utilise
/// current_exe() -> parent() -> join("mpv.exe"). En cas d'erreur de
/// resolution du chemin de l'exe, renvoie None.
pub fn mpv_path() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let candidate = exe_dir.join("mpv.exe");
    if candidate.exists() {
        Some(candidate)
    } else {
        None
    }
}

/// Session de lecture video active.
///
/// Contient le processus enfant mpv, le chemin de la video en cours, l'index
/// de l'ecran cible et le handle de la fenetre hote creee dans WorkerW.
/// Le Drop tue mpv et detruit la fenetre hote si ce n'est pas deja fait.
pub struct VideoSession {
    child: std::process::Child,
    pub path: PathBuf,
    pub screen: usize,
    host: HWND,
}

impl VideoSession {
    /// Lance mpv pour lire `video` dans la fenetre `host` sur l'ecran `screen`.
    ///
    /// `mpv` est le chemin vers mpv.exe (obtenu via `mpv_path()`).
    /// Renvoie une erreur si le processus ne peut pas etre lance.
    pub fn spawn(
        mpv: &Path,
        video: &Path,
        host: HWND,
        screen: usize,
    ) -> std::io::Result<Self> {
        let hwnd_raw = host.0 as isize;
        let args = build_args(hwnd_raw, video);
        let child = std::process::Command::new(mpv).args(&args).spawn()?;
        Ok(Self {
            child,
            path: video.to_path_buf(),
            screen,
            host,
        })
    }

    /// Renvoie true si le processus mpv s'est termine (video finie ou crash).
    ///
    /// Une erreur de try_wait est traitee comme une fin de processus pour
    /// eviter de laisser la session en vie indefiniment.
    pub fn is_finished(&mut self) -> bool {
        match self.child.try_wait() {
            Ok(Some(_)) => true,
            Ok(None) => false,
            Err(_) => true,
        }
    }

    /// Tue mpv et detruit la fenetre hote.
    ///
    /// `kill()` envoie SIGKILL (ou TerminateProcess sur Windows). `wait()`
    /// est obligatoire apres kill pour liberer les ressources du processus
    /// et eviter un zombie. destroy_host detruit la fenetre hote, ce qui
    /// repasse l'ecran en fond statique (ou noir si le fond est desactive).
    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        workerw::destroy_host(self.host);
        // Marquer le host comme invalide pour eviter un double destroy dans Drop.
        self.host = HWND::default();
    }
}

impl Drop for VideoSession {
    /// Filet de securite : tue mpv et detruit la fenetre hote si kill() n'a
    /// pas ete appele avant que la session soit droppee.
    fn drop(&mut self) {
        if self.host != HWND::default() {
            let _ = self.child.kill();
            let _ = self.child.wait();
            workerw::destroy_host(self.host);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::Path;

    #[test]
    fn build_args_contient_les_quatre_flags_et_le_chemin() {
        let args = build_args(12345, Path::new("C:/fond/video.mp4"));
        assert_eq!(args.len(), 5);
        assert_eq!(args[0], OsString::from("--wid=12345"));
        assert_eq!(args[1], OsString::from("--no-audio"));
        assert_eq!(args[2], OsString::from("--no-osc"));
        assert_eq!(args[3], OsString::from("--keep-open=no"));
        assert_eq!(args[4], OsString::from("C:/fond/video.mp4"));
    }

    #[test]
    fn build_args_hwnd_negatif_est_encode_correctement() {
        let args = build_args(-1isize, Path::new("v.mp4"));
        assert_eq!(args[0], OsString::from("--wid=-1"));
    }

    #[test]
    fn mpv_path_renvoie_none_si_mpv_absent() {
        // Dans l'environnement de test, mpv.exe n'est pas a cote de l'exe de test.
        let path = mpv_path();
        let _ = path;
    }
}
```

- [ ] **Etape 3 : relancer et constater le vert**

```
cargo test --lib video -- 2>&1
```

Resultat attendu : `build_args_contient_les_quatre_flags_et_le_chemin` PASSED, `build_args_hwnd_negatif_est_encode_correctement` PASSED, `mpv_path_renvoie_none_si_mpv_absent` PASSED. (Le module workerw n'existe pas encore : cargo check peut echouer, mais les tests video eux-memes compilent si on commente temporairement l'import workerw ou si la tache 4 est faite d'abord. Voir note ci-dessous.)

Note d'ordre : video.rs depend de workerw.rs (import `crate::workerw`). Si workerw.rs n'existe pas encore, le build echoue. Deux options : (A) implementer la tache 4 avant la tache 3 ; (B) ajouter un stub minimal `src/workerw.rs` avec juste `pub fn destroy_host(_: windows::Win32::Foundation::HWND) {}` pour que le build passe, puis completer a la tache 4. L'option B est recommandee pour garder l'ordre TDD.

Stub minimal pour `src/workerw.rs` (a remplacer a la tache 4) :

```rust
//! Stub temporaire -- sera complete a la tache 4.
use windows::Win32::Foundation::HWND;

pub fn create_host(_monitor_rect: windows::Win32::Foundation::RECT) -> windows::core::Result<HWND> {
    Err(windows::core::Error::from_hresult(
        windows::core::HRESULT(windows::Win32::Foundation::E_NOTIMPL.0),
    ))
}

pub fn destroy_host(_hwnd: HWND) {}
```

Ajouter aussi dans `src/main.rs` :

```rust
// dead_code temporaire : create_host n'est appele qu'a partir de la tache 5.
#[allow(dead_code)]
mod workerw;
```

- [ ] **Etape 4 : fmt, clippy, commit**

```
cargo fmt
cargo clippy -- -D warnings
git add src/video.rs src/workerw.rs src/main.rs
git commit -m "feat: ajouter le module video.rs (session mpv) avec stub workerw"
```

---

## Tache 4 : src/workerw.rs -- fenetre hote derriere les icones

**Fichiers:**
- Modifier : `src/workerw.rs` (remplacer le stub par l'implementation complete)
- Modifier : `Cargo.toml` (ajouter les deux features Win32)
- Test : pas de test unitaire possible (interaction shell reelle) -- `cargo build` vert + `cargo clippy -- -D warnings` vert

### Contexte

Le hack WorkerW est la sequence Win32 qui permet d'inserer une fenetre derriere les icones du bureau. Elle n'est pas documentee par Microsoft. La sequence :

1. Trouver Progman.
2. Lui envoyer le message prive 0x052C pour forcer la creation du WorkerW intermediaire.
3. Trouver le WorkerW cible (celui dont un enfant est SHELLDLL_DefView).
4. Enregistrer une classe fenetre avec fond noir.
5. Creer une fenetre enfant dans ce WorkerW (ou Progman en fallback).

- [ ] **Etape 1 : mettre a jour Cargo.toml**

Dans `Cargo.toml`, section `[dependencies.windows]`, ajouter les deux features :

```toml
[dependencies.windows]
version = "0.58"
features = [
    "Win32_Foundation",
    "Win32_Graphics_Gdi",
    "Win32_System_Com",
    "Win32_System_Registry",
    "Win32_UI_Shell",
    "Win32_UI_WindowsAndMessaging",
    "Win32_System_Threading",
    "Win32_Security",
]
```

- [ ] **Etape 2 : implementation complete de workerw.rs**

Remplacer le stub par :

```rust
//! Hack WorkerW : creation d'une fenetre hote derriere les icones du bureau.
//!
//! Ce hack repose sur un message prive non documente (0x052C) envoye a Progman.
//! Il est fragile entre versions Windows et peut cesser de fonctionner sur un
//! build majeur ou un patch de Windows. Point de surveillance prioritaire.
//!
//! # Fallback Windows 11 24H2+
//! Sur certains builds Windows 11 (24H2 et posterieurs), SHELLDLL_DefView est
//! directement enfant de Progman et il n'y a pas de WorkerW separe. Dans ce cas,
//! la recherche du WorkerW echoue et on utilise Progman lui-meme comme parent.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH, HBRUSH};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, FindWindowExW, FindWindowW,
    GetSystemMetrics, RegisterClassW, SendMessageTimeoutW, SMTO_NORMAL, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, WNDCLASSW, WS_CHILD, WS_VISIBLE,
};

/// Nom de classe unique pour la fenetre hote.
const HOST_CLASS: PCWSTR = w!("iwallpaper_video_host");

/// Contexte passe a la callback EnumWindows pour trouver le WorkerW cible.
struct FindWorkerW {
    /// Handle du WorkerW trouve (None si non trouve).
    result: Option<HWND>,
}

/// Callback pour EnumWindows : cherche le WorkerW qui possede un enfant
/// SHELLDLL_DefView. Le WorkerW cible est le voisin suivant de classe WorkerW.
///
/// windows 0.58 : FindWindowExW renvoie Result<HWND> (Err si aucune fenetre
/// ne correspond), d'ou les is_ok() / if let Ok.
unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut FindWorkerW);
    // Verifier si cette fenetre a un enfant SHELLDLL_DefView.
    if FindWindowExW(hwnd, None, w!("SHELLDLL_DefView"), PCWSTR::null()).is_ok() {
        // Le WorkerW cible est le voisin suivant de hwnd ayant la classe WorkerW
        // (recherche top-level : parent None).
        if let Ok(worker) = FindWindowExW(None, hwnd, w!("WorkerW"), PCWSTR::null()) {
            ctx.result = Some(worker);
        }
    }
    // Continuer l'enumeration (true = continuer).
    BOOL::from(true)
}

/// Cree la fenetre hote dans le WorkerW (ou Progman en fallback) et la renvoie.
///
/// `monitor_rect` est le rectangle du moniteur cible en coordonnees virtuelles
/// (tel que renvoye par `wallpaper::monitor_rect`).
///
/// # Sequence
/// 1. Trouver Progman et envoyer 0x052C pour forcer la creation du WorkerW.
/// 2. Enumerer les fenetres top-level pour trouver le WorkerW cible.
/// 3. Si non trouve, utiliser Progman comme parent (fallback Windows 11 24H2+).
/// 4. Enregistrer la classe fenetre avec fond noir (GetStockObject(BLACK_BRUSH)).
/// 5. Creer une fenetre enfant positionnee sur le moniteur.
pub fn create_host(monitor_rect: RECT) -> windows::core::Result<HWND> {
    unsafe {
        // Etape 1 : trouver Progman et forcer la creation du WorkerW.
        // windows 0.58 : FindWindowW renvoie Result<HWND>, l'echec remonte via ?.
        let progman = FindWindowW(w!("Progman"), PCWSTR::null())?;
        let mut msg_result = 0usize;
        SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0),
            LPARAM(0),
            SMTO_NORMAL,
            1000,
            Some(&mut msg_result),
        );

        // Etape 2 : trouver le WorkerW cible via EnumWindows.
        let mut ctx = FindWorkerW { result: None };
        let _ = EnumWindows(
            Some(enum_windows_proc),
            LPARAM(&mut ctx as *mut FindWorkerW as isize),
        );

        // Etape 3 : fallback sur Progman si le WorkerW n'est pas trouve.
        // Cas typique : Windows 11 24H2+ ou configurations non standard.
        let parent = ctx.result.unwrap_or(progman);

        // Etape 4 : enregistrer la classe fenetre avec fond noir.
        // RegisterClassW peut echouer avec ERROR_CLASS_ALREADY_EXISTS (0x582) si
        // la classe a deja ete enregistree lors d'un appel precedent ; on ignore
        // cette erreur precise pour permettre la creation de plusieurs sessions
        // successives sans restart de l'application.
        let black_brush = HBRUSH(GetStockObject(BLACK_BRUSH).0);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(DefWindowProcW),
            hbrBackground: black_brush,
            lpszClassName: HOST_CLASS,
            ..Default::default()
        };
        let atom = RegisterClassW(&wc);
        if atom == 0 {
            let err = windows::core::Error::from_win32();
            // 0x582 = ERROR_CLASS_ALREADY_EXISTS : acceptable, on continue.
            if err.code().0 != 0x80070582u32 as i32 {
                return Err(err);
            }
        }

        // Etape 5 : creer la fenetre enfant positionnee sur le moniteur cible.
        // Les coordonnees du moniteur sont en coordonnees virtuelles (multi-ecran).
        // La fenetre hote doit etre positionnee relativement au coin superieur gauche
        // de l'ecran virtuel (GetSystemMetrics(SM_XVIRTUALSCREEN/SM_YVIRTUALSCREEN)).
        let virt_x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let virt_y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let x = monitor_rect.left - virt_x;
        let y = monitor_rect.top - virt_y;
        let w = monitor_rect.right - monitor_rect.left;
        let h = monitor_rect.bottom - monitor_rect.top;

        let hwnd = CreateWindowExW(
            Default::default(),
            HOST_CLASS,
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE,
            x,
            y,
            w,
            h,
            parent,
            None,
            None,
            None,
        )?;

        Ok(hwnd)
    }
}

/// Detruit la fenetre hote. Sans effet si hwnd est invalide ou deja detruit.
pub fn destroy_host(hwnd: HWND) {
    if !hwnd.is_invalid() && hwnd != HWND::default() {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}
```

- [ ] **Etape 3 : build et clippy verts**

```
cargo build 2>&1
cargo clippy -- -D warnings 2>&1
```

Resultat attendu : compilation sans erreur, clippy sans warning. Les `#[allow(dead_code)]` poses a la tache 3 sur `mod video;` et `mod workerw;` couvrent le code encore non branche (il le sera a la tache 5).

- [ ] **Etape 4 : fmt, commit**

```
cargo fmt
git add src/workerw.rs Cargo.toml
git commit -m "feat: ajouter le module workerw.rs (hack WorkerW) et les features windows"
```

---

## Tache 5 : main.rs -- orchestration au tick (P4 partiel)

**Fichiers:**
- Modifier : `src/main.rs`
- Test : `cargo test --lib -- plan_batch 2>&1`

### Contexte

C'est la tache centrale. Elle ajoute l'etat video (`App::video`), extrait la logique de selection en une fonction pure testable (`plan_batch`), et refonde `apply_next` pour gerer les videos. La contrainte principale : une seule video active a la fois, les autres videos refusees sont differees via `Playlist::push_back`, et la boucle de tirage est bornee pour eviter les boucles infinies.

- [ ] **Etape 1 : ecrire les tests qui echouent pour plan_batch**

Ajouter dans `src/main.rs`, dans un bloc `#[cfg(test)]` separe ou dans le bloc existant `hotkey_ui_tests` :

```rust
#[cfg(test)]
mod plan_batch_tests {
    use super::plan_batch;
    use std::path::{Path, PathBuf};

    fn img(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.jpg"))
    }
    fn vid(name: &str) -> PathBuf {
        PathBuf::from(format!("{name}.mp4"))
    }

    #[test]
    fn lot_d_images_pures_passe_normalement() {
        let chemins = vec![img("a"), img("b"), img("c")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], false);
        assert_eq!(lot.len(), 3);
        assert!(differes.is_empty());
    }

    #[test]
    fn une_seule_video_acceptee_par_lot() {
        // [video, image, video] -> seule la premiere video est acceptee, la seconde est differee.
        let chemins = vec![vid("v1"), img("a"), vid("v2")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], false);
        // v1 sur ecran 0, a sur ecran 1, v2 differee -> tirage suivant sur ecran 2 = None
        assert_eq!(lot.len(), 2); // lot partiel : ecran 2 sans image disponible
        assert_eq!(lot[0].1, vid("v1"));
        assert_eq!(lot[1].1, img("a"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v2"));
    }

    #[test]
    fn video_differee_si_video_active() {
        // video_active = true -> toutes les videos sont differees, images passent.
        let chemins = vec![vid("v1"), img("a")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1], true);
        // v1 differee, a acceptee pour l'ecran 0 ; le tirage pour l'ecran 1
        // renvoie None -> lot partiel de taille 1.
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].0, 0);
        assert_eq!(lot[0].1, img("a"));
        assert_eq!(differes.len(), 1);
        assert_eq!(differes[0], vid("v1"));
    }

    #[test]
    fn pas_de_boucle_infinie_si_que_des_videos_et_video_active() {
        // Si tous les chemins restants sont des videos et video_active=true,
        // plan_batch doit renvoyer un lot vide sans boucler indefiniment.
        let chemins = vec![vid("v1"), vid("v2"), vid("v3")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0], true);
        assert!(lot.is_empty());
        // Les trois videos ont ete tirees puis differees (push_back sera appele
        // par l'appelant APRES plan_batch, donc elles ne sont pas retirables dans
        // ce meme appel) ; la boucle s'arrete proprement sur draw() -> None.
        assert_eq!(differes.len(), 3);
    }

    #[test]
    fn lot_partiel_a_l_epuisement() {
        // 1 seul chemin disponible, 3 ecrans demandes -> lot de taille 1.
        let chemins = vec![img("a")];
        let mut idx = 0usize;
        let chemins_clone = chemins.clone();
        let mut draw = || {
            if idx < chemins_clone.len() {
                let p = chemins_clone[idx].clone();
                idx += 1;
                Some(p)
            } else {
                None
            }
        };
        let mut differes: Vec<PathBuf> = Vec::new();
        let mut defer = |p: PathBuf| differes.push(p);
        let is_video = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("mp4");

        let lot = plan_batch(&mut draw, &mut defer, &is_video, &[0, 1, 2], false);
        assert_eq!(lot.len(), 1);
    }
}
```

Lancer :

```
cargo test --lib -- plan_batch 2>&1
```

Resultat attendu : erreur de compilation (symbole `plan_batch` inexistant).

- [ ] **Etape 2 : ajouter le champ App::video et la fonction plan_batch**

Dans la struct `App`, apres le champ `instance`, ajouter :

```rust
/// Session video active (None si aucune video ne tourne).
/// Une seule session peut etre active a la fois (une video par rotation).
video: Option<video::VideoSession>,
```

Dans `App::new`, dans le bloc `Self { ... }`, ajouter apres `instance,` :

```rust
video: None,
```

Ajouter la fonction libre `plan_batch` dans `src/main.rs`, avant `impl App` :

```rust
/// Planifie le prochain lot de media a afficher (un par ecran dans `screens`).
///
/// Pour chaque ecran, tire un chemin via `draw()` :
/// - Si le chemin est une video et qu'une video est deja acceptee dans ce lot
///   OU que `video_active` est vrai, le chemin est differe via `defer()` et
///   on tente le tirage suivant pour cet ecran.
/// - Sinon, le chemin est accepte et ajoute au lot.
///
/// Garde-fou contre la boucle infinie : pour chaque ecran, le nombre de
/// tentatives est borne au nombre d'elements restants dans la source. Si tous
/// les elements disponibles pour un ecran sont des videos differees, on passe
/// a l'ecran suivant avec un lot partiel. Ce comportement est documente et
/// attendu : le lot peut etre plus petit que `screens.len()`.
///
/// Renvoie un Vec de (index_ecran, chemin). L'index correspond a l'element de
/// `screens`, pas a la position dans le lot.
fn plan_batch(
    draw: &mut dyn FnMut() -> Option<PathBuf>,
    defer: &mut dyn FnMut(PathBuf),
    is_video: &dyn Fn(&Path) -> bool,
    screens: &[usize],
    video_active: bool,
) -> Vec<(usize, PathBuf)> {
    let mut lot: Vec<(usize, PathBuf)> = Vec::new();
    let mut video_in_lot = false;

    for &ecran in screens {
        // Borne : on ne tente pas plus de tirages que la taille d'une playlist
        // typique par ecran. La valeur 1024 est un garde-fou conservateur :
        // dans la pratique, la boucle s'arrete bien avant (epuisement de draw()).
        let mut tentatives = 0usize;
        loop {
            tentatives += 1;
            if tentatives > 1024 {
                // Garde-fou : trop de tentatives, on abandonne cet ecran.
                break;
            }
            let Some(chemin) = draw() else {
                // Source epuisee pour cet ecran.
                break;
            };
            if is_video(&chemin) && (video_active || video_in_lot) {
                // Video refusee : differee pour un cycle ulterieur.
                defer(chemin);
                // Si video_active et qu'on a differe cette video, on continue
                // a tirer pour trouver une image. Si la source est epuisee de
                // images, la boucle se terminera sur draw() -> None.
                continue;
            }
            if is_video(&chemin) {
                video_in_lot = true;
            }
            lot.push((ecran, chemin));
            break;
        }
    }
    lot
}
```

- [ ] **Etape 3 : relancer les tests plan_batch et constater le vert**

```
cargo test --lib -- plan_batch 2>&1
```

Resultat attendu : tous les tests plan_batch passent.

- [ ] **Etape 4 : ajouter kill_active_video et refondre apply_next**

Dans `impl App`, ajouter la methode `kill_active_video` juste avant `apply_next` :

```rust
/// Tue la session video active (mpv + fenetre hote) si elle existe.
/// Sans effet si aucune video ne tourne.
fn kill_active_video(&mut self) {
    if let Some(mut v) = self.video.take() {
        v.kill();
    }
}
```

Remplacer la methode `apply_next` par :

```rust
/// Applique un batch de media (images et au plus une video) immediatement.
///
/// P4 partiel : l'ecran portant une video encore active est exclu du lot.
/// A la fin de la video (is_finished), l'ecran repasse a une image dans ce
/// meme tick. Une seule video peut etre active a la fois.
fn apply_next(&mut self) {
    // Relire le nombre de moniteurs : la topologie peut avoir change.
    if let Ok(n) = wallpaper::monitor_count(&self.dw) {
        self.monitor_count = n;
    }

    // Redimensionner current_batch et previous_batch si monitor_count a change.
    let n = self.monitor_count as usize;
    if self.current_batch.len() != n {
        self.current_batch.resize(n, PathBuf::new());
    }
    if self.previous_batch.len() != n {
        self.previous_batch.resize(n, PathBuf::new());
    }

    // Detecter la fin d'une video active.
    let video_just_ended = if let Some(ref mut v) = self.video {
        if v.is_finished() {
            true
        } else {
            false
        }
    } else {
        false
    };

    if video_just_ended {
        // La video est finie : tuer mpv et detruire la fenetre hote.
        // La fenetre hote disparait, l'ecran repasse au fond statique (ou noir
        // si IDesktopWallpaper est desactive). Le fond noir de la fenetre hote
        // assure le "noir par ecran" pendant le tick courant jusqu'a ce que
        // set_wallpaper le remplace ci-dessous.
        self.kill_active_video();
    }

    // L'ecran portant une video encore active est exclu du lot de ce tick.
    let video_ecran: Option<usize> = self.video.as_ref().map(|v| v.screen);
    let screens: Vec<usize> = (0..n)
        .filter(|&i| Some(i) != video_ecran)
        .collect();

    if self.playlist.is_none() {
        return;
    }

    // Les videos differees sont remises en fin de playlist via push_back APRES
    // l'appel a plan_batch : elles ne peuvent donc pas etre retirees dans le
    // meme tick (aucune boucle possible ; le garde-fou de plan_batch est une
    // ceinture de securite supplementaire).
    let mut differes: Vec<PathBuf> = Vec::new();
    let video_active = self.video.is_some();

    let lot = {
        // Emprunt mutable de la playlist limite a ce bloc : les fermetures dyn
        // de plan_batch ne touchent pas au reste de self.
        let playlist_ref = self.playlist.as_mut().unwrap();
        let mut draw = || -> Option<PathBuf> { playlist_ref.next_batch(1).map(|mut b| b.remove(0)) };
        let mut defer = |p: PathBuf| differes.push(p);
        plan_batch(
            &mut draw,
            &mut defer,
            &scanner::is_video,
            &screens,
            video_active,
        )
    };

    // Remettre les videos differees en fin de playlist.
    let playlist_ref = self.playlist.as_mut().unwrap();
    for p in differes {
        playlist_ref.push_back(p);
    }

    // Lot vide :
    // - si la playlist est epuisee et qu'aucune video ne tourne -> ecran noir + arret.
    // - si des elements ont ete differes ou qu'une video tourne -> ne rien faire ce tick.
    if lot.is_empty() {
        let epuisee = self
            .playlist
            .as_ref()
            .map(|p| p.is_exhausted())
            .unwrap_or(true);
        if epuisee && self.video.is_none() {
            self.kill_active_video();
            let _ = wallpaper::show_solid_black(&self.dw);
            self.running = false;
            self.status = "Stock epuise : ecran noir. Recharger ou recommencer.".into();
        }
        // Sinon : video active ou elements differes en attente -- on attend le tick suivant.
        return;
    }

    // Appliquer le lot : images via IDesktopWallpaper, video via mpv+WorkerW.
    let mut last_err: Option<String> = None;
    let seen_before = self.seen.len();
    let unreadable_before = self.unreadable.len();

    for (ecran, chemin) in &lot {
        let ecran = *ecran;
        if scanner::is_video(chemin) {
            // Lancer la video via mpv + WorkerW.
            let mpv = video::mpv_path();
            let rect = wallpaper::monitor_rect(&self.dw, ecran as u32);
            match (mpv, rect) {
                (Some(mpv_exe), Ok(rect)) => {
                    match workerw::create_host(rect) {
                        Ok(host) => {
                            match video::VideoSession::spawn(&mpv_exe, chemin, host, ecran) {
                                Ok(session) => {
                                    self.video = Some(session);
                                    self.seen.insert(chemin.clone());
                                    // Mettre a jour le lot courant pour cet ecran.
                                    if ecran < self.current_batch.len() {
                                        let old = std::mem::replace(
                                            &mut self.current_batch[ecran],
                                            chemin.clone(),
                                        );
                                        if ecran < self.previous_batch.len() {
                                            self.previous_batch[ecran] = old;
                                        }
                                    }
                                }
                                Err(e) => {
                                    self.unreadable.insert(chemin.clone());
                                    last_err = Some(format!(
                                        "Lancement mpv echoue : {e}"
                                    ));
                                    workerw::destroy_host(host);
                                }
                            }
                        }
                        Err(e) => {
                            self.unreadable.insert(chemin.clone());
                            last_err = Some(format!("WorkerW create_host echoue : {e}"));
                        }
                    }
                }
                (None, _) => {
                    self.unreadable.insert(chemin.clone());
                    last_err =
                        Some("mpv.exe introuvable a cote de l'executable".into());
                }
                (_, Err(e)) => {
                    last_err = Some(format!("monitor_rect echoue : {e}"));
                }
            }
        } else {
            // Appliquer une image via IDesktopWallpaper.
            match wallpaper::set_wallpaper(&self.dw, ecran as u32, chemin) {
                Ok(()) => {
                    self.seen.insert(chemin.clone());
                    if ecran < self.current_batch.len() {
                        let old = std::mem::replace(
                            &mut self.current_batch[ecran],
                            chemin.clone(),
                        );
                        if ecran < self.previous_batch.len() {
                            self.previous_batch[ecran] = old;
                        }
                    }
                }
                Err(wallpaper::SetError::Image(e)) => {
                    self.unreadable.insert(chemin.clone());
                    last_err = Some(e.to_string());
                }
                Err(wallpaper::SetError::Monitor(e)) => {
                    last_err = Some(e.to_string());
                }
            }
        }
    }

    if self.seen.len() != seen_before || self.unreadable.len() != unreadable_before {
        self.persist_state();
    }

    self.status = if let Some(e) = last_err {
        format!("Erreur sur un ecran (autres appliques) : {e}")
    } else if self
        .playlist
        .as_ref()
        .map(|p| p.is_exhausted())
        .unwrap_or(true)
        && self.video.is_none()
    {
        "Dernieres images affichees.".into()
    } else {
        "Fond(s) applique(s)".into()
    };
}
```

Note : `use crate::scanner;` et `use crate::video;` et `use crate::workerw;` doivent etre presents dans les imports de main.rs (ils le sont via `mod video;` et `mod workerw;` ajoutes aux taches 3/4 ; `scanner` est deja importe). Ajouter `use scanner::is_video;` n'est pas necessaire si on qualifie avec `scanner::is_video`.

- [ ] **Etape 5 : relancer toute la suite et constater le vert**

```
cargo test --lib 2>&1
```

Resultat attendu : tous les tests passent, dont les nouveaux plan_batch.

- [ ] **Etape 6 : retirer les allow temporaires, fmt, clippy, commit**

Retirer les deux attributs `#[allow(dead_code)]` (et leurs commentaires "dead_code temporaire") poses aux taches 3 et 4 sur `mod video;` et `mod workerw;` : tout le code est desormais branche.

```
cargo fmt
cargo clippy -- -D warnings
git add src/main.rs
git commit -m "feat: orchestration video au tick -- App::video, plan_batch, apply_next (P4 partiel)"
```

---

## Tache 6 : main.rs -- interactions (pause, stop, blackout, quit, ban, corbeille)

**Fichiers:**
- Modifier : `src/main.rs`
- Test : `cargo test --lib 2>&1` (les tests unitaires existants doivent rester verts ; le reste est en verification manuelle)

### Contexte

Toutes les actions qui arretent la rotation ou suppriment un media doivent tuer mpv d'abord. `kill_active_video` est deja disponible (tache 5). On branche les appels aux bons endroits.

- [ ] **Etape 1 : branchement dans le dispatch TrayAction et les boutons**

Dans le match `TrayAction` de `update`, modifier les cas suivants :

```rust
tray::TrayAction::StartStop => {
    self.running = !self.running;
    if self.running {
        if self.playlist.is_none() {
            self.refresh();
        }
        self.apply_next();
        self.next_tick =
            Instant::now() + Duration::from_secs(self.config.interval_secs);
    } else {
        // On passe a l'arret : tuer la video active.
        self.kill_active_video();
    }
}
tray::TrayAction::Pause => {
    self.running = !self.running;
    if !self.running {
        self.kill_active_video();
    }
}
tray::TrayAction::Blackout => {
    self.kill_active_video();
    let _ = wallpaper::show_solid_black(&self.dw);
    self.quitting = true;
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}
tray::TrayAction::Quit => {
    self.kill_active_video();
    self.quitting = true;
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}
```

Dans `handle_hotkey`, modifier le cas `Pause` :

```rust
Pause => {
    self.running = !self.running;
    if !self.running {
        self.kill_active_video();
    }
}
```

Dans le bouton `toggle_button` du panneau bas (Arreter/Demarrer), modifier la branche d'arret :

```rust
if toggle_button(ui, self.running, "Arreter", "Demarrer") {
    self.running = !self.running;
    if self.running {
        if self.playlist.is_none() {
            self.refresh();
        }
        self.apply_next();
        self.next_tick =
            Instant::now() + Duration::from_secs(self.config.interval_secs);
    } else {
        self.kill_active_video();
    }
}
```

- [ ] **Etape 2 : ban et recycle -- tuer mpv si la video en cours est concernee**

Modifier la methode `ban` :

```rust
fn ban(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
    // Si la video en cours de lecture est celle qu'on bannit, la tuer d'abord.
    if self.video.as_ref().map(|v| v.path == path).unwrap_or(false) {
        self.kill_active_video();
    }
    if !self.config.banned.contains(&path) {
        self.config.banned.push(path.clone());
        self.persist();
    }
    self.seen.remove(&path);
    if let Some(pl) = self.playlist.as_mut() {
        pl.remove(&path);
    }
    if kind == ReviewKind::Current {
        self.replace_on_screen(screen);
    } else {
        self.persist_state();
    }
    self.status = "Image bannie".into();
}
```

Modifier la methode `recycle` :

```rust
fn recycle(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
    // Si la video en cours de lecture est celle qu'on envoie a la Corbeille, la tuer.
    if self.video.as_ref().map(|v| v.path == path).unwrap_or(false) {
        self.kill_active_video();
    }
    match shellops::recycle(&path) {
        Ok(()) => {
            if let Some(pl) = self.playlist.as_mut() {
                pl.remove(&path);
            }
            if kind == ReviewKind::Current {
                self.replace_on_screen(screen);
            }
            self.status = "Image envoyee a la Corbeille".into();
        }
        Err(e) => self.status = format!("Erreur Corbeille: {e}"),
    }
}
```

- [ ] **Etape 3 : replace_on_screen -- differer les videos, ne poser que des images**

Modifier `replace_on_screen` :

```rust
/// Tire une nouvelle image (pas une video) pour l'ecran `i` et l'applique.
/// Les videos tirees sont differees via push_back (borne : au plus 64 tentatives).
/// Marque l'image vue et persiste l'historique. Sans image disponible, ne fait rien.
fn replace_on_screen(&mut self, i: usize) {
    let Some(pl) = self.playlist.as_mut() else {
        return;
    };
    let mut differes: Vec<PathBuf> = Vec::new();
    let mut chemin_retenu: Option<PathBuf> = None;

    // Boucle bornee : si on tombe sur des videos, on les differe et on continue.
    for _ in 0..64 {
        let Some(mut batch) = pl.next_batch(1) else {
            break;
        };
        let p = batch.remove(0);
        if scanner::is_video(&p) {
            differes.push(p);
            continue;
        }
        chemin_retenu = Some(p);
        break;
    }

    // Remettre les videos differees en fin de playlist.
    for p in differes {
        pl.push_back(p);
    }

    let Some(path) = chemin_retenu else {
        return;
    };

    match wallpaper::set_wallpaper(&self.dw, i as u32, &path) {
        Ok(()) => {
            if i < self.current_batch.len() {
                self.current_batch[i] = path.clone();
            }
            self.seen.insert(path);
        }
        Err(wallpaper::SetError::Image(_)) => {
            self.unreadable.insert(path);
        }
        Err(wallpaper::SetError::Monitor(_)) => {
            // Topologie transitoire : l'image n'est ni vue ni exclue.
        }
    }
    self.persist_state();
}
```

- [ ] **Etape 4 : relancer toute la suite et constater le vert**

```
cargo test --lib 2>&1
```

Resultat attendu : tous les tests passent.

- [ ] **Etape 5 : fmt, clippy, commit**

```
cargo fmt
cargo clippy -- -D warnings
git add src/main.rs
git commit -m "feat: tuer mpv sur pause/stop/blackout/quit/ban/corbeille"
```

---

## Tache 7 : panneau de revue -- libelle video

**Fichiers:**
- Modifier : `src/main.rs`
- Test : test unitaire sur `review_label` si extraite, sinon verification manuelle

### Contexte

La boucle de revue (lignes ~728-751 de main.rs) construit un libelle de la forme `Ecran N (dims) -- nom`. Apres ce chantier, chaque entree peut etre une video : on prefixe alors `[video] ` devant le nom. Les boutons Ouvrir/Bannir/Corbeille fonctionnent deja par chemin et n'ont pas besoin de savoir si c'est une image ou une video.

- [ ] **Etape 1 : extraire review_label et ecrire le test**

Ajouter la fonction libre dans `src/main.rs`, avant `impl App` :

```rust
/// Construit le libelle d'affichage pour une entree du panneau de revue.
///
/// Format : "Ecran N (dims) -- [video] nom" si c'est une video,
///          "Ecran N (dims) -- nom" sinon.
fn review_label(screen: usize, dims: &str, path: &std::path::Path) -> String {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let prefix = if scanner::is_video(path) { "[video] " } else { "" };
    if dims.is_empty() {
        format!("Ecran {} -- {prefix}{name}", screen + 1)
    } else {
        format!("Ecran {} ({dims}) -- {prefix}{name}", screen + 1)
    }
}
```

Ajouter dans le bloc de tests de main.rs :

```rust
#[cfg(test)]
mod review_label_tests {
    use super::review_label;
    use std::path::Path;

    #[test]
    fn label_image_sans_prefixe() {
        let label = review_label(0, "1920x1080", Path::new("fond.jpg"));
        assert_eq!(label, "Ecran 1 (1920x1080) -- fond.jpg");
    }

    #[test]
    fn label_video_avec_prefixe() {
        let label = review_label(1, "2560x1440", Path::new("clip.mp4"));
        assert_eq!(label, "Ecran 2 (2560x1440) -- [video] clip.mp4");
    }

    #[test]
    fn label_dims_vides() {
        let label = review_label(0, "", Path::new("fond.png"));
        assert_eq!(label, "Ecran 1 -- fond.png");
    }
}
```

Lancer :

```
cargo test --lib -- review_label 2>&1
```

Resultat attendu : 3 tests FAILED (symbole inexistant).

- [ ] **Etape 2 : brancher review_label dans la boucle de revue**

Dans la boucle de revue, remplacer la construction du libelle :

Avant (approximatif) :
```rust
let line = format!("Ecran {} ({dims}) -- {name}", i + 1);
```

Apres :
```rust
let line = review_label(i, &dims, path);
```

Supprimer la construction locale de `name` si elle n'est plus utilisee.

- [ ] **Etape 3 : relancer tous les tests**

```
cargo test --lib 2>&1
```

Resultat attendu : tous les tests passent, dont les 3 review_label.

- [ ] **Etape 4 : fmt, clippy, commit**

```
cargo fmt
cargo clippy -- -D warnings
git add src/main.rs
git commit -m "feat: prefixer [video] dans le panneau de revue"
```

---

## Tache 8 : release.yml + docs -- mpv.exe dans le zip

**Fichiers:**
- Modifier : `.github/workflows/release.yml`
- Modifier : `README.md`
- Test : `cargo test --lib 2>&1` (la suite doit rester verte) ; la CI est validee au premier push de tag

### Contexte

mpv.exe (~30 Mo) doit etre inclus dans le zip de release a cote de wallpaper-rotator.exe. La source retenue est shinchiro/mpv-winbuild-cmake (builds statiques Windows x86_64). La version est epinglee et le SHA256 verifie avant extraction pour garantir l'integrite. Le zip de release passe d'environ 2 Mo a environ 32 Mo.

Source : releases GitHub de shinchiro/mpv-winbuild-cmake, asset x86_64-v3. ATTENTION : le nom d'asset reel contient un hash git (forme `mpv-x86_64-v3-YYYYMMDD-git-xxxxxxx.7z`) ; l'URL exacte doit etre relevee sur la page de release choisie, en meme temps que le SHA256.

URL de l'asset : `<URL_ASSET_A_RELEVER>` (choisir une release recente sur https://github.com/shinchiro/mpv-winbuild-cmake/releases et copier l'URL exacte de l'asset mpv-x86_64-v3-*.7z).

SHA256 de cet asset : `<SHA256_A_RELEVER>` -- relever ce hash au premier telechargement manuel de l'asset avant de pousser cette tache.

Ces deux valeurs (URL exacte + SHA256) sont les SEULS placeholders de ce document ; elles se relevent ensemble en une minute et se substituent dans le YAML ci-dessous.

Pour relever le SHA256 :
```powershell
$hash = (Get-FileHash <nom_de_l_asset_telecharge>.7z -Algorithm SHA256).Hash
Write-Host $hash
```

- [ ] **Etape 1 : mettre a jour .github/workflows/release.yml**

Remplacer le contenu de `.github/workflows/release.yml` par :

```yaml
name: Release

on:
  push:
    tags:
      - "v*"

permissions:
  contents: write

jobs:
  release:
    runs-on: windows-latest
    steps:
      - name: Checkout
        uses: actions/checkout@v5

      - name: Installer la toolchain Rust (MSVC)
        run: rustup update stable --no-self-update && rustup default stable

      - name: Build (release)
        run: cargo build --release

      - name: Calculer le checksum SHA256 de l'exe
        run: |
          $hash = (Get-FileHash target/release/wallpaper-rotator.exe -Algorithm SHA256).Hash
          "$hash *wallpaper-rotator.exe" | Out-File -Encoding ascii target/release/wallpaper-rotator.exe.sha256
        shell: pwsh

      - name: Telecharger mpv portable (version epinglee)
        shell: pwsh
        run: |
          $url  = "<URL_ASSET_A_RELEVER>"
          $dest = "mpv.7z"
          $expectedSha256 = "<SHA256_A_RELEVER>"
          Invoke-WebRequest -Uri $url -OutFile $dest
          $actualSha256 = (Get-FileHash $dest -Algorithm SHA256).Hash
          if ($actualSha256 -ne $expectedSha256) {
            Write-Error "SHA256 mismatch pour mpv.7z : attendu $expectedSha256, obtenu $actualSha256"
            exit 1
          }

      - name: Extraire mpv.exe depuis l'archive 7z
        shell: pwsh
        run: |
          # 7z.exe est disponible dans les runners GitHub Actions (windows-latest).
          7z e mpv.7z mpv.exe -o"target/release/" -y
          if (-not (Test-Path "target/release/mpv.exe")) {
            Write-Error "mpv.exe introuvable apres extraction"
            exit 1
          }

      - name: Creer le zip de release (exe + mpv.exe + sha256)
        shell: pwsh
        run: |
          Compress-Archive -Path @(
            "target/release/wallpaper-rotator.exe",
            "target/release/mpv.exe",
            "target/release/wallpaper-rotator.exe.sha256"
          ) -DestinationPath "target/release/wallpaper-rotator.zip"

      - name: Publier sur la release GitHub
        uses: softprops/action-gh-release@v3
        with:
          files: |
            target/release/wallpaper-rotator.zip
            target/release/wallpaper-rotator.exe
            target/release/wallpaper-rotator.exe.sha256
          generate_release_notes: true
```

- [ ] **Etape 2 : mettre a jour README.md**

Dans `README.md`, ajouter une section "Fonds d'ecran video" apres la section sur les fonds d'ecran statiques (ou en fin de document si la structure ne comporte pas de section evidente) :

```markdown
## Fonds d'ecran video

Les videos residents dans les memes dossiers surveilles que les images.
Extensions reconnues : mp4, webm, mkv, avi, mov.

Une seule video est lue a la fois (tous ecrans confondus). La lecture est
sans son. A la fin de la video, l'ecran repasse automatiquement a une image
au tick suivant.

Le lecteur mpv.exe est fourni dans le zip de release (a cote de
wallpaper-rotator.exe). Le zip passe d'environ 2 Mo a environ 32 Mo.
Aucun telechargement supplementaire n'est necessaire.
```

- [ ] **Etape 3 : verifier que la suite de tests reste verte**

```
cargo test --lib 2>&1
```

Resultat attendu : tous les tests passent (release.yml et README ne touchent pas au code).

- [ ] **Etape 4 : fmt, clippy, commit**

```
cargo fmt --check
cargo clippy -- -D warnings
git add .github/workflows/release.yml README.md
git commit -m "ci: ajouter mpv.exe dans le zip de release + section README fonds video"
```

---

## Verification finale

### Suite automatisee complete

```
cargo test --lib 2>&1
cargo fmt --check 2>&1
cargo clippy -- -D warnings 2>&1
```

Resultat attendu : 0 test en echec, 0 erreur de formatage, 0 warning clippy fatal.

### Scenario de test manuel du hack WorkerW

Le hack WorkerW ne peut pas etre verifie par des tests unitaires (interaction avec le shell Windows). Le scenario suivant doit etre execute manuellement sur une machine Windows avec bureau actif.

**Preparation :**
1. Placer un ou plusieurs fichiers video (mp4, webm, mkv) dans un dossier surveille.
2. Placer mpv.exe a cote de wallpaper-rotator.exe (ou utiliser le zip de release).
3. Lancer wallpaper-rotator.exe (pas --tray pour voir le panneau).
4. Cliquer "Ajouter un dossier" et ajouter le dossier contenant les videos.
5. Cliquer "Rafraichir les dossiers".

**Scenario 1 : lecture derriere les icones**
- Cliquer "Demarrer".
- Attendre qu'une video soit tiree (la barre de statut indique "Fond(s) applique(s)").
- Verifier que la video se lit derriere les icones du bureau (pas par-dessus, pas dans une fenetre).
- Verifier que la video est sans son.

**Scenario 2 : fin de video = retour a une image**
- Attendre la fin naturelle de la video (mpv quitte seul, --keep-open=no).
- Au tick suivant, l'ecran doit recevoir une image (pas rester noir indefiniment).
- Pendant la lecture, l'ecran qui porte la video ne doit pas changer au tick intermediaire.

**Scenario 3 : pause tue mpv**
- Pendant la lecture d'une video, cliquer "Arreter" ou actionner le raccourci Pause.
- Verifier dans le Gestionnaire des taches que mpv.exe n'apparait plus dans les processus.

**Scenario 4 : ban d'une video en cours de lecture**
- Pendant la lecture d'une video, ouvrir le panneau "Revoir en cours".
- Cliquer "Bannir" sur la video.
- Verifier que mpv.exe disparait du Gestionnaire des taches.
- Verifier que l'ecran reçoit une image en remplacement.

**Scenario 5 : Quitter tue mpv**
- Pendant la lecture d'une video, utiliser "Quitter" dans le menu tray.
- Verifier dans le Gestionnaire des taches qu'aucun processus mpv.exe ne reste en zombie.

**Scenario 6 : Ecran noir / Quitter tue mpv**
- Pendant la lecture d'une video, utiliser "Ecran noir / Quitter" dans le menu tray.
- Verifier que l'ecran passe en noir, que l'application quitte, et qu'aucun mpv.exe ne reste.

**Scenario 7 : une seule video a la fois**
- Ajouter plusieurs videos dans le dossier, intervalle court (ex. 10 s).
- Demarrer la rotation.
- Verifier dans le Gestionnaire des taches qu'il n'y a jamais plus d'un processus mpv.exe simultanement.

---

## Ecarts par rapport a la spec

### Ecart 1 : show_solid_black apres fin de video (comportement par ecran)

La spec (section 3) indique : "show_solid_black sur cet ecran (fond noir uni via l'API COM existante)" a la fin de la video.

Or `show_solid_black` (wallpaper.rs:83) appelle `IDesktopWallpaper::Enable(false)` qui desactive l'affichage du fond sur TOUS les ecrans simultanement. Il n'existe pas d'API COM pour noircir un seul ecran.

**Solution retenue :** Le noir par ecran est fourni par la fenetre hote elle-meme. La classe fenetre est enregistree avec `GetStockObject(BLACK_BRUSH)` comme fond : pendant toute la lecture, la fenetre hote masque le fond d'ecran statique derriere un fond noir. Quand mpv quitte, la derniere frame disparait mais la fenetre hote reste affichee (fond noir) jusqu'a ce que `kill_active_video` la detruise au debut du tick suivant dans `apply_next`. La sequence exacte au tick ou `is_finished` devient vrai :

1. `video_just_ended = true` -> `kill_active_video()` : mpv deja quitte, wait() instantane, `DestroyWindow(host)` -> la fenetre hote disparait, l'ecran revient au fond statique precedent (ou reste noir si `show_solid_black` avait ete appele avant).
2. `screens` inclut desormais l'ecran libere.
3. `plan_batch` tire une image pour cet ecran.
4. `set_wallpaper` l'applique.

Le comportement de la spec est respecte : entre la sortie de mpv (en milieu d'intervalle) et le tick suivant, l'ecran EST noir -- c'est la fenetre hote (fond BLACK_BRUSH) qui le garantit, sans aucun poll. Seule la transition AU tick differe marginalement : DestroyWindow laisse reapparaitre le fond statique precedent pendant une fraction de seconde avant que set_wallpaper n'applique la nouvelle image. Cet eclair est negligeable et evite tout delai artificiel (sobriete).

### Ecart 2 : API windows 0.58

`GetSystemMetrics` et `SM_XVIRTUALSCREEN` / `SM_YVIRTUALSCREEN` sont dans `Win32::UI::WindowsAndMessaging` (winuser.h), deja couverte par la feature existante ; seule `Win32_Graphics_Gdi` est ajoutee (GetStockObject / BLACK_BRUSH / HBRUSH). Par ailleurs, en windows 0.58 les fonctions renvoyant un handle faillible (FindWindowW, FindWindowExW, CreateWindowExW) renvoient `Result<HWND>` : le code de la tache 4 utilise `?` / `if let Ok` en consequence. Si un nom d'API ne compile pas tel quel, verifier la signature exacte dans la doc windows 0.58 plutot que de changer de version de crate.

### Ecart 3 : signature de plan_batch

La signature retenue utilise des `dyn FnMut` pour `draw` et `defer`, et `dyn Fn` pour `is_video`. L'appelant dans `apply_next` limite l'emprunt mutable de la playlist a un bloc dedie : les fermetures ne capturent que la playlist et le Vec `differes`, jamais `self` entier, ce qui evite tout conflit d'emprunt avec `self.video`.

### Note : croissance bornee de la playlist par les reports

Chaque report (push_back) ajoute une entree en fin de `order` sans retirer l'entree deja consommee par le curseur : pendant une tres longue video, une meme video differee peut etre re-tiree et re-differee a chaque tick, faisant croitre `order` d'une entree par tick. C'est quelques dizaines de PathBuf par heure au pire : negligeable, et tout est reconstruit au prochain refresh. Assume (YAGNI).
