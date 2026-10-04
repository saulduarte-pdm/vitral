# Vitral

Rotateur de fonds d'écran multiécran discret pour Windows 11, conçu pour une
machine de MAO (production audio temps réel) : empreinte minimale, disque
silencieux entre deux changements, aucune image chargée en RAM.

![Plateforme](https://img.shields.io/badge/plateforme-Windows%2011-blue)
![Licence](https://img.shields.io/badge/licence-MIT-blue)

![Aperçu de l'interface](assets/screenshot.png)

## Features

### Console de contrôle

- **Mode compact (480 px)** : statut surface, transport, puits, pied (intervalle)
- **Mode étendu (760 px)** : statut, table session, bandes, jetons, pied
- **Bascule compact ↔ étendu** : bouton pied (« Vue étendue » / « Vue compacte »)
- **Tray icon** : double-clic gauche pour afficher, clic droit pour menu
- **Écran de veille Windows** : case dans Paramètres → système. Affiche
  l'amorce (images du prochain démarrage), une par écran, jusqu'au mouvement

### Régie média

- Rotation fond d'écran et vidéos (une image ou vidéo par moniteur, ordre aléatoire sans répétition)
- Filtres : TOUT / FAVORIS / BANNIS / VID / IMG
- États : lecture, pause, NOIR (LED 6 px)
- Bandes : progression, statut, alertes
- Puits par écran : chrono, badge VID/IMG, seek ±10/±1 min, favori, ban

### Paramètres

Six onglets : **Général** (thème, langue, profil, système, écrans), **Dossiers**,
**Favoris**, **Bannis**, **Raccourcis**, **Avancé**.

- Couleurs de bandes (`couleurs_bandes`) et intervalles de session
  (`intervalles_session`, presets Pomodoro, 50/10, 90/20) : persistés en
  `config.json`, onglets UI dédiés à venir
- Gestion des dossiers, profils, favoris, bannis, raccourcis globaux, diagnostic

### Internationalisation

- 6 langues : FR, EN, ES, PT, HI, ZH
- Clés i18n : régie, UI, paramètres
- Sélecteur dans Paramètres → Général → bande LANGUE

### Design system

- Palette oxide (Graphite, Ardoise, Papier)
- Tokens : 480/760, seeks, espacements, rayons 2
- Typo : Segoe UI Variable + monospace système

### Tray et raccourcis

- Double-clic tray → afficher la fenêtre (restaure le dernier mode de session)
- Six raccourcis globaux personnalisables (Win+Maj+… par défaut)
- Capture directe de raccourci : WIP

## Interface

- **Compact (480 px)** : [screenshot]
- **Étendu (760 px)** : [screenshot]
- **Paramètres** : [screenshot]

> L'aperçu général reste `assets/screenshot.png` en tête de ce README.

## Contraintes de conception (parti pris MAO)

L'application est pensée pour ne jamais perturber un traitement audio temps réel :

- aucune image n'est décodée ni chargée en RAM (le shell Windows gère le rendu) ;
- aucune activité disque entre deux changements de fond ;
- pas de watcher de système de fichiers : le scan est ponctuel ;
- attente dormante via le timer d'egui (`request_repaint_after`), pas de thread
  de polling ;
- pas de log permanent, pas de cache, pas de miniatures, pas de base de données.

## Téléchargement

Un binaire Windows précompilé est attaché à chaque version sur la page
[Releases](https://github.com/Sauldu/vitral/releases) (fichier
`vitral.exe`). Aucune installation : l'exécutable est autonome.

> Note : l'exécutable n'est pas signé numériquement. Au premier lancement,
> Windows SmartScreen peut afficher un avertissement « Windows a protégé votre
> ordinateur ». Cliquer sur « Informations complémentaires » puis « Exécuter
> quand même ». C'est le comportement normal pour un binaire open source non
> signé ; pour éviter tout doute, compiler depuis les sources (voir ci-dessous).

Pour vérifier l'intégrité du binaire après téléchargement, comparer l'empreinte
SHA256 affichée par la commande suivante avec la valeur du fichier
`vitral.exe.sha256` joint à la release :

```powershell
(Get-FileHash vitral.exe -Algorithm SHA256).Hash
```

Les deux valeurs doivent être identiques (casse non significative).

## Prérequis

- Windows 11.
- Toolchain Rust stable (via [rustup](https://rustup.rs/)).
- Cible de compilation `x86_64-pc-windows-msvc` (toolchain MSVC, donc Visual
  Studio Build Tools avec les outils C++ pour le linker).

Installation de la cible si nécessaire :

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

## Build

Depuis la racine du dépôt :

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Binaire : `target/release/vitral.exe` (~4,3 Mo). Le build recopie le même
fichier en `target/release/vitral.scr` (écran de veille Windows). Cette copie
passe par `tools/rustc_wrapper.exe`, déclaré dans `.cargo/config.toml`. S'il
manque, le recompiler une fois :

```powershell
rustc --edition 2021 -O -o tools/rustc_wrapper.exe tools/rustc_wrapper_bin.rs
```

## Configuration

La configuration est lue dans `%APPDATA%\Vitral\config.json`.
L'état de rotation (historique des images vues) est persisté au même endroit,
dans `state.json`. Si un `config.json` ou `state.json` existe encore à côté de
l'exécutable (ancien emplacement), il est migré automatiquement au premier
lancement (copie non destructive : l'ancien fichier est conservé).

Si vous mettez à jour depuis une version antérieure au renommage en
« Vitral » : l'exécutable s'appelle désormais `vitral.exe` (au lieu de
`wallpaper-rotator.exe`) ; votre configuration est migrée automatiquement au
premier lancement depuis `%APPDATA%\WallpaperRotator\` vers
`%APPDATA%\Vitral\` (copie non destructive : l'ancien dossier est conservé et
peut être supprimé manuellement une fois la migration vérifiée) ; si le
lancement au démarrage de Windows était activé, l'ancienne entrée de registre
(qui pointait vers un exécutable qui n'existe plus) est nettoyée
automatiquement, mais il faut recocher la case « Lancer au démarrage de
Windows » depuis l'application pour le réactiver.

Si le fichier est absent, l'application démarre avec des valeurs par défaut
(aucun dossier, intervalle 300 s). Le fichier n'est écrit que lors d'une action
utilisateur (ajout/suppression de dossier, modification d'intervalle, etc.).

### Langue de l'interface

Six langues sont disponibles : français, anglais, portugais, espagnol, hindi et
chinois. Au premier lancement, la langue suit celle de Windows ; si celle-ci
n'est pas couverte, l'anglais est utilisé.

Elle se change dans **Paramètres → Général → bande LANGUE**, avec un sélecteur
texte (code puis nom dans la langue elle-même, par exemple `PT · Português`).
Le changement est immédiat : l'interface et le menu de la zone de notification
sont retextés sans redémarrer, et le choix est enregistré dans `config.json`
(champ `language`). Éditer ce champ à la main n'est plus nécessaire.

### Onglet Avancé

**Paramètres → Avancé** expose quatre réglages/diagnostics auparavant
accessibles seulement en éditant `config.json` à la main :

- **SYNCHRONISATION** : case à cocher pour `hors_cloud` (hors indexation
  Windows Search, aide à rester hors synchro cloud du dossier de données).
  Décochée, l'exclusion d'indexation posée par le JSON est retirée.
- **HISTORIQUE** : case à cocher pour `historique_memoire` (aucune écriture
  disque de l'historique de rotation), avec confirmation avant activation
  car cela vide l'historique déjà persisté.
- **VIDÉO** : état de la dernière vérification d'intégrité de `mpv.exe`
  (lecture seule, jamais bloquant : la vidéo se lance normalement quel que
  soit l'état affiché). Si `mpv.exe` est introuvable à côté de l'exécutable,
  cet état prime sur tout résultat de vérification calculé plus tôt dans la
  session : la bande affiche « mpv.exe est introuvable... » plutôt qu'un
  résultat d'intégrité devenu obsolète.
- **DIAGNOSTIC** : chemin du journal et bouton pour l'ouvrir. C'est là que
  se retrouvent les erreurs passées : la ligne de statut de la console les
  affiche 15 secondes puis les efface (elle ne garde aucun historique), mais
  chaque erreur y est écrite au moment où elle est posée.

Les couleurs de bandes (`couleurs_bandes`) et les intervalles de session
(`intervalles_session`) restent configurables par le JSON en attendant leurs
onglets UI dédiés. Aucun écran de consultation des logs in-app n'existe :
le fichier `diagnostic.log`
se lit avec un éditeur de texte ou la visionneuse associée, ouverte depuis le
bouton de la bande DIAGNOSTIC. Ce journal est écrit **à côté de
l'exécutable** (jamais dans `%APPDATA%\Vitral\`, à la différence de
`config.json` et `state.json`).

Structure :

| Champ           | Type              | Description                                                                                            |
| --------------- | ----------------- | ------------------------------------------------------------------------------------------------------ |
| `folders`       | liste de chemins  | Dossiers sources scannés (sous-dossiers inclus si `recursive` est vrai).                                |
| `interval_secs` | entier (secondes) | Intervalle de rotation. Minimum 1 s (clampé).                                                         |
| `banned`        | liste de chemins  | Images exclues durablement de la rotation (fichiers non supprimés). Absent => liste vide.             |
| `hotkeys`       | objet (6 champs)  | Combinaisons de touches des six actions (`review_current`, `review_previous`, `next`, `previous`, `pause`, `window`). Absent => valeurs par défaut. |
| `recursive`     | booléen           | Inclure les sous-dossiers lors du scan. Absent => vrai (récursif).                                      |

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

- **Double-clic** sur `target\release\vitral.exe`.
- **Raccourci** : créer un raccourci vers cet exécutable (Bureau, menu Démarrer
  ou barre des tâches). Exemple PowerShell créant un raccourci sur le Bureau :

  ```powershell
  $exe = (Resolve-Path "target\release\vitral.exe").Path
  $lnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Vitral.lnk'
  $sc = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
  $sc.TargetPath = $exe; $sc.WorkingDirectory = (Split-Path $exe); $sc.Save()
  ```

- **Au démarrage de Windows** : cocher la case dédiée dans l'application
  (voir « Utilisation »). L'application se lancera masquée dans le tray.
- **Démarrage masqué** : lancer avec l'argument `--tray` pour démarrer
  directement en arrière-plan, sans afficher la fenêtre.

Note : le raccourci et l'option « démarrage » pointent vers le chemin exact de
l'exécutable. Pour une installation pérenne, copier `vitral.exe` dans
un dossier stable (par exemple `%LOCALAPPDATA%\Vitral\`) avant de créer
le raccourci ou d'activer le lancement au démarrage ; sinon un `cargo clean` ou
un déplacement du projet invalide ces deux mécanismes.

> Important : l'application gère elle-même le fond d'écran. Si un autre outil de
> rotation de fond (par exemple « John's Background Switcher ») tourne en même
> temps, les deux se disputent le contrôle et le mode d'affichage. Fermer l'autre
> outil pour laisser le rotator agir.

## Utilisation

Lancer `vitral.exe`. La fenêtre expose :

- **Ajouter un dossier** : ouvre le sélecteur natif et ajoute le dossier choisi
  (les doublons sont ignorés). Sauvegarde immédiate de `config.json`.
- **Rafraîchir les dossiers** : rescanne tous les dossiers et reconstruit la
  liste de lecture mélangée.
- **Inclure les sous-dossiers** : case à cocher (activée par défaut) ; activée,
  le scan descend aussi dans les sous-dossiers des dossiers listés. Tout
  changement relance un scan.
- **Compteur par dossier** : chaque dossier affiche « vues / total » (mention
  « épuisé » quand tout est vu), un bouton **Recommencer** (efface les vues de
  ce dossier, inactif si aucune vue) et, plus bas, **Tout réinitialiser le
  cycle** pour remettre tous les dossiers à zéro vue.
- **Liste des dossiers** : chaque entrée a un bouton de suppression. La
  suppression sauvegarde `config.json`.
- **Intervalle (s)** : champ texte ; la valeur est appliquée à la perte de
  focus, ramenée au minimum (1 s) si besoin, puis sauvegardée.
- **Démarrer / Arrêter** : démarre la rotation (applique immédiatement un
  premier lot, puis change à chaque intervalle) ou l'arrête. Au premier
  démarrage, un scan est lancé si aucune liste n'existe encore.
- **Lancer au démarrage de Windows** : case à cocher. Activée, elle inscrit
  l'exécutable courant dans la clé de registre `HKCU\...\Run` avec l'argument
  `--tray` (l'application démarrera masquée) ; désactivée, elle retire l'entrée.
  L'état affiché reflète le contenu réel du registre.
- **Écran de veille Windows** : case de la bande système, à côté du démarrage.
  Décochée par défaut. Cochée, elle désigne `vitral.scr` (à côté de
  `vitral.exe`) comme écran de veille de la session
  (`HKCU\Control Panel\Desktop`, valeurs `SCRNSAVE.EXE` et `ScreenSaveActive`).
  Décochée, elle retire cette désignation seulement si Windows lance déjà
  Vitral. Un autre écran de veille déjà choisi n'est pas écrasé par une case
  laissée décochée. Rien n'est écrit à l'installation. Si `vitral.scr` est
  absent, la case revient à l'état réel et la ligne de statut signale l'erreur.

  Le délai avant la veille, la sortie (souris ou clavier) et « Au réveil,
  afficher l'écran d'ouverture de session » restent dans les paramètres
  Windows. « Configurer » dans ce panneau n'ouvre pas Vitral.

  Ce qui s'affiche est l'amorce déjà enregistrée : les images du bloc
  « Prochain démarrage », une par écran. Un écran sans image reste noir et
  couvert. S'il n'y a aucune image utilisable, la veille se ferme tout de
  suite et le bureau ne change pas. L'aperçu du panneau Windows montre la
  première image de cette amorce. GDI+ peint le fichier le temps de la
  veille ; Vitral ne garde pas de tampon de pixels et n'écrit pas
  `state.json`. L'amorce n'est pas consommée : au prochain Démarrer, ce sont
  encore ces images.

  Vitral peut être fermé. S'il tourne, la vidéo en cours et la minuterie
  gèlent pendant la veille, puis reprennent au mouvement (même fichier, même
  position, temps restant identique). Une pause déjà demandée reste en pause.
  Si l'écran noir (STOP) est en cours, la veille ne s'affiche pas.
- **Barre de statut** : nombre d'écrans/d'images, état de la dernière action.

Les images sont affichées en mode FIT : mises à l'échelle de l'écran en
conservant leur ratio, centrées (des bandes peuvent apparaître si le ratio de
l'image diffère de celui de l'écran).

Flux typique : ajouter un ou plusieurs dossiers, vérifier le nombre d'images
trouvé, régler l'intervalle, puis Démarrer.

### Revue et nettoyage des fonds par écran

Deux raccourcis globaux ouvrent les panneaux de revue, dans la console
compacte comme dans la vue étendue :

- **Revoir en cours** (Win+Maj+V) : affiche le lot de fonds actuellement
  appliqués sur les écrans.
- **Revoir précédentes** (Win+Maj+B) : affiche le lot précédent (celui appliqué
  avant le dernier changement).

Le panneau se pose au-dessus des puits d'écran. **Fermer la revue** ou la
touche **Échap** le referme, et la fenêtre retrouve la largeur de son mode.

Chaque panneau liste les fonds par écran, avec le numéro d'écran, sa résolution
(par exemple 2560x1440) et le nom de fichier de l'image. Le chemin complet
s'affiche au survol.

Pour chaque image, trois actions sont disponibles :

- **Ouvrir** : ouvre l'image dans la visionneuse Windows par défaut. Aucune
  image n'est décodée ou chargée par l'application.
- **Bannir** : exclut l'image durablement de la rotation. Le fichier n'est pas
  supprimé. La liste des images bannies est persistée dans `config.json` (champ
  `banned`) et l'image ne réapparaît pas, même après Rafraîchir.
- **Corbeille** : envoie le fichier à la Corbeille Windows. L'opération est
  réversible depuis la Corbeille.

Après un **Bannir** ou une **Corbeille** appliqués à une image du lot **en
cours**, l'écran concerné reçoit immédiatement une nouvelle image de
remplacement (remplacement automatique par écran).

Sur une ligne portant une **vidéo en cours de lecture** (lot en cours), quatre
boutons de saut relatif s'ajoutent : **-10**, **-1**, **+1**, **+10** minutes,
identiques à ceux du puits du même écran, y compris leur grisage en début et en
fin de lecture.

### Raccourcis clavier globaux

La section **Raccourcis** (repliable) de la fenêtre permet de personnaliser
six actions accessibles par raccourci clavier global, y compris lorsque la
fenêtre est masquée ou qu'une autre application est au premier plan.

Raccourcis par défaut :

| Action                        | Raccourci par défaut |
| ------------------------------ | -------------------- |
| Revoir en cours                | Win+Maj+V            |
| Revoir précédentes             | Win+Maj+B            |
| Fond suivant                   | Win+Maj+N            |
| Fond précédent                 | Win+Maj+P            |
| Pause / Reprise                | Win+Maj+Espace       |
| Afficher / masquer la fenêtre  | Win+Maj+W            |

Pour modifier un raccourci : cocher les modificateurs souhaités (Ctrl, Alt, Maj,
Win), puis cliquer sur **Définir la touche** et appuyer sur la touche principale.
Le bouton **Réinitialiser les raccourcis** restaure les valeurs par défaut.

Si un raccourci ne peut pas être enregistré (combinaison déjà réservée par
Windows ou une autre application), il est signalé en rouge avec la mention
« déjà utilisé ». Choisir une autre combinaison résout le conflit. Les raccourcis
sont persistés dans `config.json` (champ `hotkeys`).

#### Cohabitation avec les logiciels audio (MAO)

Les valeurs par défaut utilisent volontairement Win+Maj : cette combinaison
est rarement prise par les raccourcis Ctrl/Alt habituels des logiciels audio
(DAW). Ces raccourcis sont enregistrés globalement via `RegisterHotKey`
(Windows) : ils ont priorité sur l'application au premier plan, y compris un
DAW en cours d'utilisation. En cas de conflit avec un logiciel audio, changer
la combinaison dans la section Raccourcis ci-dessus ; l'échec d'enregistrement
est signalé « déjà utilisé ».

### Arrière-plan et icône de zone de notification (tray)

L'application place une icône dans la zone de notification (systray) dès le
lancement.

- Fermer la fenêtre (bouton X) ou la réduire (minimize) ne quitte **pas**
  l'application : la fenêtre est simplement masquée et la rotation continue en
  arrière-plan.
- Un **double-clic** sur l'icône affiche la fenêtre.
- Un **clic droit** sur l'icône ouvre le menu tray :
  - **Vitral** (en-tête) : affiche la fenêtre.
  - **Démarrer / Arrêter** : démarre ou arrête la rotation.
  - **Fond suivant** : change immédiatement les fonds (zappe aussi la vidéo en cours).
  - **Fond précédent** : remonte la pile de la session (jusqu'à **5** fonds,
    du plus récent au plus ancien). Un sixième appui ne change rien et
    affiche « Aucun fond précédent ». **Fond suivant** pose un lot neuf ;
    le recul suivant ramène le fond qu'on vient de quitter. La pile n'est
    pas conservée après Quitter.
  - **Pause / Reprise** : suspend ou reprend la rotation automatique.
  - **Écran 1**, **Écran 2**, ... (un sous-menu par écran actif) : agit
    uniquement sur le fond actuellement affiché sur cet écran.
    - **Bannir / Débannir** : exclut ou réintègre ce fond de la rotation.
    - **Ajouter aux favoris / Retirer des favoris** : bascule ce fond dans le
      profil virtuel Favoris.
    - Les quatre sauts vidéo (**-10 min**, **-1 min**, **+1 min**, **+10 min**)
      n'apparaissent que si le fond courant de cet écran est une vidéo.
    - **Ouvrir** : ouvre le fichier dans la visionneuse par défaut de Windows.
    - Le sous-menu d'un écran qui n'affiche encore rien (démarrage, écran
      noir) est grisé.
  - **Profils** (sous-menu) : bascule le profil actif, ou **Jouer les favoris**.
  - **Écran noir / Quitter** : met tous les écrans au noir puis quitte.
  - **Quitter** : termine l'application.
- Afficher la fenêtre — par double-clic, par l'en-tête du menu, par le
  raccourci « Afficher / masquer la fenêtre », ou en relançant l'exécutable —
  la **remet dans la surface que vous aviez quittée** : vue compacte, vue
  étendue, ou page Paramètres **sur son onglet**. Le panneau de revue, lui, est
  fermé au masquage et n'est pas rouvert : il liste le lot en cours, qui a
  tourné entre-temps. Cette mémoire vit le temps de la session : après une
  relance de l'exécutable, l'application rouvre la vue compacte (ou la vue
  étendue si « Toujours démarrer en vue étendue » est cochée).
- Lancer l'exécutable avec l'argument `--tray` démarre l'application
  directement masquée (uniquement présente dans le tray, aucune fenêtre
  affichée).
- L'option « Lancer au démarrage de Windows » inscrit l'exécutable avec
  `--tray` : à chaque démarrage de session, l'application se lance masquée.

## Fonds d'ecran video

Les videos resident dans les memes dossiers surveilles que les images.
Extensions reconnues : mp4, webm, mkv, avi, mov.

Une seule video est lue a la fois (tous ecrans confondus). La lecture est
sans son.

La duree d'affichage d'une video est sa duree reelle de lecture : la rotation
attend la fin de la video, l'intervalle configure (`interval_secs`) ne
s'applique pas aux videos. Concretement, l'ecran portant une video est exclu
des lots appliques par l'intervalle tant que la video n'est pas terminee ;
des qu'elle se termine, l'ecran est remplace immediatement (sans attendre le
tick suivant) ; le minuteur d'intervalle des autres ecrans n'est pas modifie
(leur cadence reste inchangee).
Une video tres longue (plus longue que l'intervalle configure) occupe donc
son ecran jusqu'a sa fin naturelle ou jusqu'a une action manuelle : "Fond
suivant" (raccourci, tray ou bouton) ou un seek (+1 min / +10 min depuis le
menu tray).

La duree d'une video est obtenue aupres de Windows (propriete Shell, la meme
qui alimente la colonne "Duree" de l'Explorateur de fichiers). Pour certains
conteneurs (frequent avec mkv, webm ou avi sans pack de codecs installe), ou
sur un emplacement reseau, Windows ne connait pas cette duree. Dans ce cas,
les boutons +1 min / +10 min restent utilisables (le saut n'est simplement
plus borne pres de la fin, mpv s'arrete de lui-meme en fin de fichier) et la
lecture se termine normalement ; seul le grisage de ces boutons pres de la
fin de la video n'a pas lieu. Privilegier le format mp4, generalement reconnu
nativement, ou installer un gestionnaire de proprietes / pack de codecs pour
le conteneur concerne, resout ce point.

Le lecteur mpv.exe est fourni dans le zip de release (a cote de
vitral.exe). Le zip passe d'environ 2 Mo a environ 35 Mo.
Aucun telechargement supplementaire n'est necessaire.

En cas de compilation depuis les sources, placer un `mpv.exe` (build portable,
par exemple depuis les releases officielles mpv) dans le meme dossier que
`vitral.exe`. Sans lui, les videos sont simplement ignorees pour ce tour de
rotation (elles ne sont PAS marquees illisibles : des que `mpv.exe` est remis
en place, elles repartent au lot suivant sans avoir besoin de redemarrer
l'application) et un message "mpv.exe introuvable" reste affiche tant que la
condition tient (repose a chaque tentative). L'ecran qui aurait du recevoir
la video n'est pas noirci pour autant : il garde le fond qu'il affichait deja.
Les images continuent de tourner normalement.

Note de confiance : au premier lancement d'une video, l'application verifie
l'empreinte SHA256 du `mpv.exe` trouve a cote d'elle et la compare a une
empreinte de reference compilee dans `vitral.exe` au moment de la release.
Cette verification n'est jamais bloquante : la video se lance dans tous les
cas, quel que soit le resultat. C'est un signal, pas un verrou.

Quatre etats sont possibles : conforme (l'empreinte correspond), non
conforme (mpv.exe a ete remplace ; un avertissement visible s'affiche, la
video se lance quand meme), inconnu (compilation depuis les sources, aucune
empreinte de reference disponible, aucune alerte) et indisponible (echec de
lecture ou de calcul de l'empreinte). Cet etat se consulte dans la page
Parametres de l'application.

Le zip de release fournit aussi `mpv.exe.sha256`, au meme format que
`vitral.exe.sha256`, pour une verification manuelle.

### Si la video ne fonctionne pas

L'affichage video en fond de bureau repose sur un mecanisme non documente de
l'Explorateur Windows (fenetre WorkerW), avec un chemin dedie pour
Windows 11 24H2 et ulterieur. Une future mise a jour de Windows peut degrader
cette fonctionnalite sans prevenir. Dans ce cas :

- les fonds images continuent de fonctionner (API officielle IDesktopWallpaper) ;
- la video concernee est zappee ou remplacee par une image au tick suivant ;
- le fichier `diagnostic.log` (a cote de l'executable) aide a diagnostiquer.

Redemarrer l'Explorateur Windows (ou la session) resout la plupart des cas
transitoires.

## Checklist de test manuel

Ces points ne sont pas couverts par les tests automatiques (COM / GUI / multi-
écran) et doivent être vérifiés à la main :

- [ ] Sélection de plusieurs dossiers (ajout successif).
- [ ] Affichage correct de la liste des dossiers.
- [ ] Suppression d'un dossier de la liste.
- [ ] Démarrer puis Arrêter la rotation.
- [ ] Rafraîchir après ajout/retrait de fichiers dans un dossier.
- [ ] **Inclure les sous-dossiers** : cocher/décocher la case, vérifier que le
      total d'un dossier contenant des sous-dossiers d'images change en
      conséquence.
- [ ] **Recommencer grisé** : un dossier à 0 vue affiche le bouton
      « Recommencer » inactif (grisé) ; un dossier avec des vues l'affiche actif.
- [ ] Changement d'intervalle (y compris valeur < 1 s, qui doit être clampée).
- [ ] Comportement réel sur 1, 2 et 3 écrans (une image distincte par écran).
- [ ] Affichage FIT : image entière visible, centrée, mise à l'échelle.
- [ ] Lancement au démarrage : cocher la case, redémarrer la session Windows,
      vérifier que l'application se lance masquée dans le tray ; décocher,
      vérifier qu'elle ne se lance plus.
- [ ] Persistance : fermer puis rouvrir l'application, la config est conservée.
- [ ] **Revoir en cours** : ouvrir le panneau, vérifier numéro d'écran,
      résolution et nom de fichier pour chaque écran ; vérifier chemin complet
      au survol.
- [ ] **Revoir précédentes** : même vérification sur le lot précédent.
- [ ] **Ouvrir** : cliquer Ouvrir sur une image, vérifier qu'elle s'ouvre dans
      la visionneuse Windows par défaut sans que l'application décode l'image.
- [ ] **Bannir** : bannir une image du lot en cours, vérifier que l'écran
      reçoit immédiatement un remplacement et que l'image n'apparaît plus après
      Rafraîchir ; vérifier qu'elle est présente dans `config.json` (champ
      `banned`) et que le fichier source est intact.
- [ ] **Corbeille** : envoyer une image du lot en cours à la Corbeille, vérifier
      le remplacement automatique, puis restaurer depuis la Corbeille pour
      vérifier le caractère réversible.
- [ ] **Persistance des images bannies** : redémarrer l'application, rafraîchir ;
      les images bannies ne doivent pas réapparaître.
- [ ] **Raccourci Win+Maj+V (Revoir en cours)** : fenêtre active puis fenêtre
      masquée, le panneau de revue s'ouvre dans les deux cas.
- [ ] **Raccourci Win+Maj+B (Revoir précédentes)** : même test.
- [ ] **Raccourci Win+Maj+N (Fond suivant)** : les fonds changent immédiatement.
- [ ] **Raccourci Win+Maj+P (Fond précédent)** : après plusieurs rotations,
      cinq appuis montrent cinq fonds distincts (du plus récent au plus
      ancien) ; le sixième affiche « Aucun fond précédent » sans changer
      l'affichage. Fond suivant, puis un recul, ramène le fond qu'on vient
      de quitter.
- [ ] **Raccourci Win+Maj+Espace (Pause / Reprise)** : la rotation se suspend
      puis reprend.
- [ ] **Raccourci Win+Maj+W (Afficher / masquer la fenêtre)** : la fenêtre
      bascule entre visible et masquée dans le tray.
- [ ] **Changer un raccourci** : modifier les modificateurs et la touche
      principale dans la section Raccourcis, vérifier que le nouveau raccourci
      fonctionne et l'ancien non ; vérifier la persistance dans `config.json`.
- [ ] **Conflit signalé** : saisir une combinaison déjà réservée, vérifier
      l'affichage en rouge avec la mention « déjà utilisé ».
- [ ] **Réinitialiser les raccourcis** : cliquer le bouton, vérifier le retour
      aux valeurs par défaut.
- [ ] **X / minimize masquent la fenêtre** : fermer ou réduire la fenêtre,
      vérifier que l'icône tray est présente et que la rotation continue (les
      fonds changent à l'heure prévue).
- [ ] **Menu tray — Fond suivant** : vérifier le changement immédiat des fonds.
- [ ] **Menu tray — Fond précédent** : même comportement que Win+Maj+P
      (remontée de pile, pas un toggle −1).
- [ ] **Menu tray — Pause / Reprise** : vérifier la suspension et la reprise.
- [ ] **Menu tray — en-tête Vitral** : vérifier que la fenêtre revient au
      premier plan.
- [ ] **Restauration du dernier mode** : ouvrir Paramètres sur un onglet autre
      que Général, masquer (X), double-cliquer sur l'icône tray ; vérifier que
      Paramètres se rouvrent **sur le même onglet**. Répéter depuis la vue
      étendue, puis depuis la vue compacte (aucune différence perçue).
- [ ] **Revue non restaurée** : ouvrir le panneau de revue, masquer, réafficher ;
      vérifier que la revue est fermée et que la fenêtre a la largeur de son mode.
- [ ] **Menu tray — Quitter** : vérifier que l'application se termine
      complètement (icône disparaît, processus absent du Gestionnaire des tâches).
- [ ] **Argument `--tray`** : lancer `vitral.exe --tray`, vérifier
      qu'aucune fenêtre n'apparaît et que l'icône tray est présente.
- [ ] **Démarrage Windows masqué** : activer « Lancer au démarrage de Windows »,
      redémarrer la session, vérifier que l'application démarre uniquement dans
      le tray (aucune fenêtre).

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

- Scan récursif **optionnel** : par défaut les sous-dossiers sont inclus ;
  décocher « Inclure les sous-dossiers » limite le scan aux images directement
  contenues dans les dossiers listés.
- Le scan est ponctuel : les fichiers ajoutés/supprimés après le dernier scan ne
  sont pris en compte qu'au prochain **Rafraîchir** (ou redémarrage).
- S'il y a **plus d'écrans que d'images**, une même image peut apparaître sur
  plusieurs écrans dans un même lot.
- La rotation s'arrête une fois toutes les images vues : aucune image n'est
  reproposée tant que le cycle n'est pas réinitialisé (« Recommencer » ou « Tout
  réinitialiser le cycle ») ou qu'une nouvelle image n'apparaît dans un dossier.
- La vidéo en fond de bureau repose sur un comportement non documenté de
  l'Explorateur Windows (voir « Si la vidéo ne fonctionne pas ») : une mise à
  jour de Windows peut la dégrader sans affecter les fonds images.
- L'ancrage de la fenêtre (bas droite, au-dessus de la barre des tâches) est
  calculé sur la zone de travail de l'écran principal ; sur certaines
  topologies multi-écrans avec barre des tâches secondaire, la position peut
  être décalée.
- Développé et testé sur Windows 11 (y compris 24H2, qui dispose d'un chemin
  vidéo dédié). Windows 10 non testé.

## Licence

Distribué sous licence MIT. Voir le fichier [`LICENSE`](LICENSE) pour le texte
complet. Copyright (c) 2026 SaulDuarte.
