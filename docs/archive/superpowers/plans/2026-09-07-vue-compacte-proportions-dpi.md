# Proportions compacte DPI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** D'abord **prouver** l'étirement compact 1440p ↔ 1080p avec logs ; ensuite seulement resynchroniser la taille au changement de moniteur. `COMPACT_W` intouchable.

**Architecture:** Lot 1 = `diag::log` au changement de centre physique + recette manuelle + paragraphe Constat dans la spec. Lot 2 = fonction pure `veut_resync_compact` + flag analogue à `wants_clamp`. Lot 3 = PPP par moniteur **seulement si** le lot 2 échoue ; sinon documenter la limite et s'arrêter.

**Tech Stack:** Rust, `window::centre_physique`, `diag::log`, `mise_en_page.rs`.

**Spec:** `docs/specs/2026-09-07-vue-compacte-proportions-dpi.md`

**Statut :** **ne pas exécuter.** P4 clos 2026-09-07 — étirement compact plus observé (spec § Constat). Lots 2–3 annulés.

**Coordinateur :** P4 **clos**. Ne pas lancer le lot 1 (logs) ni le lot 2.

---

## Fichiers

| Fichier | Rôle |
|---|---|
| `src/window.rs` | Helper pur `veut_resync_compact` + tests (lot 2) |
| `src/app_update/mise_en_page.rs` | Log lot 1 ; flag resync lot 2 |
| `src/app_interface.rs` | `dernier_moniteur_centre: Option<usize>` (lot 1–2) |
| `docs/specs/2026-09-07-vue-compacte-proportions-dpi.md` | Section **Constat** (livrable lot 1) |

Hors périmètre : changer `COMPACT_W`, vue étendue, pin `ecran_fenetre`, scale manuel des widgets.

---

### Task 1: Log au changement de moniteur (zéro correctif de layout)

**Files:**
- Modify: `src/app_interface.rs` — champ `dernier_centre_physique: Option<(i32, i32)>` défaut `None` (3 inits comme d'habitude)
- Modify: `src/app_update/mise_en_page.rs` — après le calcul `(x, y) = centre_physique(outer, ppp_courant)` déjà présent (~L29–L32)

- [ ] **Step 1: Write a pure detector (TDD)**

Dans `src/window.rs`, après `centre_physique` :

```rust
/// Vrai quand le centre physique a changé d'au moins `seuil` pixels
/// (évite de logger à chaque micro-arrondi DPI).
pub(crate) fn centre_a_bouge(
    precedent: Option<(i32, i32)>,
    courant: (i32, i32),
    seuil: i32,
) -> bool {
    match precedent {
        None => true,
        Some((x, y)) => (x - courant.0).abs() >= seuil || (y - courant.1).abs() >= seuil,
    }
}

#[cfg(test)]
mod centre_a_bouge_tests {
    use super::centre_a_bouge;

    #[test]
    fn premier_point_compte_comme_changement() {
        assert!(centre_a_bouge(None, (10, 20), 8));
    }

    #[test]
    fn micro_arrondi_ignore() {
        assert!(!centre_a_bouge(Some((100, 200)), (101, 200), 8));
    }

    #[test]
    fn saut_decran_detecte() {
        assert!(centre_a_bouge(Some((100, 200)), (2000, 200), 8));
    }
}
```

TDD : `todo!()` d'abord.

- [ ] **Step 2: Run fail then pass**

Run: `cargo test --lib centre_a_bouge -- --nocapture`

- [ ] **Step 3: Brancher le log (pas de resize)**

Dans `mise_en_page.rs`, après avoir `centre_physique` :

```rust
        if crate::window::centre_a_bouge(app.interface.dernier_centre_physique, (x, y), 8) {
            crate::diag::log(&format!(
                "dpi compact ppp={ppp_courant} centre={x},{y} inner={:?} outer={:?} compact={}",
                ctx.input(|i| i.viewport().inner_rect.map(|r| r.size())),
                ctx.input(|i| i.viewport().outer_rect.map(|r| r.size())),
                app.config.compact,
            ));
            app.interface.dernier_centre_physique = Some((x, y));
        }
```

Ne **pas** poser `InnerSize` ici.

- [ ] **Step 4: Commit log**

```bash
git commit -m "chore: journaliser le centre fenêtre au changement d'écran"
```

- [ ] **Step 5: Recette machine (utilisateur)**

Matrice minimale : 1440p + 1080p, 100 % et 125 %.

1. Compacte sur écran 1 — capture.
2. Déplacer sur écran 2 — capture.
3. Masquer / rouvrir tray sur chaque écran — captures.
4. Lire le journal diag (Paramètres → Avancé, ou fichier à côté de l'exe, `diag::chemin_journal`).

Remplir **en bas de la spec** :

```markdown
## Constat (date)

- Étirée : oui / non
- PPP constant entre moniteurs : oui / non (coller 2 lignes de log)
- InnerSize demandé vs observé : …
Décision : ouvrir le lot 2 : oui / non.
```

**Stop.** Pas de task 2 sans ce paragraphe.

---

### Task 2 (après Constat = oui)

**Files:**
- Modify: `src/window.rs`

```rust
pub(crate) fn veut_resync_compact(
    compact: bool,
    hidden: bool,
    show_settings: bool,
    moniteur_avant: Option<u32>,
    moniteur_apres: Option<u32>,
) -> bool {
    compact && !hidden && !show_settings && moniteur_avant.is_some() && moniteur_avant != moniteur_apres
}

#[cfg(test)]
mod veut_resync_compact_tests {
    use super::veut_resync_compact;

    #[test]
    fn resync_si_compact_change_de_moniteur() {
        assert!(veut_resync_compact(true, false, false, Some(0), Some(1)));
    }

    #[test]
    fn pas_si_etendu_ou_masque_ou_parametres() {
        assert!(!veut_resync_compact(false, false, false, Some(0), Some(1)));
        assert!(!veut_resync_compact(true, true, false, Some(0), Some(1)));
        assert!(!veut_resync_compact(true, false, true, Some(0), Some(1)));
    }

    #[test]
    fn pas_si_meme_moniteur_ou_inconnu() {
        assert!(!veut_resync_compact(true, false, false, Some(0), Some(0)));
        assert!(!veut_resync_compact(true, false, false, None, Some(0)));
    }
}
```

Index moniteur : `MonitorFromPoint` + comparer à `wallpaper::monitor_rect` **ou** stocker le `HMONITOR` / un hash du `RECT` work_area. Pour rester sans COM dans le test, `mise_en_page` calcule `moniteur_apres` (usize) comme aujourd'hui via `work_area_rect_pour_point`, et compare le **RECT** (left/top/right/bottom) au précédent — plus simple qu'un index Vitral.

Variante RECT (préférée, pas d'index) :

```rust
pub(crate) fn work_area_changee(
    avant: Option<(i32, i32, i32, i32)>,
    apres: (i32, i32, i32, i32),
) -> bool {
    avant.is_some_and(|a| a != apres)
}
```

Si `work_area_changee` et compact : armer `wants_clamp = true` et reposer `InnerSize` via le chemin **existant** de `mise_en_page` (`largeur_fenetre_console(true, false)` = `COMPACT_W`). Ne pas voler le focus. Ne pas forcer `wants_tray_anchor` si l'utilisateur a déplacé la fenêtre (seulement taille + clamp dans la **nouvelle** work_area).

Tolérance : `ANCRAGE_TOLERANCE` inchangée.

- [ ] Tests `veut_resync` / `work_area_changee` FAIL then PASS
- [ ] Câbler
- [ ] Recette 1440 ↔ 1080, 100 ↔ 125, tray hide/show
- [ ] Mettre à jour `docs/DESIGN.md` § DPI **après** succès
- [ ] Commit `fix: resynchroniser la compacte au changement de moniteur`

---

### Task 3 (seulement si lot 2 insuffisant)

Tenter un PPP par moniteur. Si egui/winit n'expose qu'un PPP par viewport : **écrire la limite** dans la spec et s'arrêter. Interdit : scaler les widgets à la main, changer `COMPACT_W`.
