## Tag et release

- [x] `git checkout main && git pull` — 2026-09-09, `main` @ `3c38c93`, déjà à jour avec `origin/main`
- [x] `cargo build --release --locked` — 2026-09-09, exit 0, `Finished release profile in 40.99s` (crate `vitral v0.18.0`)
- [ ] `cargo test --locked` (580 tests) — 2026-09-09, exit 0, **802 passed / 0 failed** (écart vs 580 ; ne pas cocher 580)
- [ ] `git tag v0.16.0 && git push origin v0.16.0` — **non exécuté** ; le tag `v0.16.0` existe déjà localement et sur `origin` (`f38bd97`)
- [ ] Vérifier workflow GitHub Release (artefacts : `vitral.exe`, `mpv.exe`, SHA256) — non exécuté (rien poussé)
- [ ] Smoke test local 3 écrans (mix image/vidéo, bascule compact/étendu, tray, crash/restart) — non exécuté ici
- [ ] Nettoyage tray Windows : une seule ligne Vitral dans Autres icônes (procédure [`BACKLOG-TRAY-ENTREES-WINDOWS.md`](BACKLOG-TRAY-ENTREES-WINDOWS.md) § Nettoyage à la publication — les 4 chemins debug / snapshots / sandbox, une clé à la fois)
  - 2026-09-09 : les **4** chemins/clés backlog sont retirés (export `%TEMP%\vitral-tray-cleanup-2026-09-09\`). Clé publiée `<id>` intacte. Reste hors fiche : `vitral-ui-listes-plus-recent` (`14812706576121375672`). Recette UI « une seule ligne » non relue ici.
- [ ] Publier notes release sur GitHub (copier section CHANGELOG) — non exécuté
