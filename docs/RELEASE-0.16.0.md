## Tag et release

- [ ] `git checkout main && git pull`
- [ ] `cargo build --release --locked`
- [ ] `cargo test --locked` (580 tests)
- [ ] `git tag v0.16.0 && git push origin v0.16.0`
- [ ] Vérifier workflow GitHub Release (artefacts : `vitral.exe`, `mpv.exe`, SHA256)
- [ ] Smoke test local 3 écrans (mix image/vidéo, bascule compact/étendu, tray, crash/restart)
- [ ] Nettoyage tray Windows : une seule ligne Vitral dans Autres icônes (procédure [`BACKLOG-TRAY-ENTREES-WINDOWS.md`](BACKLOG-TRAY-ENTREES-WINDOWS.md) § Nettoyage à la publication — les 4 chemins debug / snapshots / sandbox, une clé à la fois)
- [ ] Publier notes release sur GitHub (copier section CHANGELOG)
