# Fonds d'ecran video

Date : 2026-07-09.
Taille : grand (scanner.rs, main.rs, wallpaper.rs, etat par ecran — prerequis P4 partiel).

## Contexte et objectif

Aujourd'hui le scan ne reconnait que sept extensions image (constante `EXTENSIONS` dans
`src/scanner.rs`) ; tout autre fichier — video incluse — tombe dans la branche "illisible"
et est exclu du cycle.

L'objectif est d'ajouter les videos a la rotation existante : une video est un fond anime,
sans son, sans moteur embarque. Ligne du projet : sobriete.

## Decisions de design

### 1. Lecteur externe : mpv

Lecteur retenu : mpv.exe portable (~30 Mo), confirme. Aucun decodeur ne sera compile dans
l'application.

Lancement :

```
mpv --wid=<HWND> --no-audio --no-osc --keep-open=no <chemin_video>
```

- `--wid=<HWND>` : handle de la fenetre fille cree dans le WorkerW (voir section 4).
- `--no-audio` : la video est toujours sans son, traitee comme un gif anime.
- `--no-osc` : pas d'interface de controle mpv visible.
- `--keep-open=no` : mpv quitte a la fin de la lecture ; la fin est detectee par la sortie
  du processus, sans IPC.

Codecs supportes nativement par mpv, sans dependance supplementaire : H.264, H.265/HEVC,
formats iPhone (.mov/.mp4 HEVC).

### 2. Hack WorkerW

Le rendu video derriere les icones du bureau repose sur le hack WorkerW :

1. Envoyer `SendMessage(Progman, 0x052C, 0, 0)` pour forcer Windows a creer la fenetre
   WorkerW intermediaire.
2. Enumerer les fenetres enfants de Progman jusqu'a trouver la premiere WorkerW qui a
   elle-meme un enfant SHELLDLL_DefView.
3. Creer une fenetre fille (ou utiliser le handle obtenu) et la donner a mpv via `--wid`.

Ce hack est fragile entre versions et builds de Windows (risque connu, voir section 9).

### 3. Regles de rotation

- **Une seule video a la fois, tous ecrans confondus.** Jamais deux processus mpv
  simultanement.
- Le tirage aleatoire est uniforme sur l'ensemble images + videos (une video est juste un
  fond anime). Si une video est deja en cours sur un ecran, les autres ecrans ne peuvent
  recevoir qu'une image a ce tick.
- La rotation d'images **continue normalement** sur les ecrans sans video pendant la lecture.
- La video est toujours montree **en entier**, meme si sa duree depasse l'intervalle de
  rotation. Tant que le processus mpv tourne, on ne touche pas a cet ecran au tick suivant.
- A la fin de la video (processus mpv sorti) : `show_solid_black` sur cet ecran (fond noir
  uni via l'API COM existante, pas de gel sur la derniere frame), puis l'ecran attend le
  **tick suivant** pour repasser a une image.

### 4. Affichage

La video occupe son ecran a son format optimal, **sans etirement**. Une video plus petite
que l'ecran est centree avec du noir autour. Une video a la resolution de l'ecran s'affiche
en plein ecran. Le parametrage de mise a l'echelle est pris en charge par mpv (comportement
par defaut de mpv sans `--video-zoom` ni `--panscan`).

### 5. Fichiers et scan

Pas de dossier dedie : les videos resident dans les **memes dossiers surveilles** que les
images.

Extensions video eligibles au scan (a ajouter dans la constante `EXTENSIONS` de
`src/scanner.rs`) :

```
mp4, webm, mkv, avi, mov
```

Les gif animes restent cote images, geres par le shell Windows comme aujourd'hui.

La fonction `is_image` (dans `src/scanner.rs`) devra etre renommee ou completee en
`is_media` pour reconnaitre les deux familles, ou bien une constante `VIDEO_EXTENSIONS`
distincte sera introduite pour permettre de distinguer une video d'une image apres le scan
(distinction necessaire pour choisir entre `set_wallpaper` et le lancement mpv).

### 6. Interactions avec l'existant

#### Pause, Ecran noir, Quit

Les actions `TrayAction::Pause`, `TrayAction::Blackout` et `TrayAction::Quit` (dispatches
dans `App::update`, lignes ~580-596 de `src/main.rs`) doivent **tuer le processus mpv**
avant toute autre operation. Meme exigence pour l'arret de la rotation (`running = false`).

#### Historique des vues

Une video est comptee dans `State::seen` exactement comme une image : elle incremente le
compteur vues/total, participe a la detection d'epuisement, et son chemin est persiste dans
`state.json` via `State::save`.

#### Ban et suppression

`self.ban(path, i, kind)` et `self.recycle(path, i, kind)` (appeles depuis le panneau de
revue, lignes ~744-749 de `src/main.rs`) doivent fonctionner sur une video exactement comme
sur une image. La suppression passe par `shellops::recycle(path)` (envoi en Corbeille).
Bannir une video en cours de lecture doit aussi tuer mpv.

#### Panneau de revue (Revoir en cours / Revoir precedentes)

La revue itere actuellement sur `current_batch` / `previous_batch` avec un indice par ecran
(lignes ~728-751 de `src/main.rs`). Elle suppose implicitement que chaque entree est une
image. Apres ce chantier, chaque entree peut etre une image ou une video ; la revue doit
afficher le bon label ("video" vs "image") et les boutons Ouvrir/Bannir/Corbeille doivent
fonctionner dans les deux cas.

La revue raisonne **par ecran** : l'indice `i` dans la boucle correspond a l'ecran `i + 1`.
Ce comportement est correct et doit etre conserve. La gestion multi-ecrans est un prerequis
de ce chantier (voir section 7).

### 7. Prerequis architecture : etat par ecran (P4 partiel)

Ce chantier rouvre **partiellement** P4 (gele au backlog 2026-07-02). Il necessite au
minimum un etat de rotation independant par ecran :

- Savoir quel ecran a actuellement une video (et le handle du processus mpv associe).
- Savoir si mpv est toujours en cours (poll du processus) ou si l'ecran est en attente de
  tick.
- Permettre au tick de sauter un ecran dont mpv tourne encore, tout en avancant les autres.

Cet etat par ecran est un **prerequis assure** de ce chantier (decision 2026-07-09). Il ne
sera pas traite comme un chantier separe : l'implementation de P4 minimal est incluse dans
le perimetre de ce chantier.

### 8. Hors perimetre

- Pas de son.
- Pas de playlist (lecture aleatoire unique, comme les images).
- Jamais deux videos simultanees.
- Pas de moteur video embarque.
- Pas de miniatures dans l'UI.
- Pas de controles de lecture (pause, avance, retour).

### 9. Risques connus

- **Hack WorkerW fragile.** Le SendMessage `0x052C` et la topologie Progman/WorkerW ne sont
  pas documentes par Microsoft et peuvent casser sur une mise a jour Windows (build majeur
  ou patch). Point d'echec a surveiller en priorite lors des tests.
- **Orchestration du processus mpv.** Crash mpv (video corrompue, codec manquant), processus
  zombie si le handle n'est pas ferme proprement, fin detectee avec un leger retard selon la
  frequence de poll.
- **Distribution de mpv.exe.** L'executable mpv.exe (~30 Mo) doit etre disponible a cote de
  l'exe de l'application. La modalite exacte (fourni dans le zip de release, telecharge a la
  demande, chemin configure par l'utilisateur) n'est **pas encore decidee** — c'est le seul
  point restant a trancher au moment de la redaction du plan d'implementation.

---

## Noms de code verifies dans les sources

Les noms suivants ont ete lus dans les fichiers sources avant redaction de cette spec :

| Symbole                   | Fichier              | Role                                                        |
|---------------------------|----------------------|-------------------------------------------------------------|
| `show_solid_black`        | src/wallpaper.rs:83  | Fond noir uni via `IDesktopWallpaper::Enable(false)`        |
| `restore_wallpaper`       | src/wallpaper.rs:93  | Reactive l'affichage apres un noir uni                      |
| `set_wallpaper`           | src/wallpaper.rs:59  | Applique une image sur un ecran donne (par index moniteur)  |
| `recycle`                 | src/shellops.rs:17   | Envoie un fichier en Corbeille via `SHFileOperationW`       |
| `open_in_viewer`          | src/shellops.rs:38   | Ouvre un fichier dans l'application associee                |
| `EXTENSIONS`              | src/scanner.rs:10    | Constante des extensions images eligibles au scan           |
| `is_image`                | src/scanner.rs:46    | Teste si un chemin a une extension reconnue                 |
| `scan_folders`            | src/scanner.rs:21    | Parcourt les dossiers et renvoie les chemins eligibles      |
| `State::seen`             | src/state.rs:15      | Historique persiste des chemins deja affiches               |
| `State::unreadable`       | src/state.rs:21      | Chemins que le shell n'a pas su appliquer                   |
| `TrayAction::Blackout`    | src/main.rs:588      | Appelle `show_solid_black` puis quitte                      |
| `TrayAction::Quit`        | src/main.rs:593      | Quitte sans passer en noir                                  |
| `TrayAction::Pause`       | src/main.rs:580      | Bascule `self.running`                                      |
| `apply_next`              | src/main.rs:382      | Tire le prochain lot et l'applique par ecran                |
| `current_batch`           | src/main.rs:87       | Lot actuellement affiche (un chemin par moniteur)           |
| `previous_batch`          | src/main.rs:89       | Lot precedemment affiche                                    |
