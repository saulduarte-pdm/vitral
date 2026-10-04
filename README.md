# Vitral

Rotateur de fonds d'écran multiécran pour Windows 11, pensé pour une machine
de MAO (production audio temps réel) : empreinte minimale, disque silencieux
entre deux changements, aucune image chargée en RAM.

![Plateforme](https://img.shields.io/badge/plateforme-Windows%2011-blue)
![Licence](https://img.shields.io/badge/licence-MIT-blue)

![Aperçu de l'interface](assets/screenshot.png)

Une image ou une vidéo par écran, une icône dans la zone de notification,
six langues. L'écran de veille Windows (`vitral.scr`, case dans Paramètres)
affiche l'amorce — les images du prochain démarrage — une par écran, jusqu'au
mouvement. Le détail est dans le [mode d'emploi](docs/UTILISATION.md).

## Téléchargement

Le binaire publié est **v0.20.0**. Il ne contient pas l'écran de veille, ni
les fonctions mergées depuis le 2026-09-09. Compiler `main` donne le produit
actuel.

Page [Releases](https://github.com/saulduarte-pdm/vitral/releases) : fichier
`vitral.exe`, sans installation. L'exécutable n'est pas signé. Au premier
lancement, SmartScreen peut afficher « Windows a protégé votre ordinateur ».
Choisir « Informations complémentaires », puis « Exécuter quand même ».

Vérifier le fichier `vitral.exe.sha256` joint à la release :

```powershell
(Get-FileHash vitral.exe -Algorithm SHA256).Hash
```

Les deux empreintes doivent être identiques (la casse ne compte pas).

## Contraintes

L'application est pensée pour ne pas perturber un traitement audio temps réel :

- aucune image décodée ni chargée en RAM (le shell Windows peint le fond) ;
- aucune activité disque entre deux changements ;
- pas de watcher de fichiers : le scan est ponctuel ;
- attente dormante, pas de thread de polling.

## Compiler

Windows 11, Rust stable, cible `x86_64-pc-windows-msvc`
([rustup](https://rustup.rs/), Visual Studio Build Tools pour le linker).

```powershell
rustup default stable-x86_64-pc-windows-msvc
cargo build --release
```

Le binaire est `target/release/vitral.exe`. Le même build produit
`target/release/vitral.scr`. S'il manque `tools/rustc_wrapper.exe`, la marche
à suivre est dans le [mode d'emploi](docs/UTILISATION.md#compiler). Les
contrôles avant une contribution sont dans [CONTRIBUTING.md](CONTRIBUTING.md).

## Documentation

- [Mode d'emploi](docs/UTILISATION.md)
- [Index de la documentation](docs/README.md)
- [Journal des versions](CHANGELOG.md)
- [Contribuer](CONTRIBUTING.md)
- [Note pour les assistants](docs/POUR-LES-IA.md)

## Licence

MIT. Voir [`LICENSE`](LICENSE). Copyright (c) 2026 SaulDuarte.
