## Tag et release v0.20.0

Cible : commit de bump **après** `3c38c93` (`Cargo.toml` 0.18.0 → 0.20.0).
Ne pas retagger `v0.16.0`. Rien pousser sans go humain.

- [ ] `git checkout main && git pull`
- [ ] `cargo build --release --locked`
- [ ] `cargo test --locked` (806 passed / 0 failed)
- [ ] `git tag v0.20.0` — commande prête, **ne pas exécuter** ici
- [ ] `git push origin v0.20.0` — **interdit** sans go humain (déclenche `.github/workflows/release.yml`)
- [ ] Vérifier workflow GitHub Release (artefacts : `vitral.exe`, `mpv.exe`, SHA256)
- [ ] Smoke test local 3 écrans (mix image/vidéo, bascule compact/étendu, tray, crash/restart)
- [ ] Vérifier **une seule ligne Vitral** dans Autres icônes (nettoyage des 4 chemins backlog fait le 09/09 ; reste hors fiche : `vitral-ui-listes-plus-recent`)
- [ ] Publier notes release sur GitHub (copier section CHANGELOG `[0.20.0]`)
