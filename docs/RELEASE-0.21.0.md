# Release v0.21.0

**Préparée, non publiée.** Le tag `v0.21.0` n'existe pas. Le pousser lance
`.github/workflows/release.yml`, qui publie aussitôt la release. Ne pas déplacer
ni retagger une release antérieure.

`Cargo.toml` est en `0.21.0` et `CHANGELOG.md` a sa section `[0.21.0]`.

## Avant le tag

- [ ] Recette « Interface Moderne » à deux écrans ([RECETTE.md](RECETTE.md)),
      sur un binaire release reconstruit juste avant
- [ ] Passage d'une vidéo à une image : pas d'éclair noir gênant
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

## Avant de rendre le dépôt public

- [ ] Choisir entre ce dépôt et un dépôt neuf : les anciennes pull requests
      gardent l'historique d'avant la réécriture
- [ ] Releases antérieures à la 0.21.0 : leur zip contient `mpv.exe` sans le
      texte de la GPL. Le compléter ou retirer ces zips
- [ ] Réglages du dépôt, Social preview : `docs/img/apercu-social.png`
- [ ] Une fois public : activer le signalement privé de failles (Settings,
      Security), vers lequel pointent `SECURITY.md` et `CODE_OF_CONDUCT.md`, et
      protéger `main`

## Notes de release

> **Une nouvelle interface, et chaque écran devient indépendant.**
>
> - **Interface Moderne**, en option : une rangée par écran, thème clair ou
>   sombre. Paramètres, Général, Interface. Legacy reste l'interface par défaut.
> - **Choisir puis poser** : préparez le fond d'un écran sans rien changer aux
>   autres.
> - **Suivant par écran** : un écran avance, les autres gardent leur fond.
> - **Gel par écran** : une application en plein écran ne fige que l'écran
>   qu'elle couvre.
> - **Écran de veille** : Vitral peut devenir celui de Windows.
> - **Hors favoris** : tout jouer, sauf les favoris.
> - **Pilotage local** : un programme de votre session peut commander la rotation.
>
> Windows 11, 64 bits. Télécharger `vitral.zip`, l'extraire, lancer
> `vitral.exe`. L'exécutable n'est pas signé : SmartScreen peut avertir au
> premier lancement. Vos réglages sont conservés.
>
> Le détail est dans le
> [journal des versions](https://github.com/saulduarte-pdm/vitral/blob/main/CHANGELOG.md).
