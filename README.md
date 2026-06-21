# Wallpaper Rotator

Rotateur de fonds d'écran multiécran discret pour Windows 11, conçu pour une
machine de MAO (production audio temps réel) : empreinte minimale, disque
silencieux entre deux changements, aucune image chargée en RAM.

![Plateforme](https://img.shields.io/badge/plateforme-Windows%2011-blue)
![Licence](https://img.shields.io/badge/licence-%3CÀ%20COMPLÉTER%3E-lightgrey)

## Fonctionnalités

- Une image différente par moniteur (1, 2 ou 3+ écrans).
- Sélection de plusieurs dossiers sources (dialogue natif Windows).
- Ordre aléatoire sans répétition avant épuisement de la liste.
- Intervalle de rotation configurable (minimum 5 s).
- Démarrage/arrêt et rafraîchissement manuel des dossiers.
- Lancement optionnel au démarrage de Windows (activable/désactivable).
- Image mise à l'échelle de l'écran en conservant le ratio (mode FIT, centré).
- Configuration persistée en JSON, écrite uniquement sur action utilisateur.

## Contraintes de conception (parti pris MAO)

L'application est pensée pour ne jamais perturber un traitement audio temps réel :

- aucune image n'est décodée ni chargée en RAM (le shell Windows gère le rendu) ;
- aucune activité disque entre deux changements de fond ;
- pas de watcher de système de fichiers : le scan est ponctuel ;
- attente dormante via le timer d'egui (`request_repaint_after`), pas de thread
  de polling ;
- pas de log permanent, pas de cache, pas de miniatures, pas de base de données.

## Prérequis

- Windows 11.
- Toolchain Rust stable (via [rustup](https://rustup.rs/)).
- Cible de compilation `x86_64-pc-windows-msvc` (toolchain MSVC, donc Visual
  Studio Build Tools avec les outils C++ pour le linker).

Installation de la cible si nécessaire :

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

## Compilation

Depuis la racine du dépôt (PowerShell) :

```powershell
cargo build --release
```

Le binaire est produit ici :

```
target\release\wallpaper-rotator.exe
```

## Configuration

La configuration est lue dans un fichier `config.json` placé **à côté de
l'exécutable**. S'il est absent, l'application démarre avec des valeurs par
défaut (aucun dossier, intervalle 300 s). Le fichier n'est écrit que lors d'une
action utilisateur (ajout/suppression de dossier, modification d'intervalle).

Structure :

| Champ           | Type              | Description                                  |
| --------------- | ----------------- | -------------------------------------------- |
| `folders`       | liste de chemins  | Dossiers sources scannés (non récursif).     |
| `interval_secs` | entier (secondes) | Intervalle de rotation. Minimum 5 s (clampé).|

Exemple (voir aussi `config.example.json`) :

```json
{
  "folders": [
    "C:\\Users\\Utilisateur\\Pictures\\Wallpapers",
    "D:\\Art\\Liminal"
  ],
  "interval_secs": 600
}
```

Au chargement, un `interval_secs` inférieur à 5 est automatiquement ramené à 5.

## Lancement

Plusieurs options, de la plus simple à la plus automatique :

- **Double-clic** sur `target\release\wallpaper-rotator.exe`.
- **Raccourci** : créer un raccourci vers cet exécutable (Bureau, menu Démarrer
  ou barre des tâches). Exemple PowerShell créant un raccourci sur le Bureau :

  ```powershell
  $exe = (Resolve-Path "target\release\wallpaper-rotator.exe").Path
  $lnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Wallpaper Rotator.lnk'
  $sc = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
  $sc.TargetPath = $exe; $sc.WorkingDirectory = (Split-Path $exe); $sc.Save()
  ```

- **Au démarrage de Windows** : cocher la case dédiée dans l'application
  (voir « Utilisation »).

Note : le raccourci et l'option « démarrage » pointent vers le chemin exact de
l'exécutable. Pour une installation pérenne, copier `wallpaper-rotator.exe` dans
un dossier stable (par exemple `%LOCALAPPDATA%\WallpaperRotator\`) avant de créer
le raccourci ou d'activer le lancement au démarrage ; sinon un `cargo clean` ou
un déplacement du projet invalide ces deux mécanismes.

> Important : l'application gère elle-même le fond d'écran. Si un autre outil de
> rotation de fond (par exemple « John's Background Switcher ») tourne en même
> temps, les deux se disputent le contrôle et le mode d'affichage. Fermer l'autre
> outil pour laisser le rotator agir.

## Utilisation

Lancer `wallpaper-rotator.exe`. La fenêtre expose :

- **Ajouter un dossier** : ouvre le sélecteur natif et ajoute le dossier choisi
  (les doublons sont ignorés). Sauvegarde immédiate de `config.json`.
- **Rafraîchir les dossiers** : rescanne tous les dossiers et reconstruit la
  liste de lecture mélangée.
- **Liste des dossiers** : chaque entrée a un bouton de suppression. La
  suppression sauvegarde `config.json`.
- **Intervalle (s)** : champ texte ; la valeur est appliquée à la perte de
  focus, ramenée au minimum (5 s) si besoin, puis sauvegardée.
- **Démarrer / Arrêter** : démarre la rotation (applique immédiatement un
  premier lot, puis change à chaque intervalle) ou l'arrête. Au premier
  démarrage, un scan est lancé si aucune liste n'existe encore.
- **Lancer au démarrage de Windows** : case à cocher. Activée, elle inscrit
  l'exécutable courant dans la clé de registre `HKCU\...\Run` ; désactivée, elle
  retire l'entrée. L'état affiché reflète le contenu réel du registre.
- **Barre de statut** : nombre d'écrans/d'images, état de la dernière action.

Les images sont affichées en mode FIT : mises à l'échelle de l'écran en
conservant leur ratio, centrées (des bandes peuvent apparaître si le ratio de
l'image diffère de celui de l'écran).

Flux typique : ajouter un ou plusieurs dossiers, vérifier le nombre d'images
trouvé, régler l'intervalle, puis Démarrer.

## Checklist de test manuel

Ces points ne sont pas couverts par les tests automatiques (COM / GUI / multi-
écran) et doivent être vérifiés à la main :

- [ ] Sélection de plusieurs dossiers (ajout successif).
- [ ] Affichage correct de la liste des dossiers.
- [ ] Suppression d'un dossier de la liste.
- [ ] Démarrer puis Arrêter la rotation.
- [ ] Rafraîchir après ajout/retrait de fichiers dans un dossier.
- [ ] Changement d'intervalle (y compris valeur < 5 s, qui doit être clampée).
- [ ] Comportement réel sur 1, 2 et 3 écrans (une image distincte par écran).
- [ ] Affichage FIT : image entière visible, centrée, mise à l'échelle.
- [ ] Lancement au démarrage : cocher la case, redémarrer la session Windows,
      vérifier que l'application se lance ; décocher, vérifier qu'elle ne se
      lance plus.
- [ ] Persistance : fermer puis rouvrir l'application, la config est conservée.

## Choix techniques

- **`IDesktopWallpaper` (COM)** : seule API Windows officielle permettant une
  image distincte par moniteur, avec scaling géré par le shell (mode FIT) —
  donc aucune manipulation d'image côté application.
- **Démarrage auto via clé de registre `HKCU\...\Run`** : mécanisme natif, sans
  privilège administrateur, sans tâche planifiée ni service résident
  supplémentaire ; cohérent avec la sobriété visée.
- **`eframe`/`egui` (feature `glow`, sans web)** : GUI native légère, sans
  runtime lourd ; mode event-driven autorisant une vraie mise en sommeil.
- **`rfd`** : dialogue de dossier natif Win32, cohérent avec l'initialisation
  COM en STA déjà requise par `IDesktopWallpaper`.
- **Timer dormant (`request_repaint_after`)** : aucun thread de polling ; entre
  deux ticks, l'application ne consomme ni CPU ni disque.
- **Persistance JSON sur action utilisateur uniquement** : pas d'écriture
  périodique, cohérent avec la contrainte de disque silencieux.

## Limites connues

- Scan **non récursif** : seules les images directement contenues dans les
  dossiers listés sont prises en compte (pas les sous-dossiers).
- Le scan est ponctuel : les fichiers ajoutés/supprimés après le dernier scan ne
  sont pris en compte qu'au prochain **Rafraîchir** (ou redémarrage).
- S'il y a **plus d'écrans que d'images**, une même image peut apparaître sur
  plusieurs écrans dans un même lot.
- Le mélange étant aléatoire, deux lots consécutifs peuvent réutiliser une image
  juste après un remélange de fin de liste, mais jamais avant épuisement complet
  du cycle en cours.

## Licence

<À COMPLÉTER : licence — voir le fichier `LICENSE`>
