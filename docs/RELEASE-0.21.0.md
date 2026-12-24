## Tag et release v0.21.0

**Non publiée.** Le tag `v0.21.0` n'existe pas. Ne pas le créer depuis cette branche. Ne pas lancer `.github/workflows/release.yml`. Ne pas déplacer `v0.20.0`. Ne pas retagger une release antérieure.

`Cargo.toml` est encore en `0.20.0`. Le texte à publier est la section `[Non publié]` de `CHANGELOG.md` (c'est la section Unreleased). Elle couvre l'écran de veille, le pipe local et les corrections depuis `v0.20.0`. Au moment du tag, la renommer `[0.21.0]`.

Le zip attendu contient `vitral.exe`, `vitral.scr`, `mpv.exe`, les empreintes SHA256, `LICENSE` et les notices des tiers.

<!-- TODO: date de publication, hash du commit tagué, numéro de la release GitHub. -->

- [ ] Bumper `Cargo.toml` de `0.20.0` à `0.21.0` sur la branche de release
- [ ] `cargo build --release --locked`
- [ ] `cargo test --locked`
- [ ] Renommer `[Non publié]` en `[0.21.0]` et ajuster le lien de comparaison
- [ ] `git tag v0.21.0` sur `main` à jour
- [ ] `git push origin v0.21.0` — c'est ce push qui lance `release.yml`
- [ ] Vérifier les artefacts : `vitral.exe`, `vitral.scr`, `mpv.exe`, SHA256
- [ ] **Humain :** essai local (plusieurs écrans, image et vidéo, veille, zone de notification)
- [ ] **Humain :** coller la section `[0.21.0]` dans les notes GitHub
- [ ] Aligner le README, `llms.txt` et `docs/POUR-LES-IA.md` : la release publiée devient v0.21.0
