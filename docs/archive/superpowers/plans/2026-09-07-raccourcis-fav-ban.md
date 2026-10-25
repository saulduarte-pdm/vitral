# Raccourcis globaux Favori et Bannir — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Statut :** livré, recette OK 2026-09-08 (défauts Win+Maj+G / X ; F et A pris par Windows).

**Goal:** Deux raccourcis globaux (Win+Maj+G / X par défaut) favorisent ou bannissent le fond de l’écran sous le curseur, fenêtre masquée comprise, même toggle que le tray.

**Architecture:** Fil fin. Helper pur `index_ecran_contenant` sur les `RECT` `IDesktopWallpaper` (pas GDI). `handle_hotkey` résout l’index puis appelle `basculer_favori_ecran` / `basculer_ban_ecran` déjà là. `#[serde(default)]` sur `Hotkeys` pose G/X si la config ancienne n’a pas les champs.

**Tech Stack:** Rust, `cargo test --locked --lib`, Windows 11, crate `windows` 0.58 (`Win32_UI_WindowsAndMessaging` déjà activé), `global-hotkey` 0.6.

**Spec:** `docs/specs/2026-09-07-raccourcis-fav-ban.md`

**Branche:** `feat/raccourcis-fav-ban` depuis `origin/main`. Ne pas coder sur `main`.

Hors périmètre : tous les écrans / M1, `MonitorFromPoint`, changer `basculer_*_ecran`, timer / flash favori, Win+Maj+B, refactor `impl App`.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| `src/wallpaper.rs` | `index_ecran_contenant`, `curseur_physique`, tests hit-test |
| `src/config.rs` | Champs `favorite` / `ban`, Default, fixture, tests migration / parse |
| `src/hotkeys.rs` | `HotkeyAction::{Favorite, Ban}`, tuples dans `apply` |
| `src/main.rs` | `ecran_sous_curseur`, bras `Favorite` / `Ban` dans `handle_hotkey` |
| `src/app_update/fenetre.rs` | Capture → `hotkeys.favorite` / `hotkeys.ban` |
| `src/ui_parametres/raccourcis.rs` | Table 6 → 8 |
| `src/i18n/mod.rs` + `fr.rs` `en.rs` `es.rs` `pt.rs` `hi.rs` `zh.rs` | `TrKey::ActionFavori` |
| `docs/UI.md` | Tableau raccourcis + puits |

Ne pas modifier : `src/app_media/actions.rs`, `src/app_update/tray.rs` (`dispatcher_raccourcis` délègue déjà), `src/app_update/minuterie.rs`.

Working tree : beaucoup de docs hors sujet (DPI, amorce, autres fiches). Ne les **pas** stager. Spec / design / plan / fiche de **ce** chantier peuvent suivre.

---

### Task 1: Branche + hit-test

**Files:**
- Modify: `src/wallpaper.rs`
- Test: `src/wallpaper.rs` (`mod tests_index_ecran_contenant`)

- [ ] **Step 1: Branche depuis `origin/main`**

```powershell
git fetch origin
git switch main
git pull origin main
git switch -c feat/raccourcis-fav-ban
```

Confirmer : `git branch --show-current` → `feat/raccourcis-fav-ban`.

Les untracked `docs/specs/2026-09-07-raccourcis-fav-ban.md`, `docs/archive/superpowers/specs/2026-09-07-raccourcis-fav-ban-design.md`, `docs/archive/superpowers/plans/2026-09-07-raccourcis-fav-ban.md`, `docs/archive/BACKLOG-RACCOURCIS-FAV-BAN.md` suivent le checkout. Ne pas `git add` le reste du working tree.

- [ ] **Step 2: Test hit-test (RED — ne compile pas)**

À la fin de `src/wallpaper.rs`, après `tests_meme_chemin` :

```rust
/// Premier rectangle Win32 qui contient `(x, y)`.
/// Contient ssi `left <= x < right` et `top <= y < bottom`.
pub(crate) fn index_ecran_contenant(rects: &[RECT], x: i32, y: i32) -> Option<usize> {
    rects
        .iter()
        .position(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
}

#[cfg(test)]
mod tests_index_ecran_contenant {
    use super::index_ecran_contenant;
    use windows::Win32::Foundation::RECT;

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn point_dans_m0() {
        let rects = [r(0, 0, 1920, 1080)];
        assert_eq!(index_ecran_contenant(&rects, 10, 10), Some(0));
    }

    #[test]
    fn point_dans_m1_bi_ecran() {
        let rects = [r(0, 0, 1920, 1080), r(1920, 0, 3840, 1080)];
        assert_eq!(index_ecran_contenant(&rects, 2000, 100), Some(1));
    }

    #[test]
    fn trou_entre_deux_rects() {
        let rects = [r(0, 0, 1920, 1080), r(2000, 0, 3840, 1080)];
        assert_eq!(index_ecran_contenant(&rects, 1960, 100), None);
    }

    #[test]
    fn bord_droit_exclus() {
        let rects = [r(0, 0, 1920, 1080), r(1920, 0, 3840, 1080)];
        assert_eq!(index_ecran_contenant(&rects, 1920, 100), Some(1));
    }
}
```

Si tu colles `index_ecran_contenant` **avec** les tests dès le Step 2, le test est déjà vert : d’abord coller **uniquement** le `mod tests_…` (la fonction n’existe pas) pour le RED, puis la fonction au Step 4. Ne pas livrer les tests sans la fonction.

- [ ] **Step 3: Lancer, constater l’échec**

```powershell
cargo test --locked --lib tests_index_ecran_contenant -- --nocapture
```

Attendu : erreur de compilation `cannot find function index_ecran_contenant` (ou tests absents si tu as tout collé — alors passe au Step 4).

- [ ] **Step 4: Fonction minimale**

Placer `index_ecran_contenant` **avant** `#[cfg(test)] mod tests_meme_chemin` (pas à l’intérieur d’un test). Signature et corps : exactement le snippet du Step 2.

- [ ] **Step 5: Tests verts**

```powershell
cargo test --locked --lib tests_index_ecran_contenant
```

Attendu : 4 passed.

- [ ] **Step 6: Commit**

```powershell
git add src/wallpaper.rs
git commit -m "feat: hit-test curseur sur les rectangles IDesktopWallpaper"
```

---

### Task 2: Champs `Hotkeys`

**Files:**
- Modify: `src/config.rs`

- [ ] **Step 1: Étendre les tests existants (RED)**

Dans `hotkeys_defaut_non_vides`, après `assert!(!h.window.is_empty());` :

```rust
        assert!(!h.favorite.is_empty());
        assert!(!h.ban.is_empty());
```

Dans `hotkeys_anciens_sans_previous_ni_window_migrent_vers_defaut`, après les asserts `previous` / `window` :

```rust
        assert_eq!(loaded.hotkeys.favorite, Hotkeys::default().favorite);
        assert_eq!(loaded.hotkeys.ban, Hotkeys::default().ban);
```

Dans `hotkeys_defaut_parsent`, le tableau `for s in [` :

```rust
        for s in [
            &h.review_current,
            &h.review_previous,
            &h.next,
            &h.previous,
            &h.pause,
            &h.window,
            &h.favorite,
            &h.ban,
        ] {
```

- [ ] **Step 2: Lancer, constater l’échec**

```powershell
cargo test --locked --lib hotkeys_defaut_non_vides
```

Attendu : `no field favorite on type Hotkeys`.

- [ ] **Step 3: Champs + Default + fixture**

Dans `struct Hotkeys`, après `window` :

```rust
    /// Raccourci pour basculer le favori de l'écran sous le curseur.
    pub favorite: String,
    /// Raccourci pour bannir / débannir l'écran sous le curseur.
    pub ban: String,
```

Dans `impl Default`, après `window: "super+shift+KeyW".into(),` :

```rust
            favorite: "super+shift+KeyF".into(),
            ban: "super+shift+KeyX".into(),
```

Fixture littérale ~L428 (seul `Hotkeys {` hors Default) : après `window` :

```rust
                favorite: "super+shift+KeyF".into(),
                ban: "super+shift+KeyX".into(),
```

Ne pas changer les autres valeurs de cette fixture.

- [ ] **Step 4: Tests verts**

```powershell
cargo test --locked --lib hotkeys_defaut_non_vides hotkeys_anciens_sans_previous_ni_window_migrent_vers_defaut hotkeys_defaut_parsent config_sans_hotkeys_migre_vers_defaut
```

Attendu : 4 passed. `config_sans_hotkeys_migre_vers_defaut` compare `Hotkeys::default()` entier — il passe dès que Default est complet.

- [ ] **Step 5: Commit**

```powershell
git add src/config.rs
git commit -m "feat: champs hotkeys favorite et ban (Win+Maj+F / X)"
```

---

### Task 3: i18n `ActionFavori`

**Files:**
- Modify: `src/i18n/mod.rs`
- Modify: `src/i18n/fr.rs`, `en.rs`, `es.rs`, `pt.rs`, `hi.rs`, `zh.rs`

- [ ] **Step 1: Variante + ALL**

Dans `enum TrKey`, juste après `ActionAfficherMasquerFenetre` :

```rust
    ActionFavori,
```

Dans `TrKey::ALL`, juste après `TrKey::ActionAfficherMasquerFenetre,` :

```rust
        TrKey::ActionFavori,
```

- [ ] **Step 2: Six match arms**

Après le bras `ActionAfficherMasquerFenetre` de chaque fichier :

| Fichier | Bras |
|---|---|
| `fr.rs` | `TrKey::ActionFavori => "Favori",` |
| `en.rs` | `TrKey::ActionFavori => "Favorite",` |
| `es.rs` | `TrKey::ActionFavori => "Favorito",` |
| `pt.rs` | `TrKey::ActionFavori => "Favorito",` |
| `hi.rs` | `TrKey::ActionFavori => "पसंदीदा",` |
| `zh.rs` | `TrKey::ActionFavori => "收藏",` |

Ban : **réutiliser** `TrKey::BtnBannir`. Pas de nouvelle clé Bannir.

- [ ] **Step 3: Test exhaustivité**

```powershell
cargo test --locked --lib aucune_traduction_vide
```

Attendu : passed. Si non-exhaustive match : ajouter le bras oublié.

- [ ] **Step 4: Commit**

```powershell
git add src/i18n/mod.rs src/i18n/fr.rs src/i18n/en.rs src/i18n/es.rs src/i18n/pt.rs src/i18n/hi.rs src/i18n/zh.rs
git commit -m "i18n: libellé ActionFavori (6 langues)"
```

---

### Task 4: Câblage hotkey → `basculer_*`

Les matches sur `HotkeyAction` sont exhaustifs (`handle_hotkey`, `fenetre.rs`). Ajouter les deux variantes **et** tous les bras dans le même commit, sinon ça ne compile pas.

**Files:**
- Modify: `src/hotkeys.rs`
- Modify: `src/wallpaper.rs` (`curseur_physique`)
- Modify: `src/main.rs`
- Modify: `src/app_update/fenetre.rs`
- Modify: `src/ui_parametres/raccourcis.rs`

- [ ] **Step 1: Variantes + `apply`**

Dans `enum HotkeyAction`, après `ToggleWindow` :

```rust
    /// Bascule le favori du fond sous le curseur.
    Favorite,
    /// Bannit ou débannit le fond sous le curseur.
    Ban,
```

Dans `apply`, le tableau :

```rust
        for (action, combo) in [
            (HotkeyAction::ReviewCurrent, &hk.review_current),
            (HotkeyAction::ReviewPrevious, &hk.review_previous),
            (HotkeyAction::Next, &hk.next),
            (HotkeyAction::Previous, &hk.previous),
            (HotkeyAction::Pause, &hk.pause),
            (HotkeyAction::ToggleWindow, &hk.window),
            (HotkeyAction::Favorite, &hk.favorite),
            (HotkeyAction::Ban, &hk.ban),
        ] {
```

- [ ] **Step 2: `curseur_physique`**

Dans `src/wallpaper.rs`, imports : `POINT` à côté de `RECT` ; `GetCursorPos` via un `use` local dans la fonction (comme `window.rs`).

Après `index_ecran_contenant` :

```rust
/// Position physique du curseur (`GetCursorPos`), ou `None` si l'API échoue.
pub(crate) fn curseur_physique() -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT::default();
    unsafe { GetCursorPos(&mut pt) }.ok()?;
    Some((pt.x, pt.y))
}
```

Si `GetCursorPos` renvoie `BOOL` (pas `Result`) : `unsafe { GetCursorPos(&mut pt) }.as_bool().then_some((pt.x, pt.y))` — ajuster pour compiler, ne pas changer la sémantique.

- [ ] **Step 3: `ecran_sous_curseur` + `handle_hotkey`**

Dans `impl App` de `src/main.rs`, **juste avant** `handle_hotkey` :

```rust
    /// Index IDesktopWallpaper de l'écran qui contient le curseur, s'il est
    /// utilisable. `None` si l'API curseur échoue, si le point n'est dans
    /// aucun rectangle, ou si cet écran est exclu / éteint.
    pub(crate) fn ecran_sous_curseur(&self) -> Option<usize> {
        let (x, y) = wallpaper::curseur_physique()?;
        let n = self.media.monitor_count as usize;
        let mut rects: Vec<windows::Win32::Foundation::RECT> = Vec::with_capacity(n);
        let mut indices: Vec<usize> = Vec::with_capacity(n);
        for i in 0..n {
            if let Ok(rect) = wallpaper::monitor_rect(&self.media.dw, i as u32) {
                rects.push(rect);
                indices.push(i);
            }
        }
        let pos = wallpaper::index_ecran_contenant(&rects, x, y)?;
        let i = indices[pos];
        if self.ecran_utilisable(i) {
            Some(i)
        } else {
            None
        }
    }
```

Bras dans `handle_hotkey`, **après** `ToggleWindow { ... }` :

```rust
            Favorite => {
                if let Some(i) = self.ecran_sous_curseur() {
                    self.basculer_favori_ecran(i);
                } else {
                    crate::diag::log("hotkey favori ignore: pas d'ecran sous curseur");
                }
            }
            Ban => {
                if let Some(i) = self.ecran_sous_curseur() {
                    self.basculer_ban_ecran(i);
                } else {
                    crate::diag::log("hotkey ban ignore: pas d'ecran sous curseur");
                }
            }
```

Pas de `ViewportCommand::Focus`.

- [ ] **Step 4: Capture Paramètres**

Dans `src/app_update/fenetre.rs`, après le bras `ToggleWindow` :

```rust
            hotkeys::HotkeyAction::Favorite => {
                app.config.hotkeys.favorite = combo;
            }
            hotkeys::HotkeyAction::Ban => {
                app.config.hotkeys.ban = combo;
            }
```

- [ ] **Step 5: Table 8 lignes**

Dans `src/ui_parametres/raccourcis.rs` :

- Commentaire de module : « Table des huit actions ».
- `action_defs: [(hotkeys::HotkeyAction, &str); 8]` — après Pause, **avant** ToggleWindow :

```rust
            (
                hotkeys::HotkeyAction::Favorite,
                tr(app.interface.lang, TrKey::ActionFavori),
            ),
            (
                hotkeys::HotkeyAction::Ban,
                tr(app.interface.lang, TrKey::BtnBannir),
            ),
            (
                hotkeys::HotkeyAction::ToggleWindow,
                tr(app.interface.lang, TrKey::ActionAfficherMasquerFenetre),
            ),
```

- `combos` : après `pause`, avant `window` :

```rust
            app.config.hotkeys.favorite.clone(),
            app.config.hotkeys.ban.clone(),
            app.config.hotkeys.window.clone(),
```

L’ordre `action_defs` et `combos` doit matcher (zip).

- [ ] **Step 6: Compiler + tests ciblés**

```powershell
cargo test --locked --lib tests_index_ecran_contenant hotkeys_defaut_parsent aucune_traduction_vide
```

Attendu : passed. Si match non exhaustif : bras oublié dans `handle_hotkey` ou `fenetre.rs`.

- [ ] **Step 7: Commit**

```powershell
git add src/hotkeys.rs src/wallpaper.rs src/main.rs src/app_update/fenetre.rs src/ui_parametres/raccourcis.rs
git commit -m "feat: raccourcis globaux Favori et Bannir (écran sous le curseur)"
```

---

### Task 5: `docs/UI.md`

**Files:**
- Modify: `docs/UI.md`

- [ ] **Step 1: Puits**

Remplacer la puce Ban/favori :

```
- Ban et favori (glyphes teintés). Raccourcis globaux : écran sous le curseur (Win+Maj+F / X).
```

- [ ] **Step 2: Tableau raccourcis**

Remplacer la ligne « Favori / Bannir | pas de raccourci » par deux lignes :

```
| Favori | Win+Maj+F |
| Bannir | Win+Maj+X |
```

- [ ] **Step 3: Commit**

```powershell
git add docs/UI.md
git commit -m "docs(UI): raccourcis Favori Win+Maj+F et Bannir Win+Maj+X"
```

Ne pas marquer la fiche backlog **livré** avant la recette exe.

---

### Task 6: Filet + recette

- [ ] **Step 1: Tests + clippy**

```powershell
cargo test --locked --lib
cargo clippy --all-targets --locked -- -D warnings
```

Attendu : 0 failed ; clippy silencieux. Plafond 800 : `raccourcis.rs` et `wallpaper.rs` restent sous le seuil ; ne pas découper.

- [ ] **Step 2: Recette manuelle** (après `rebuild.ps1` du HEAD de **cette** branche, exe de **ce** dépôt)

1. Rotation en cours, curseur sur M1 : Win+Maj+G → étoile M1 ; second G → retire. M2 inchangé.
2. Curseur sur M2 : Win+Maj+X → M2 banni et remplacé ; M1 inchangé.
3. Fenêtre masquée (`--tray` ou croix) : mêmes gestes.
4. Curseur sur un écran exclu / hors zone : rien, fenêtre pas ramenée.
5. Paramètres → Raccourcis : 8 lignes ; recapture F ; conflit signalé comme les autres.
6. Pause / suivant / précédent / revue / tray par écran : inchangés.

---

## Couverture spec

| Exigence spec | Task |
|---|---|
| Hit-test `IDesktopWallpaper`, pas GDI | 1, 4 (`ecran_sous_curseur`) |
| Defauts F / X + serde default | 2 |
| `HotkeyAction` + `apply` | 4 |
| `handle_hotkey` sans Focus | 4 |
| Capture + table 8 | 4 |
| i18n `ActionFavori` + `BtnBannir` | 3 |
| `docs/UI.md` | 5 |
| Tests hit-test / migration / parse | 1, 2 |
| Recette exe | 6 |
| Pas toucher `basculer_*` / timer | (aucun task) |
