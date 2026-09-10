## Tag et release v0.20.0

**Publiée** le 2026-09-09. Tag `v0.20.0` sur `8bdf7dd` (`docs: aligner la checklist RELEASE-0.20.0 sur 806 tests`). Artefacts via `.github/workflows/release.yml`. Release GitHub `385415926`.

HEAD `main` (`a763196`, docs post-tag : recette Favoris étendu, tray Autres icônes) **n’est pas** le commit du tag. Ne pas déplacer `v0.20.0`. Ne pas retagger `v0.16.0`. Ne pas `git push --force` le tag.

Cible historique : bump `Cargo.toml` 0.18.0 → 0.20.0 après `3c38c93`.

- [x] `git checkout main && git pull` — `main` @ `a763196` = `origin/main` (vérif 2026-09-10)
- [x] `cargo build --release --locked` — OK (2026-09-10, HEAD `a763196`)
- [x] `cargo test --locked` — 806 passed / 0 failed (2026-09-10, HEAD `a763196`)
- [x] `git tag v0.20.0` — déjà posé (objet `8e3cb6f` → commit `8bdf7dd`)
- [x] `git push origin v0.20.0` — déjà sur `origin` ; `release.yml` success (bump + `8bdf7dd`)
- [x] Workflow GitHub Release — artefacts `vitral.exe`, `mpv.exe`, SHA256 (release `385415926`)
- [ ] **Humain :** smoke test local 3 écrans (mix image/vidéo, bascule compact/étendu, tray, crash/restart)
- [x] Vérifier **une seule ligne Vitral** dans Autres icônes (recette 2026-09-09 : une seule version de Vitral)
- [ ] **Humain :** publier / aligner les notes GitHub (copier section CHANGELOG `[0.20.0]`)
