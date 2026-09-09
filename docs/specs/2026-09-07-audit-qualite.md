# Spec — Audit qualité 2026-09-07

**Statut :** validé comme diagnostic ; implémentation = `docs/superpowers/plans/2026-09-07-audit-corrections.md`.
**Branche au moment de l’audit :** `feat/tray-entrees-windows`.
**Note globale :** 74/100.
**Contrainte :** ne pas modifier le code tant que l’utilisateur n’a pas demandé d’exécuter le plan.

Cette spec est la **source de vérité** pour un autre chat : le rapport d’audit n’existait que dans la conversation jusqu’à ce fichier.

---

## A. Résumé

Vitral est un rotateur de fonds d’écran multi-écran Windows 11 (Rust, eframe/egui, COM `IDesktopWallpaper`, mpv). Parti pris : sobriété MAO (aucune image en RAM, zéro I/O idle). Architecture globalement saine (`app_media/`, pipeline `app_update/`, Win32 isolé). Discipline forte : 786 tests verts, CI fmt/clippy/audit/deny, toolchain épinglée.

Faiblesses : gate CI plafond 800 lignes **en échec** sur la branche courante ; hub `App` (~66 méthodes) ; ~54 `unsafe` sans SAFETY ; surface OS (COM, tray, mpv, registre) uniquement checklist manuelle.

---

## B. Notes /10

| # | Catégorie | Note | Justification courte |
|---|---|---:|---|
| 1 | Architecture & Code | 7 | Découpage bon ; `App` God Object méthodique ; `apply_batch_on` ~330 L + unwrap |
| 2 | Features | 8 | README implémenté ; WIP raccourci ; onglets couleurs/intervalles absents ; code dormant compilé |
| 3 | Pratiques de dev | 8 | Conventional Commits, tags, lockfile ; CONTRIBUTING dit identifiants EN vs code FR ; Cargo.toml 0.18.0 vs tag v0.19.0-alpha1 |
| 4 | Tests & Qualité | 7 | 786 tests / 0 fail ; CI théorique exemplaire ; **plafond 800 rouge** ; 0 e2e |
| 5 | Documentation | 8 | PRD/PLAN/specs/CHANGELOG/rustdoc ; PRD partiellement obsolète ; specs en doublon |
| 6 | Sécurité | 7 | Pas de secrets, spawn arg-safe ; pipe IPC mpv sans ACL ; mpv hash non bloquant |
| 7 | Performance | 8 | Contraintes MAO tenues ; stitch chargé chaque frame ; `panic = "abort"` |
| 8 | Maintenabilité | 6 | Onglet Paramètres facile ; pose multi-écran difficile |
| 9 | DX | 8 | Toolchain + rebuild.ps1 ; `rebuild.ps1` sans `--locked` |
| 10 | Concurrentiel | 7 | Niche MAO unique ; adoption nulle ; pas d’installeur/signature |

## C. Concurrence (rappel)

Vitral vs Lively Wallpaper, Wallpaper Engine, John's Background Switcher, BioniX. Avantage unique : zéro image en RAM + zéro I/O idle. Perd sur sources en ligne, communauté, installeur, signature.

## D. Top 10 problèmes (impact / effort)

1. Gate CI lignes en échec — `ui_bas/compact.rs` 1189, `ui_bas/etendu.rs` 857, `main.rs` 855 > 800. **Critique / L**
2. `App` ~66 méthodes + `InterfaceState` ~41 champs (`src/app_interface.rs:26-158`). **Élevé / L**
3. ~54 `unsafe`, 6 commentaires SAFETY (`workerw.rs`, `wallpaper.rs`, `window.rs`). **Élevé / M**
4. Surface OS non testée (COM, tray runtime, registre, corbeille, spawn mpv). **Élevé / L**
5. Code dormant compilé (`ui_central.rs:365`, `ui_bas/pied.rs`, `ensure_stitch_textures` chaque frame `ui_bas/mod.rs:24`). **Moyen / M**
6. Dépendances figées (egui 0.29, windows 0.58), pas de Dependabot. **Moyen / M–L**
7. Pipe IPC mpv `\\.\pipe\vitral-mpv-*` ACL par défaut (`video.rs:23-25`). **Moyen / S–M**
8. `panic = "abort"` + `Mutex::lock().unwrap()` tray (`tray/evenements.rs`). **Moyen / S**
9. Incohérences doc (CONTRIBUTING, versions, PRD). **Moyen / S**
10. Distribution : binaire non signé, pas d’installeur. **Moyen / M**

## Métriques au moment de l’audit

- `src/` : 96 fichiers, ~31 395 lignes dont 9 644 tests (production 21 751).
- `#[test]` : 786, tous verts (~0,08 s une fois compilé).
- `unsafe` : ~54 / 16 fichiers.
- unwrap/expect prod : ~12 ; `let _ =` prod : ~59 ; `#[allow(dead_code)]` : 42.
- Plafond 800 : **3 fichiers en dépassement** (sortie `tools/count_lignes_production.ps1`).

## Ne pas confondre

`docs/superpowers/plans/2026-09-07-backlog-cinq-entrees.md` : P1–P3 lot 1 livrés, P4 clos (étirement plus observé), P5 constat / nettoyage publication. Le plan d’audit-corrections est orthogonal.
