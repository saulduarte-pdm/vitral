# Release v0.21.0

**Préparée, non publiée.** Le tag `v0.21.0` n'existe pas. Le pousser lance
`.github/workflows/release.yml`, qui publie aussitôt la release. Ne pas déplacer
ni retagger une release antérieure.

`Cargo.toml` est en `0.21.0` et `CHANGELOG.md` a sa section `[0.21.0]`.

## Avant le tag

- [x] Interface Moderne à deux écrans : six points contrôlés à l'œil le
      2026-12-26, sur le code de `main` du jour ([RECETTE.md](RECETTE.md))
- [x] Passage d'une vidéo à une image : pas d'éclair noir gênant (vérifié à
      l'œil le 2026-12-25, un écran)
- [x] Couleurs de Moderne, icône, corrections de rotation et commandes du pipe :
      contrôlées sur Windows le 2026-12-26 (`7e1d290`)
- [x] Vidéo avec le nouveau `mpv.exe` (20261210) : lecture, sauts, pause, passage
      à une image, une vidéo par écran. Contrôlé à l'œil le 2026-12-26, sur
      Windows à deux écrans
- [ ] Le lien mpv de `release.yml` répond encore : son dépôt supprime les
      anciennes versions
- [ ] `cargo test --locked` et `cargo build --release --locked`
- [ ] Si `Cargo.lock` a changé : `python tools/gen_licences_rust.py`
- [x] Remplacer « à publier » par la date dans `CHANGELOG.md`
- [x] README (français et anglais), `llms.txt`, `docs/POUR-LES-IA.md` et
      `docs/UTILISATION.md` : la version publiée devient la 0.21.0

## Tag

- [ ] `git tag v0.21.0` sur `main` à jour, puis `git push origin v0.21.0`
- [ ] Le zip contient `vitral.exe`, `vitral.scr`, `mpv.exe`, les trois
      empreintes, `LICENSE`, `THIRD-PARTY-NOTICES.txt`, `RUST-LICENSES.txt` et
      `GPL-3.0.txt`
- [ ] La page de la release affiche les notes de `docs/notes/v0.21.0.md`

## Ouverture au public

Décision du 2026-12-25 : un dépôt neuf devient public, l'actuel reste privé en
archive. Les anciennes pull requests et releases n'y figurent pas.

- [x] Fusionner tout ce qui doit partir, puis renommer le dépôt actuel en
      `vitral-archive`
- [x] Créer `vitral`, vide et privé, sous le même compte : les liens de la
      documentation restent justes
- [x] Cloner `main` seule, sans les tags, y remplacer l'ancien identifiant
      GitHub avec `git filter-repo` (auteurs, messages, fichiers), retirer des
      messages les lignes `Claude-Session:`, relancer gitleaks, puis pousser
- [ ] Dans ce clone, régler `user.name` et `user.email` sur le compte GitHub
      avant tout nouveau commit
- [x] CI verte sur le dépôt neuf, encore privé
- [ ] Description, sujets, et Social preview : `docs/img/apercu-social.png`
- [ ] Poser le tag 0.21.0 dans le dépôt neuf, pas dans l'archive, et vérifier la
      release avant de passer en public
- [ ] Passer en public, puis dans Settings : signalement privé de failles,
      alertes Dependabot, protection des secrets à l'envoi, règle sur `main`
      (pull request et contrôles obligatoires, ni suppression ni envoi forcé) et
      règle sur les tags `v*` (ni déplacement ni suppression)

## Notes de release

Dans [notes/v0.21.0.md](notes/v0.21.0.md). `release.yml` les publie avec le zip.
Une ligne par paragraphe : GitHub garde les retours à la ligne.
