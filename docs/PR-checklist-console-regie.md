# PR checklist — `feat/console-regie`

Branche : `feat/console-regie` · Verdict Grok : fusion possible après corrections ciblées.

---

## 1. Checklist de pré-merge

### 1.1 COM multi-écran : ne pas invalider `GetWallpaper` au resize/bascule UI

**Comportement actuel** : `action_basculer_vue` et `mise_en_page::executer` redimensionnent la fenêtre sans relire `monitor_count`, et un décalage de topologie peut laisser `current_batch` désaligné avec le COM réel.

**Comportement attendu** : bascule compact ↔ étendu et auto-resize ne touchent jamais `set_wallpaper` / `get_wallpaper` ; seul `monitor_count` et les vecteurs par écran sont resynchronisés.

**Correctif proposé** : dans `main.rs::action_basculer_vue`, appeler `wallpaper::monitor_count` et `resize` des batches (`current_batch`, `previous_batch`, `historique`) avant de poser `wants_tray_anchor`. Vérifier que `mise_en_page::executer` n'appelle aucune API `wallpaper::*`.

**Test manuel** : 3 écrans actifs, rotation en cours → basculer compact/étendu 10× → confirmer via menu tray « Fond actuel » que les chemins par écran sont inchangés.

---

### 1.2 Hotkeys : `request_repaint` uniquement si action enfilée

**Comportement actuel** : `dispatcher_raccourcis` draine `hotkeys::poll()` à chaque frame ; certaines actions (ex. `ToggleWindow` → `show_from_tray`) déclenchent une séquence d'ancrage tray qui appelle `ctx.request_repaint()` en boucle, même quand `poll()` est vide.

**Comportement attendu** : un repaint supplémentaire n'est demandé que lorsqu'au moins une `HotkeyAction` a été consommée ; l'ancrage tray continue de gérer ses propres repaints en interne.

**Correctif proposé** : dans `app_update/tray.rs::dispatcher_raccourcis`, ne traiter et ne demander `ctx.request_repaint()` que si `actions` est non vide. Ne pas ajouter de `request_repaint` dans `handle_hotkey` (`main.rs`) — laisser `mise_en_page` piloter l'ancrage.

**Test manuel** : idle 30 s sans touche → observer CPU/frame stable ; puis `Super+Shift+W` (toggle fenêtre) → une seule séquence d'ancrage, pas de rafale de repaints après stabilisation.

---

### 1.3 Persistance : démarrage déterministe vs restauration du compact

**Comportement actuel** : `config.compact` est persisté à chaque bascule (`action_basculer_vue`), mais `App::new` écrase avec `config.compact_au_demarrage()` (= `!start_expanded`) — le compact de la session précédente est ignoré au redémarrage.

**Comportement attendu** : au lancement, mode déterministe piloté par `start_expanded` ; en session, `compact` reflète la dernière bascule utilisateur.

**Correctif proposé** : **trancher pour le démarrage déterministe** (comportement actuel, testé par `compact_au_demarrage_suit_start_expanded`). Documenter dans `config.rs` que `compact` JSON est un miroir de session, pas une préférence de boot. Ne pas restaurer le compact post-crash sauf si `start_expanded = false`.

**Test manuel** : fermer en vue étendue → redémarrer → doit ouvrir en compact (sauf `start_expanded` coché) ; tuer le processus en compact → redémarrer → même règle, pas de surprise.

---

### 1.4 Vidéo : SHA256 mpv non-bloquant + tolérance z-order

**Comportement actuel** : `apply_media_on` (`app_media/pose.rs`) lance le SHA256 mpv en thread au premier lancement vidéo (non-bloquant) ; le hook `workerw::raise_host` re-pose l'hôte WorkerW avec garde anti-boucle.

**Comportement attendu** : la vidéo démarre immédiatement ; 1–2 frames de z-order transitoire acceptées sans re-création d'hôte ni second spawn mpv.

**Correctif proposé** : conserver le thread SHA256 existant (`mpv_integrite::calculer_sha256`). S'assurer qu'aucun retry synchrone sur z-order n'est ajouté dans `pose.rs` — le hook WinEvent suffit. Afficher l'alerte intégrité uniquement en Paramètres (`EtatIntegriteMpv::NonConforme`).

**Test manuel** : écran 2 en vidéo, écran 1 en image → lancer rotation → pas de flash prolongé ni double spawn mpv visible ; vérifier log `integrite mpv.exe: conforme` en arrière-plan.

---

### 1.5 Performance : cacher `apply_style` derrière un cache de palette

**Comportement actuel** : `executer_apres_hwnd` (`app_update/mod.rs`) appelle `Palette::depuis_config` + `ds::apply_style` à **chaque frame** (~60×/s).

**Comportement attendu** : `apply_style` n'est invoqué que si thème, variante sombre, palette perso ou résolution Auto→clair/sombre change.

**Correctif proposé** : ajouter `cached_palette: Option<Palette>` dans `InterfaceState` ; comparer avant d'appeler `apply_style`. Invalider le cache quand `config.theme`, `sombre_variante`, `palette_perso` ou le thème système résolu change.

**Test manuel** : profiler idle 60 s en compact → `apply_style` appelé 0 fois après stabilisation ; changer le thème → 1 seul appel.

---

## 2. Correctifs de code (snippets Rust)

### 2.1 COM multi-écran

```rust
// main.rs — action_basculer_vue
pub(crate) fn action_basculer_vue(&mut self, compact: bool) {
    if let Ok(n) = wallpaper::monitor_count(&self.media.dw) {
        let n = n as usize;
        if n != self.media.monitor_count as usize {
            self.media.monitor_count = n as u32;
            self.media.current_batch.resize(n, std::path::PathBuf::new());
            self.media.previous_batch.resize(n, std::path::PathBuf::new());
            self.historique_state.historique.resize(n, Vec::new());
        }
    }
    self.config.compact = compact;
    self.persist();
    self.interface.last_auto_size = None;
    self.interface.wants_tray_anchor = true;
}
```

### 2.2 Hotkeys

```rust
// app_update/tray.rs — dispatcher_raccourcis
pub(in crate::app_update) fn dispatcher_raccourcis(app: &mut App, ctx: &egui::Context) {
    let actions: Vec<hotkeys::HotkeyAction> = app
        .interface
        .hotkeys
        .as_ref()
        .map(|m| m.poll())
        .unwrap_or_default();
    if actions.is_empty() {
        return;
    }
    for action in actions {
        app.handle_hotkey(action, ctx);
    }
    ctx.request_repaint();
}
```

### 2.3 Persistance

```rust
// config.rs — documenter le contrat (pas de changement de logique)
/// `compact` persiste l'état de session ; au boot, seul `start_expanded`
/// décide via `compact_au_demarrage()`. Ne pas restaurer le compact post-crash.
pub fn compact_au_demarrage(&self) -> bool {
    !self.start_expanded
}
```

### 2.4 Vidéo

```rust
// app_media/pose.rs — intégrité mpv (déjà en place, ne pas bloquer)
if !self.media.integrite_mpv_lancee {
    self.media.integrite_mpv_lancee = true;
    let partage = self.media.integrite_mpv.clone();
    let chemin_mpv = mpv_exe.clone();
    std::thread::spawn(move || {
        let calcule = mpv_integrite::calculer_sha256(&chemin_mpv);
        let etat = mpv_integrite::evaluer(
            mpv_integrite::empreinte_attendue(),
            calcule.as_deref(),
        );
        if let Ok(mut guard) = partage.lock() {
            *guard = Some((etat, calcule));
        }
    });
}
// Pas de retry synchrone z-order : workerw::raise_host + hook WinEvent suffisent.
let spawn_res = video::VideoSession::spawn(&mpv_exe, chemin, host, ecran, duree);
```

### 2.5 Performance

```rust
// app_update/mod.rs — executer_apres_hwnd
let sys_dark = ctx.theme() == egui::Theme::Dark;
let pal = crate::ds::Palette::depuis_config(&app.config, sys_dark);
if app.interface.cached_palette != Some(pal) {
    app.interface.cached_palette = Some(pal);
    crate::ds::apply_style(ctx, pal);
}
```

```rust
// app_interface.rs — InterfaceState
pub(crate) cached_palette: Option<crate::ds::Palette>,
```

---

## 3. Plan de smoke test release

- Bump version dans `Cargo.toml` (ex. `0.15.1` → `0.16.0`) et section `[Non publié]` → nouvelle entrée dans `CHANGELOG.md`.
- Build release : `cargo build --release --locked`.
- Zip local : `vitral.exe` + `mpv.exe` + `vitral.exe.sha256` + `mpv.exe.sha256` (cf. `.github/workflows/release.yml`).
- Test hardware 3 écrans :
  - Mix image (écran 1) + vidéo (écran 2) + image (écran 3).
  - Bascule compact ↔ étendu, ouverture depuis tray, Paramètres depuis compact.
  - Hotkeys : Next, Previous, Pause, ToggleWindow.
  - Kill process (`taskkill /F`) → redémarrer → vérifier démarrage déterministe.
  - Tray : Démarrer/Arrêter, Écran noir, Quitter.
- Tag `vX.Y.Z` → push → vérifier workflow Release GitHub.
- Publier notes release (console régie, intégrité mpv, checksums).

---

## 4. Traduction ES manquante

**Correction immédiate** :

```rust
// src/i18n/es.rs
TrKey::FiltreTout => "TODOS",
```

**Relecture rapide des clés régie** (`src/i18n/mod.rs` L280–354) dans `es.rs` :

| Clé | Statut ES |
|-----|-----------|
| `HabillageGraphite`, `HabillageArdoise` | OK |
| `TitreFavorisListe`, `LabelAucunFavori` | OK |
| `BtnEcranNoir`, `LabelNoir` | OK |
| `LabelEnLecture`, `LabelEnPause`, `LabelArrete` | OK |
| `LabelVid`, `LabelImg`, `LabelDossiers` | OK |
| `FiltreTout` | **TODO → TODOS** |
| `FiltreFavoris`, `FiltreBannis` | OK (majuscules cohérentes avec FR) |
| `ColHeure`, `ColEcr`, `ColFichier`, `ColType`, `ColVue`, `ColActions` | OK |
| `Compacte`, `Etendue` | OK |
| `FiltreVid`, `FiltreImg` | OK |
| `BtnVueCompacte`, `BtnVueEtendue`, `ChkDemarrerVueEtendue` | OK |

---

## 5. Spécification écran compact

**Contexte** : à l'ouverture depuis le tray ou après bascule vers compact, où ancrer la fenêtre ?

**Option A — Suivre le tray** : `work_area_rect_tray()` (`window.rs`) → écran de la barre des taches / zone de notification (`Shell_TrayWnd`).

**Option B — Écran fixe** : primaire (`work_area_rect()`) ou dernier écran actif mémorisé.

**État actuel du code** :

- Ouverture tray / bascule compact → `wants_tray_anchor` → **Option A** (`work_area_rect_tray`).
- Auto-resize en session (fenêtre déjà déplacée) → **écran du centre de la fenêtre** (`work_area_rect_pour_point` dans `mise_en_page.rs`).

**Recommandation** : **Option A pour l'ouverture compacte depuis le tray** (cohérence clic utilisateur ↔ position fenêtre). Conserver `work_area_rect_pour_point` pour les resize ultérieurs quand l'utilisateur a déplacé la fenêtre sur un autre écran — évite de la ramener au primaire.

**Règle** :

1. `show_from_tray` / `action_basculer_vue(compact: true)` → ancrage tray (Option A).
2. Resize mid-session → écran de la fenêtre (hybride, pas Option B stricte).
3. Pas de persistance d'écran cible en JSON (hors scope).
