# Mode d'emploi

Vitral tourne sur Windows 11. L'accueil du dépôt, le téléchargement et la
vérification SHA256 sont dans le [README](../README.md).

Le binaire de la release **v0.20.0** (2026-09-09) ne contient pas tout ce qui
est décrit ici. L'interface Moderne et ses couleurs, l'écran de veille, le gel par
écran, le mode hors favoris, le contrôle local, l'accrochage à la barre, la
corbeille et l'étoile du menu de notification, et « Tout recommencer » sont dans le code de `main`. Les obtenir demande de
compiler le dépôt.

## Compiler

Depuis la racine du dépôt, après
`rustup default stable-x86_64-pc-windows-msvc` :

```powershell
cargo build --release
```

Binaire : `target/release/vitral.exe`. Le build recopie le même fichier en
`target/release/vitral.scr` (écran de veille Windows). Cette copie passe par
`tools/rustc_wrapper.exe`, déclaré dans `.cargo/config.toml`. S'il manque, le
recompiler une fois :

```powershell
rustc --edition 2021 -O -o tools/rustc_wrapper.exe tools/rustc_wrapper_bin.rs
```

`tools/rustc_wrapper.exe` est un outil local. Il ne se commit pas.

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
utilisateur (ajout ou suppression de dossier, modification d'intervalle, etc.).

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

**Paramètres → Avancé** expose quatre réglages ou diagnostics auparavant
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
le fichier `diagnostic.log` se lit avec un éditeur de texte ou la visionneuse
associée, ouverte depuis le bouton de la bande DIAGNOSTIC. Cette bande
affiche le chemin réel du journal. Il est écrit à côté de l'exécutable si
ce dossier est inscriptible, sinon dans `%APPDATA%\Vitral\diagnostic.log`.
`config.json` et `state.json` restent dans `%APPDATA%\Vitral`.

Structure :

| Champ           | Type              | Description                                                                                            |
| --------------- | ----------------- | ------------------------------------------------------------------------------------------------------ |
| `folders`       | liste de chemins  | Dossiers sources scannés (sous-dossiers inclus si `recursive` est vrai).                                |
| `interval_secs` | entier (secondes) | Intervalle de rotation. Minimum 1 s (clampé).                                                         |
| `banned`        | liste de chemins  | Images exclues durablement de la rotation (fichiers non supprimés). Absent => liste vide.             |
| `hotkeys`       | objet (8 champs)  | Combinaisons de touches des huit actions (`review_current`, `review_previous`, `next`, `previous`, `pause`, `window`, `favorite`, `ban`). Absent => valeurs par défaut. |
| `recursive`     | booléen           | Inclure les sous-dossiers lors du scan. Absent => vrai (récursif).                                      |

Exemple (voir aussi `config.example.json`) :

```json
{
  "folders": [
    "C:\\Users\\Public\\Pictures\\Wallpapers",
    "D:\\Images\\Fonds"
  ],
  "interval_secs": 600
}
```

Au chargement, un `interval_secs` inférieur à 1 est automatiquement ramené à 1.

## Lancement

Plusieurs options, de la plus simple à la plus automatique :

- **Double-clic** sur `vitral.exe` (en release : `target\release\vitral.exe`).
- **Raccourci** : créer un raccourci vers cet exécutable (Bureau, menu Démarrer
  ou barre des tâches). Exemple PowerShell créant un raccourci sur le Bureau :

  ```powershell
  $exe = (Resolve-Path "target\release\vitral.exe").Path
  $lnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Vitral.lnk'
  $sc = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
  $sc.TargetPath = $exe; $sc.WorkingDirectory = (Split-Path $exe); $sc.Save()
  ```

- **Au démarrage de Windows** : cocher la case dédiée dans l'application
  (voir « Prise en main »). L'application se lancera masquée dans la zone de
  notification.
- **Démarrage masqué** : lancer avec l'argument `--tray` pour démarrer
  directement en arrière-plan, sans afficher la fenêtre.

Le raccourci et l'option « démarrage » pointent vers le chemin exact de
l'exécutable. Pour une installation pérenne, copier `vitral.exe` (et
`vitral.scr` si l'écran de veille est utilisé) dans un dossier stable (par
exemple `%LOCALAPPDATA%\Vitral\`) avant de créer le raccourci ou d'activer le
lancement au démarrage. Un raccourci `.lnk` n'est pas mis à jour tout seul :
après un `cargo clean` ou un déplacement, il faut le recréer. Au lancement,
si la valeur de registre Run « Vitral » existe déjà, Vitral la réécrit vers
l'exécutable courant avec `--tray`. Il ne crée pas cette valeur s'il n'était
pas inscrit. Si `SCRNSAVE.EXE` désigne un fichier nommé `vitral.scr`, ce
chemin est réécrit vers le `vitral.scr` courant. Un autre écran de veille
n'est pas modifié.

Vitral gère lui-même le fond d'écran. Si un autre outil de rotation (par
exemple « John's Background Switcher ») tourne en même temps, les deux se
disputent le contrôle et le mode d'affichage. Fermer l'autre outil pour
laisser Vitral agir.

**Choisir l'interface.** Paramètres → Général → « Interface », ou le menu de
l'icône tray, passe de Legacy à Moderne et retour, sans toucher à la rotation.
Une nouvelle installation s'ouvre en Moderne ; une installation existante garde
Legacy.
Pour un essai sans rien enregistrer : `vitral.exe --moderne` ou
`vitral.exe --legacy`. Ces arguments sont ignorés si Vitral tourne déjà.

**Couleurs de Moderne.** Paramètres → Général → Thème → « Perso » : cliquer
un des six modèles, ou choisir soi-même un fond et une couleur principale, en
partant d'un modèle ou non. Un modèle ne fait pas perdre vos couleurs : elles
restent proposées au bout de la rangée. Clair, Sombre ou Auto remettent les couleurs
d'origine sans oublier les vôtres.

Dans Moderne, chaque écran a sa voie. L'icône dossier ouvre l'historique de
l'écran, les favoris ou un fichier ; rien ne change avant « Poser ». Le fond
posé tient un intervalle complet, puis la rotation reprend. Le bouton suivant
de la voie ne fait avancer que cet écran.

## Prise en main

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
- **Tout recommencer** : dans l'onglet Dossiers, à côté de **Tout supprimer**,
  avec une confirmation.
- **Liste des dossiers** : chaque entrée a un bouton de suppression. La
  suppression sauvegarde `config.json`.
- **Intervalle (s)** : champ texte ; la valeur est appliquée à la perte de
  focus, ramenée au minimum (1 s) si besoin, puis sauvegardée.
- **Démarrer / Arrêter** : démarre la rotation (applique immédiatement un
  premier lot, puis change à chaque intervalle) ou l'arrête. Au premier
  démarrage, un scan est lancé si aucune liste n'existe encore.
- **STOP** : tant que l'écran est noir, seuls STOP (pour désarmer) et Arrêter
  changent l'état. Les changements de fond, la pause, le tick d'intervalle et
  les puits sont verrouillés. Un second STOP reprend le lot.
- **Lancer au démarrage de Windows** : case à cocher. Activée, elle inscrit
  l'exécutable courant dans la clé de registre `HKCU\...\Run` avec l'argument
  `--tray` (l'application démarrera masquée) ; désactivée, elle retire l'entrée.
  L'état affiché reflète le contenu réel du registre. Si cette valeur existe
  déjà, le lancement suivant la réécrit vers l'exécutable courant, toujours
  avec `--tray`. Une valeur absente n'est pas créée.
- **Hors favoris** : exclusif de « Jouer les favoris ». Le scan laisse de côté
  les favoris. La case, le libellé de la vue compacte, le menu de notification
  et `config.json` suivent le même état.
- **Accrocher la fenêtre à la barre** : case dans Paramètres, bande des écrans,
  cochée par défaut. La fenêtre se colle à la tranche de la barre des tâches
  (haut, bas, gauche ou droite). Décochée, elle revient au coin bas-droit.
- **Écran de veille Windows** : case de la bande système, à côté du démarrage.
  Décochée par défaut. Cochée, elle désigne `vitral.scr` (à côté de
  `vitral.exe`) comme écran de veille de la session
  (`HKCU\Control Panel\Desktop`, valeurs `SCRNSAVE.EXE` et `ScreenSaveActive`).
  Décochée, elle retire cette désignation seulement si Windows lance déjà
  Vitral. Un autre écran de veille déjà choisi n'est pas écrasé par une case
  laissée décochée. Rien n'est écrit à l'installation. Si `vitral.scr` est
  absent, la case revient à l'état réel et la ligne de statut signale l'erreur.
  Si `SCRNSAVE.EXE` désigne déjà un fichier nommé `vitral.scr` (ancien
  dossier), le lancement de l'exécutable courant réécrit ce chemin. Un autre
  écran de veille n'est pas touché, et cette réécriture n'allume ni n'éteint
  la veille.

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
- **Barre de statut** : nombre d'écrans et d'images, état de la dernière
  action. En vue compacte, les messages de statut s'affichent dans cette
  bande (pas sur une rangée à part) et la hauteur de la bande ne change pas.

Les images sont affichées en mode FIT : mises à l'échelle de l'écran en
conservant leur ratio, centrées (des bandes peuvent apparaître si le ratio de
l'image diffère de celui de l'écran).

### Gel par écran

Une fenêtre maximisée ou en plein écran arrête la rotation et la vidéo de
cet écran seulement. Le bureau, le calque Cursor et le clavier tactile ne
déclenchent pas ce gel. Les autres écrans continuent. Ce gel est actif par
défaut ; la case **Mettre en pause si une application est en plein écran**
(Paramètres, Général, bande SYSTÈME) le désactive.

Flux typique : ajouter un ou plusieurs dossiers, vérifier le nombre d'images
trouvé, régler l'intervalle, puis Démarrer.

## Revue et nettoyage des fonds par écran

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

## Raccourcis clavier globaux

La section **Raccourcis** de la fenêtre permet de personnaliser huit actions
accessibles par raccourci clavier global, y compris lorsque la fenêtre est
masquée ou qu'une autre application est au premier plan.

Raccourcis par défaut :

| Action                        | Raccourci par défaut |
| ------------------------------ | -------------------- |
| Revoir en cours                | Win+Maj+V            |
| Revoir précédentes             | Win+Maj+B            |
| Fond suivant                   | Win+Maj+N            |
| Fond précédent                 | Win+Maj+P            |
| Pause / Reprise                | Win+Maj+Espace       |
| Afficher / masquer la fenêtre  | Win+Maj+W            |
| Favori                         | Win+Maj+G            |
| Bannir                         | Win+Maj+X            |

Favori bascule le favori du fond sous le curseur. Bannir bannit ou débannit
le fond sous le curseur.

Pour modifier un raccourci : cocher les modificateurs souhaités (Ctrl, Alt, Maj,
Win), puis cliquer sur **Définir la touche** et appuyer sur la touche principale.
Le bouton **Réinitialiser les raccourcis** restaure les valeurs par défaut.

Si un raccourci ne peut pas être enregistré (combinaison déjà réservée par
Windows ou une autre application), il est signalé en rouge avec la mention
« déjà utilisé ». Choisir une autre combinaison résout le conflit. Les raccourcis
sont persistés dans `config.json` (champ `hotkeys`).

### Cohabitation avec les logiciels audio (MAO)

Les valeurs par défaut utilisent volontairement Win+Maj : cette combinaison
est rarement prise par les raccourcis Ctrl/Alt habituels des logiciels audio
(DAW). Ces raccourcis sont enregistrés globalement via `RegisterHotKey`
(Windows) : ils ont priorité sur l'application au premier plan, y compris un
DAW en cours d'utilisation. En cas de conflit avec un logiciel audio, changer
la combinaison dans la section Raccourcis ; l'échec d'enregistrement est
signalé « déjà utilisé ».

## Arrière-plan et icône de zone de notification

L'application place une icône dans la zone de notification dès le lancement.

- Fermer la fenêtre (bouton X) ou la réduire ne quitte **pas** l'application :
  la fenêtre est masquée et la rotation continue en arrière-plan.
- Un **clic gauche** sur l'icône ouvre un petit panneau : le fond de chaque
  écran et les mêmes actions que son sous-menu. Un clic ailleurs ou Échap le
  ferme.
- Un **double-clic** sur l'icône affiche la fenêtre.
- Un **clic droit** sur l'icône ouvre le menu :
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
    uniquement sur le fond actuellement affiché sur cet écran. Une étoile
    précède le nom lorsque ce fond est un favori.
    - **Bannir / Débannir** : exclut ou réintègre ce fond de la rotation.
    - **Ajouter aux favoris / Retirer des favoris** : bascule ce fond dans le
      profil virtuel Favoris.
    - Les quatre sauts vidéo (**-10 min**, **-1 min**, **+1 min**, **+10 min**)
      n'apparaissent que si le fond courant de cet écran est une vidéo.
    - **Corbeille** : envoie le fond courant à la Corbeille Windows. L'entrée
      est juste avant Ouvrir.
    - **Ouvrir** : ouvre le fichier dans la visionneuse par défaut de Windows.
    - Le sous-menu d'un écran qui n'affiche encore rien (démarrage, écran
      noir) est grisé.
  - **Profils** (sous-menu) : bascule le profil actif, **Jouer les favoris**,
    ou **Hors favoris** (les deux derniers s'excluent).
  - **Écran noir / Quitter** : met tous les écrans au noir puis quitte.
  - **Quitter** : termine l'application.
  - **Interface** (sous-menu) : passe de Legacy à Moderne et retour.
- Afficher la fenêtre — par double-clic, par l'en-tête du menu, par le
  raccourci « Afficher / masquer la fenêtre », ou en relançant l'exécutable —
  la **remet dans la surface que vous aviez quittée** : vue compacte, vue
  étendue, ou page Paramètres **sur son onglet**. Le panneau de revue, lui, est
  fermé au masquage et n'est pas rouvert : il liste le lot en cours, qui a
  tourné entre-temps. Cette mémoire vit le temps de la session : après une
  relance de l'exécutable, l'application rouvre la vue compacte (ou la vue
  étendue si « Toujours démarrer en vue étendue » est cochée).
- Lancer l'exécutable avec l'argument `--tray` démarre l'application
  directement masquée (uniquement présente dans la zone de notification,
  aucune fenêtre affichée).
- L'option « Lancer au démarrage de Windows » inscrit l'exécutable avec
  `--tray` : à chaque démarrage de session, l'application se lance masquée.

## Contrôle sur la même machine

Vitral expose un canal local pour le même utilisateur Windows et la même
session. Ce n'est pas une API accessible depuis Internet. Si le canal ne
démarre pas, l'application reste utilisable à la souris et au clavier. Les
commandes sont listées dans [AGENTS.md](../AGENTS.md). Chacune laisse une ligne
dans `%APPDATA%\Vitral\acp-audit.jsonl`, sans nom de fichier ni de dossier.

## Fonds d'écran vidéo

Les vidéos résident dans les mêmes dossiers que les images.
Extensions reconnues : mp4, webm, mkv, avi, mov.

Par défaut, une seule vidéo est lue à la fois, tous écrans confondus. La case
**Plusieurs vidéos simultanées** (Paramètres, Général, bande SYSTÈME) en permet
une par écran. La lecture est sans son.

La durée d'affichage d'une vidéo est sa durée réelle de lecture : la rotation
attend la fin de la vidéo, l'intervalle configuré (`interval_secs`) ne
s'applique pas aux vidéos. Concrètement, l'écran portant une vidéo est exclu
des lots appliqués par l'intervalle tant que la vidéo n'est pas terminée ;
dès qu'elle se termine, l'écran est remplacé immédiatement (sans attendre le
tick suivant). Les autres écrans gardent leur fond, et le minuteur, commun à tous
les écrans, repart pour un intervalle complet.
Une vidéo très longue (plus longue que l'intervalle configuré) occupe donc
son écran jusqu'à sa fin naturelle ou jusqu'à une action manuelle : « Fond
suivant » (raccourci, menu de notification ou bouton) ou un saut (+1 min /
+10 min depuis le menu).

La durée d'une vidéo est obtenue auprès de Windows (propriété Shell, la même
qui alimente la colonne « Durée » de l'Explorateur de fichiers). Pour certains
conteneurs (fréquent avec mkv, webm ou avi sans pack de codecs installé), ou
sur un emplacement réseau, Windows ne connaît pas cette durée. Dans ce cas,
les boutons +1 min / +10 min restent utilisables (le saut n'est simplement
plus borné près de la fin, mpv s'arrête de lui-même en fin de fichier) et la
lecture se termine normalement ; seul le grisage de ces boutons près de la
fin de la vidéo n'a pas lieu. Privilégier le format mp4, généralement reconnu
nativement, ou installer un gestionnaire de propriétés / pack de codecs pour
le conteneur concerné, résout ce point.

Le lecteur `mpv.exe` est fourni dans le zip de release (à côté de
`vitral.exe`). Ce zip contient `vitral.exe`, `vitral.scr`, `mpv.exe`,
les empreintes SHA256, LICENSE, les notices des tiers, les licences des
bibliothèques Rust et le texte de la GPL.
Aucun téléchargement supplémentaire n'est nécessaire.

En cas de compilation depuis les sources, placer un `mpv.exe` (build portable,
par exemple depuis les releases officielles mpv) dans le même dossier que
`vitral.exe`. Sans lui, les vidéos sont simplement ignorées pour ce tour de
rotation (elles ne sont pas marquées illisibles : dès que `mpv.exe` est remis
en place, elles repartent au lot suivant sans avoir besoin de redémarrer
l'application) et un message « mpv.exe introuvable » reste affiché tant que la
condition tient (reposé à chaque tentative). L'écran qui aurait dû recevoir
la vidéo n'est pas noirci pour autant : il garde le fond qu'il affichait déjà.
Les images continuent de tourner normalement.

Note de confiance : au premier lancement d'une vidéo, l'application vérifie
l'empreinte SHA256 du `mpv.exe` trouvé à côté d'elle et la compare à une
empreinte de référence compilée dans `vitral.exe` au moment de la release.
Cette vérification n'est jamais bloquante : la vidéo se lance dans tous les
cas, quel que soit le résultat. C'est un signal, pas un verrou.

Quatre états sont possibles : conforme (l'empreinte correspond), non
conforme (`mpv.exe` a été remplacé ; un avertissement visible s'affiche, la
vidéo se lance quand même), inconnu (compilation depuis les sources, aucune
empreinte de référence disponible, aucune alerte) et indisponible (échec de
lecture ou de calcul de l'empreinte). Cet état se consulte dans la page
Paramètres de l'application.

Le zip de release fournit aussi `mpv.exe.sha256`, au même format que
`vitral.exe.sha256`, pour une vérification manuelle.

### Si la vidéo ne fonctionne pas

L'affichage vidéo en fond de bureau repose sur un mécanisme non documenté de
l'Explorateur Windows (fenêtre WorkerW), avec un chemin dédié pour
Windows 11 24H2 et ultérieur. Une future mise à jour de Windows peut dégrader
cette fonctionnalité sans prévenir. Dans ce cas :

- les fonds images continuent de fonctionner (API officielle IDesktopWallpaper) ;
- la vidéo concernée est zappée ou remplacée par une image au tick suivant ;
- le fichier `diagnostic.log` aide à diagnostiquer. La bande DIAGNOSTIC
  affiche son chemin réel : à côté de l'exécutable si ce dossier est
  inscriptible, sinon `%APPDATA%\Vitral\diagnostic.log`.

Redémarrer l'Explorateur Windows (ou la session) résout la plupart des cas
transitoires.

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
- Le scan est ponctuel : les fichiers ajoutés ou supprimés après le dernier
  scan ne sont pris en compte qu'au prochain **Rafraîchir** (ou redémarrage).
- S'il y a **plus d'écrans que d'images**, une même image peut apparaître sur
  plusieurs écrans dans un même lot.
- La rotation s'arrête une fois toutes les images vues : aucune image n'est
  reproposée tant que le cycle n'est pas réinitialisé (« Recommencer », « Tout
  réinitialiser le cycle » ou « Tout recommencer ») ou qu'une nouvelle image
  n'apparaît dans un dossier.
- La vidéo en fond de bureau repose sur un comportement non documenté de
  l'Explorateur Windows (voir « Si la vidéo ne fonctionne pas ») : une mise à
  jour de Windows peut la dégrader sans affecter les fonds images.
- La position de la fenêtre suit la barre des tâches lorsque « Accrocher la
  fenêtre à la barre » est coché, et le coin bas-droit de la zone de travail
  de l'écran principal lorsque la case est décochée. Sur certaines topologies
  multi-écrans avec une barre secondaire, la position peut être décalée.
- Développé et testé sur Windows 11 (y compris 24H2, qui dispose d'un chemin
  vidéo dédié). Windows 10 n'est pas testé.
