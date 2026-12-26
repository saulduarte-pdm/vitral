<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/img/vitral-banniere.png">
    <img src="docs/img/vitral-banniere.webp" alt="Vitral : deux écrans, un fond différent sur chacun, et la fenêtre de l'application qui passe d'un thème à l'autre" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/saulduarte-pdm/vitral/actions/workflows/ci.yml"><img src="https://github.com/saulduarte-pdm/vitral/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-11-6AAEFF" alt="Windows 11">
  <img src="https://img.shields.io/badge/Rust-stable-C45131?logo=rust" alt="Rust stable">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-AB8DFA" alt="Licence MIT"></a>
</p>

<p align="center">
  <strong>Français</strong> · <a href="README.en.md">English</a>
</p>

<p align="center">
  <a href="https://github.com/saulduarte-pdm/vitral/releases/latest"><strong>Télécharger</strong></a> ·
  <a href="docs/UTILISATION.md">Mode d'emploi</a> ·
  <a href="CHANGELOG.md">Nouveautés</a> ·
  <a href="CONTRIBUTING.md">Contribuer</a>
</p>

Vitral fait tourner vos images et vos vidéos en fond d'écran, **une par
moniteur**, sur Windows 11. Il est né sur une machine de production audio en
temps réel : il doit se faire oublier. Entre deux changements, il ne touche pas
au disque et ne garde aucune image en mémoire.

Un exécutable à lancer, sans installateur, sans compte, sans télémétrie.

## À vos couleurs

<p align="center">
  <img src="docs/img/themes.webp" alt="La même fenêtre dans huit thèmes : sombre, clair, et six modèles bleu nuit, violet, vert, sable, bleu clair et gris rosé" width="100%">
</p>

Clair, sombre, ou calé sur Windows. Six modèles en un clic. Et si aucun ne vous
va, choisissez un fond et une couleur principale : Vitral en déduit le reste et
ajuste les textes pour qu'ils restent lisibles.

<p align="center">
  <img src="docs/img/reglage-couleurs.webp" alt="Réglage du thème : clair, sombre, auto ou perso, six modèles, puis le fond et la couleur principale au choix" width="100%">
</p>

## Une rangée par écran

Choisir un fichier, passer au suivant, mettre en favori, bannir, jeter à la
corbeille : chaque écran a ses boutons, et les autres ne bougent pas. Pour une
vidéo, reculer ou avancer d'une ou de dix minutes.

## Ce qu'il fait

| | |
|---|---|
| **Un fond par écran** | Images et vidéos, tirées des dossiers que vous choisissez. Une vidéo à la fois, ou une par écran si vous cochez l'option. |
| **Favoris et bannis** | Une étoile pour garder, une interdiction pour ne plus revoir. Jouer seulement les favoris, ou tout sauf eux. |
| **Profils** | Plusieurs jeux de dossiers, chacun avec son historique. |
| **Discret par nature** | Il vit dans la zone de notification et peut geler un écran couvert par une application en plein écran. |
| **Raccourcis globaux** | Suivant, précédent, pause, favori, bannir, sans quitter votre logiciel. |
| **Écran noir immédiat** | Un bouton éteint les fonds et verrouille la rotation. |
| **Écran de veille** | Vitral peut aussi devenir l'écran de veille de Windows. |
| **Vos couleurs** | Clair, sombre, six modèles, ou un fond et une couleur principale à vous. |
| **Six langues** | Français, anglais, espagnol, portugais, hindi, chinois. |

<details>
<summary><strong>Voir la vue étendue et l'interface Legacy</strong></summary>

<p align="center">
  <img src="docs/img/moderne-etendue-sombre.png" alt="Vue étendue : historique filtrable, transport et réglages rapides" width="70%">
</p>

La vue étendue ajoute l'historique, filtrable par favoris, bannis, vidéos ou
images, et le journal.

<p align="center">
  <img src="docs/img/legacy-compacte.png" alt="Vue compacte de l'interface Legacy" width="60%">
</p>

Vitral a deux présentations. **Moderne** est celle d'une nouvelle installation.
Si vous utilisiez déjà Vitral, il garde **Legacy**. On passe de l'une à l'autre
dans Paramètres, Général, Interface.

</details>

## Installer

1. Télécharger `vitral.zip` sur la page
   [Releases](https://github.com/saulduarte-pdm/vitral/releases/latest).
2. L'extraire dans un dossier à vous, par exemple `%LOCALAPPDATA%\Vitral\`.
3. Lancer `vitral.exe`, ajouter un dossier d'images, démarrer.

> [!NOTE]
> L'exécutable n'est pas signé. Au premier lancement, SmartScreen peut afficher
> « Windows a protégé votre ordinateur ». Choisir « Informations
> complémentaires », puis « Exécuter quand même ».

La version publiée est la **0.20.0** (2026-09-09). Cette page décrit le code de
`main`, qui deviendra la **0.21.0** : l'interface Moderne et ses
couleurs, l'écran de veille, le gel écran par écran et le mode hors favoris
n'arrivent qu'avec elle. D'ici là,
il faut [compiler](#compiler) pour les essayer.

<details>
<summary><strong>Vérifier le téléchargement</strong></summary>

Chaque exécutable du zip a son empreinte SHA256 à côté de lui :

```powershell
(Get-FileHash vitral.exe -Algorithm SHA256).Hash
Get-Content vitral.exe.sha256
```

Les deux empreintes doivent être identiques. La casse ne compte pas.

</details>

## La sobriété d'abord

Vitral a été pensé pour ne pas perturber un traitement audio en temps réel.
Ces règles passent avant toute nouvelle fonction :

- aucune image décodée ni chargée en RAM : le shell Windows peint le fond, mpv
  lit les vidéos ;
- aucune activité disque entre deux changements ;
- pas de surveillance des dossiers : ils sont lus à la demande ;
- pas de boucle d'attente : l'application dort jusqu'au prochain changement.

## Vie privée

Pas de compte, pas de télémétrie, aucune connexion à Internet. Les réglages et
l'historique restent dans `%APPDATA%\Vitral`. Voir la
[politique de confidentialité](packaging/store/PRIVACY.md) et la page
[Sécurité](SECURITY.md).

## Pilotage par une IA

Un programme de la même session Windows peut lire l'état de Vitral et commander
la rotation, l'interface et les modèles de couleurs par un pipe local,
`\\.\pipe\vitral-acp-v1`. Rien ne passe par Internet. Les capacités et les limites sont dans [AGENTS.md](AGENTS.md).

## Compiler

Windows 11, [Rust](https://rustup.rs/) et les Visual Studio Build Tools (C++).

```powershell
git clone https://github.com/saulduarte-pdm/vitral.git
cd vitral
rustc --edition 2021 -O -o tools/rustc_wrapper.exe tools/rustc_wrapper_bin.rs
cargo build --release
```

Le résultat est `target/release/vitral.exe`, avec `vitral.scr` à côté pour
l'écran de veille. Les vidéos demandent en plus un `mpv.exe` dans le même
dossier. Le détail est dans le [mode d'emploi](docs/UTILISATION.md#compiler).

## Limites connues

- Windows 11 seulement. Windows 10 n'est pas pris en charge.
- Exécutable non signé, sans promesse de signature.
- Pas de winget, de Chocolatey ni de crates.io. Le paquet Microsoft Store est
  préparé, il n'est pas en ligne.

## Documentation

[Mode d'emploi](docs/UTILISATION.md) ·
[Toute la documentation](docs/README.md) ·
[Journal des versions](CHANGELOG.md) ·
[Contribuer](CONTRIBUTING.md) ·
[Note pour les assistants](docs/POUR-LES-IA.md) ·
[llms.txt](llms.txt)

## Licence

Le code de Vitral est sous licence [MIT](LICENSE), copyright (c) 2026
SaulDuarte. Le zip contient aussi `mpv.exe`, un programme séparé sous licence
GPL, et des bibliothèques Rust : leurs textes sont listés dans
[THIRD-PARTY-NOTICES.txt](packaging/store/THIRD-PARTY-NOTICES.txt).

Les fonds en vitrail sont une illustration. Les fenêtres sont de vraies captures
de l'application, avec des fichiers de test. Celles des thèmes ont été prises
sous Wine, avec deux écrans simulés : sous Windows 11, la police est Segoe UI.
