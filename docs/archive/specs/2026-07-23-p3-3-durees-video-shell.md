# P3-3 — Limite documentee des durees video non resolues par le Shell

Date : 2026-07-23. Chantier issu du backlog d'audit (`vitral_audit_synthesis.md`,
priorite P3 numero 3 : « Documenter la limitation eventuelle des durees video
non resolues par le Shell »).

Tache de documentation uniquement. Aucun fichier `.rs` modifie dans ce
chantier.

## Origine de la donnee

La duree d'un fichier video est lue par une seule fonction :
`src/shellops.rs:62`, `media_duration_secs(path: &Path) -> Option<u64>`. Elle
interroge la propriete Shell Windows `System.Media.Duration`
(`PKEY_Media_Duration`, `windows::Win32::Storage::EnhancedStorage`) sur un
`IShellItem2` obtenu via `SHCreateItemFromParsingName`. La valeur brute est un
nombre de 100 nanosecondes, convertie en secondes entieres. Le doc-comment de
la fonction (`src/shellops.rs:57-61`) est explicite : `None` en cas de fichier
absent, de format non reconnu, ou d'erreur COM.

Aucun decodage media n'a lieu dans le processus vitral pour obtenir cette
valeur : c'est le Shell Windows qui delegue la resolution de la propriete au
gestionnaire de proprietes (property handler) enregistre pour le type de
fichier. C'est le meme mecanisme que celui qui alimente la colonne « Duree »
de l'Explorateur de fichiers pour ce fichier.

## Cas ou la duree est indisponible

`None` est renvoye notamment dans les cas suivants (consequence directe du
mecanisme Shell decrit ci-dessus, non enumeres explicitement dans le code) :

- aucun gestionnaire de propriete n'est enregistre pour le conteneur video sur
  la machine — frequent pour `.mkv`, `.webm`, `.avi` sur une installation
  Windows sans pack de codecs / extension dediee ; les conteneurs `.mp4` sont
  en general resolus nativement par Windows ;
- fichier situe sur un emplacement reseau ou un systeme de fichiers virtuel ou
  le gestionnaire de propriete ne peut pas s'executer normalement ;
- toute autre erreur COM lors de la creation de l'`IShellItem2` ou de la
  lecture de la propriete (`GetUInt64` echoue).

Dans tous ces cas, `duration_secs` vaut `None` pour toute la duree de la
session video : c'est une valeur figee au moment du spawn
(`src/video.rs:314-347`, `VideoSession::spawn`, doc-comment
`src/video.rs:306-308` : « Stockee pour le watchdog (is_overdue). »), jamais
retentee en cours de lecture.

## Consequences observables cote comportement

Deux mecanismes de `src/video.rs` sont pilotes par `duration_secs` et
degradent silencieusement en son absence :

1. **Watchdog de fin de session.** `overdue(elapsed, duration_secs)`
   (`src/video.rs:218-223`) renvoie toujours `false` quand `duration_secs` vaut
   `None`, quel que soit le temps ecoule. Le doc-comment est explicite
   (`src/video.rs:213-215`) : « tuer une video dont on ignore la longueur
   risque d'interrompre une lecture valide, la securite prime sur la
   reactivite. » Avec une duree connue, ce watchdog se declenche si `elapsed`
   depasse `duree + WATCHDOG_MARGIN_SECS` (`src/video.rs:208`, valeur 30
   secondes). Sans duree, ce garde-fou est simplement absent : l'application
   n'a pas de reference pour juger une session anormalement longue et laisse
   mpv se terminer de lui-meme (detecte ensuite via `finished_success`,
   `src/video.rs:367-373`, qui interroge directement l'etat du processus, sans
   dependre de la duree).

2. **Bornage du seek de fin de video.** `seek_target(elapsed_secs, jump_secs,
   duration_secs)` (`src/video.rs:72-83`) renvoie immediatement
   `SeekCmd::Relative(jump_secs)` — le saut relatif tel quel, sans clamp — des
   que `duration_secs` vaut `None` (`src/video.rs:73-75`). Avec une duree
   connue, un saut qui depasserait `duree - SEEK_END_MARGIN_SECS`
   (`src/video.rs:48`, valeur 10 secondes) est transforme en seek absolu borne
   a cette limite, pour eviter de provoquer une fin anticipee de mpv
   (`src/video.rs:58-59`). Sans duree, ce bornage n'existe pas : les boutons
   +1 min / +10 min du menu tray envoient le saut relatif brut ; c'est ensuite
   mpv qui borne lui-meme la position a la fin reelle du fichier (commentaire
   `src/video.rs:32` : « Seeker au-dela de la fin termine simplement la video
   »). De meme, `seek_possible` (`src/video.rs:99-104`) considere toujours le
   saut permis quand la duree est inconnue (doc-comment `src/video.rs:98` :
   « Duree inconnue = saut permis (meme comportement best effort que le seek).
   »), donc l'UI ne grise jamais les boutons de saut dans ce cas.

## Ce qui reste garanti malgre l'absence de duree

- La rotation des fonds n'attend jamais la duree annoncee : elle attend la
  sortie effective du processus mpv, detectee par
  `finished_success`/`try_wait` (`src/video.rs:367-373`), un mecanisme
  independant de `duration_secs`. Une video sans duree connue se termine donc
  et libere son ecran normalement, exactement comme une video dont la duree
  est connue.
- La lecture et l'affichage de la video elle-meme ne sont pas affectes : la
  duree Shell n'intervient dans aucun chemin de decodage ou de rendu, elle
  sert uniquement au watchdog et au bornage des seeks decrits ci-dessus.
- Une action manuelle (« Fond suivant », ou un seek qui atteint la fin
  reelle du fichier laissee au bornage interne de mpv) reste toujours
  disponible pour sortir d'une video dont la duree est inconnue.

## Decision retenue

Documenter la limite plutot que d'ajouter une dependance de sondage de duree
(par exemple decoder les en-tetes du conteneur ou interroger mpv lui-meme pour
obtenir sa propre estimation de duree). Le projet ne decode aucun media dans
son propre processus — le meme principe que celui deja affiche en tete de
`src/shellops.rs:1-3` pour les images (« Aucune image n'est decodee cote
application ; le shell s'en charge. ») s'applique ici aux videos. Ajouter un
sondage de duree independant du Shell introduirait soit une dependance de
decodage supplementaire (parsing de conteneur, ou lancement d'un mpv
d'introspection avant lecture), soit une divergence possible entre la duree
mesuree et celle que mpv utilise reellement pour lire le fichier. Le
comportement degrade decrit ci-dessus (watchdog desactive, seek non borne,
reste fonctionnel) est deja sans danger pour l'utilisateur : aucune session ne
reste bloquee indefiniment (le processus mpv se termine de lui-meme et
`finished_success` le detecte), et aucune fonctionnalite de lecture n'est
perdue. La documentation de cette limite (present document et README) est
donc jugee suffisante.

## Verification manuelle (non automatisable)

- Lire une video `.mp4` : duree resolue, watchdog et bornage de seek actifs
  aux valeurs attendues.
- Lire une video `.mkv` ou `.webm` sur une machine sans gestionnaire de
  propriete enregistre pour ce conteneur (verifier au prealable dans les
  proprietes du fichier via l'Explorateur : colonne Duree vide) : `duration_secs()`
  (`src/video.rs:400-402`) doit renvoyer `None` dans le journal de diagnostic,
  les boutons +1 min / +10 min restent actifs sans grisage, et la video se
  termine et tourne normalement en fin de lecture.
