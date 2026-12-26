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
- [ ] Vidéo avec le nouveau `mpv.exe` (20261210) : lecture, sauts, pause, passage
      à une image, deux écrans. Le zip à essayer est dans la répétition de
      `release.yml` (onglet Actions, `vitral-repetition`)
- [ ] Le lien mpv de `release.yml` répond encore : son dépôt supprime les
      anciennes versions
- [ ] `cargo test --locked` et `cargo build --release --locked`
- [ ] Si `Cargo.lock` a changé : `python tools/gen_licences_rust.py`
- [ ] Remplacer « à publier » par la date dans `CHANGELOG.md`
- [ ] README (français et anglais), `llms.txt`, `docs/POUR-LES-IA.md` et
      `docs/UTILISATION.md` : la version publiée devient la 0.21.0

## Tag

- [ ] `git tag v0.21.0` sur `main` à jour, puis `git push origin v0.21.0`
- [ ] Le zip contient `vitral.exe`, `vitral.scr`, `mpv.exe`, les trois
      empreintes, `LICENSE`, `THIRD-PARTY-NOTICES.txt`, `RUST-LICENSES.txt` et
      `GPL-3.0.txt`
- [ ] Coller les notes ci-dessous dans la release GitHub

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
- [ ] Poser le tag 0.21.0 dans le dépôt neuf, pas dans l'archive
- [ ] Passer en public, puis dans Settings : signalement privé de failles,
      alertes Dependabot, protection des secrets à l'envoi, règle sur `main`
      (pull request et contrôles obligatoires, ni suppression ni envoi forcé) et
      règle sur les tags `v*` (ni déplacement ni suppression)

## Notes de release

> **Une nouvelle interface, et chaque écran devient indépendant.**
>
> - **Interface Moderne** : une rangée par écran. Une nouvelle installation s'ouvre
>   avec elle. Si vous utilisiez déjà Vitral, vous gardez Legacy ; Moderne est dans Paramètres, Général, Interface.
> - **À vos couleurs** : clair, sombre, six modèles en un clic, ou un fond et une
>   couleur principale à vous. Les textes restent lisibles.
> - **Choisir puis poser** : préparez le fond d'un écran sans rien changer aux
>   autres.
> - **Suivant par écran** : un écran avance, les autres gardent leur fond.
> - **Gel par écran** : une application en plein écran ne fige que l'écran
>   qu'elle couvre.
> - **Écran de veille** : Vitral peut devenir celui de Windows.
> - **Hors favoris** : tout jouer, sauf les favoris.
> - **Pilotage local** : un programme de votre session, une IA par exemple, peut
>   commander la rotation, l'interface et les modèles de couleurs. Rien ne passe
>   par Internet.
> - **Nouvelle icône** : un V en vitrail.
> - **Corrections** : « Démarrer » ne change plus les fonds deux fois, « Fond
>   précédent » recule dès le premier appui après « Noir », les textes du thème
>   clair sont lisibles.
> - **Vidéo** : `mpv.exe` est mis à jour, avec les correctifs de sécurité de
>   FFmpeg publiés depuis juin 2026.
>
> Windows 11, 64 bits. Télécharger `vitral.zip`, l'extraire, lancer
> `vitral.exe`. L'exécutable n'est pas signé : SmartScreen peut avertir au
> premier lancement. Vos réglages sont conservés.
>
> Le détail est dans le
> [journal des versions](https://github.com/saulduarte-pdm/vitral/blob/main/CHANGELOG.md).
