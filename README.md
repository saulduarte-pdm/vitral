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

Le fichier à prendre est le **zip** de la page
[Releases](https://github.com/saulduarte-pdm/vitral/releases). Il contient
`vitral.exe`, `vitral.scr`, `mpv.exe`, les empreintes SHA256, `LICENSE` et
les notices des tiers (`packaging/store/THIRD-PARTY-NOTICES.txt`).

La release publiée est **v0.20.0** (2026-09-09). Elle précède l'écran de
veille et ce contenu de zip. Compiler `main` donne le produit actuel. Le
prochain tag `v*` produira le zip décrit ci-dessus.

L'exécutable n'est pas signé. Au premier lancement, SmartScreen peut afficher
« Windows a protégé votre ordinateur ». Choisir « Informations
complémentaires », puis « Exécuter quand même ».

Vérifier l'empreinte jointe, par exemple `vitral.exe.sha256` :

```powershell
(Get-FileHash vitral.exe -Algorithm SHA256).Hash
```

Les deux empreintes doivent être identiques (la casse ne compte pas). Même
contrôle pour `vitral.scr.sha256` et `mpv.exe.sha256`.

Le Microsoft Store est préparé dans [`packaging/store`](packaging/store)
(manifeste, script, logos, confidentialité, fiche). La fiche n'est pas en
ligne. winget, Chocolatey et crates.io ne sont pas des canaux de ce dépôt.

## Dettes connues

- **Windows 11 seulement.** Windows 10 n'est pas pris en charge.
- **Binaire non signé.** Pas de promesse de signature. L'avertissement
  SmartScreen au premier lancement reste attendu.

## Agents

Vitral est pilotable par une IA, sur la même machine, par le pipe
`\\.\pipe\vitral-acp-v1` (UTF-8 sans BOM, impersonation Identification, même
utilisateur et même session). Les neuf capacités et les interdits — autre
session, API Internet, SmartScreen comme preuve de pilotage — sont dans
[AGENTS.md](AGENTS.md). La preuve qu'une IA pilote Vitral, c'est ce pipe.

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
- [Agents](AGENTS.md)
- [Sécurité](SECURITY.md)
- [llms.txt](llms.txt)

## Licence

MIT. Voir [`LICENSE`](LICENSE). Copyright (c) 2026 SaulDuarte.
