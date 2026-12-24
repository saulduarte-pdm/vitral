# Multi-videos : au plus une video par ecran

Date : 2026-07-10.
Branche : multi-videos.
Taille : moyenne (main.rs, config.rs, workerw.rs impactes ; video.rs inchange hors tests).

---

## 1. Comportement actuel

### Champ de supervision de la session video

`App` (src/main.rs:129-130) contient un unique champ :

```
video: Option<video::VideoSession>,
```

Le commentaire explicite l'invariant : "Une seule session peut etre active a la fois
(une video par rotation)."

### Tirage : plan_batch

`plan_batch` (src/main.rs:202-238) recoit un booleen `video_active: bool` (ligne 207).
La logique interne (ligne 226) refuse tout chemin video des que `video_active` est vrai
OU qu'une video est deja dans le lot en cours de construction (`video_in_lot`).
Les videos refusees sont differees via `defer()`.

### Detection de fin et application du lot : apply_next

`apply_next` (src/main.rs:503) :

1. Ligne 521 : sonde `self.video.as_mut().and_then(|v| v.finished_success())` pour
   detecter la fin de mpv.
2. Ligne 541 : construit `video_ecran: Option<usize>` = indice de l'ecran portant la
   video active.
3. Ligne 542 : exclut cet ecran du lot du tick courant.
4. Ligne 552 : calcule `video_active = self.video.is_some()` et le passe a `plan_batch`.
5. Lignes 609-631 : un seul `self.video = Some(session)` peut etre ecrit par lot.

### Destruction de la session

`kill_active_video` (src/main.rs:466-470) : `self.video.take()` + `v.kill()`.
Appelee par : Fond suivant (ligne 798), mise en pause (ligne 804), ban (ligne 757),
recyclage (ligne 813).

### Hook WinEvent

`RAISE_TARGET: AtomicIsize` (src/workerw.rs:241) memorise le HWND d'une seule fenetre
hote a re-raiser. `install_raise_hook` (src/workerw.rs:305) ecrit dans cet atomique et
renvoie un `RaiseHook` dont le `Drop` remet l'atomique a 0 (src/workerw.rs:288-294).
`VideoSession::hook: Option<RaiseHook>` (src/video.rs:84) est unique par session.

### Interface et configuration

Pas de case "multi-videos" dans la config actuelle. `setting_checkbox` est un helper
(src/ds/widgets.rs:51-53) utilise par exemple pour "Inclure les sous-dossiers"
(src/main.rs:1289) : il prend `&mut bool` et renvoie `true` si la valeur a change ;
l'appelant declenche `persist()` en consequence.

---

## 2. Comportement cible

### Semantique de la case

**Libelle propose** : "Plusieurs videos simultanees (au plus une par ecran)"

La case est `false` par defaut. Quand elle est decochee, le comportement est
identique a aujourd'hui : une seule video au total, quel que soit le nombre d'ecrans.
Quand elle est cochee, le moteur peut lancer **au plus une video par ecran** ; le nombre
maximum de videos actives est egal au nombre de moniteurs detectes au tick courant.

### Position dans les reglages

A inserer apres la case "Inclure les sous-dossiers" (src/main.rs:1289), dans le panneau
central, avant le separateur et le label de statut de bas de panneau.

### Regle d'attribution

Un ecran ne peut recevoir qu'une video a la fois. Si un ecran porte deja une video
active, il est exclu du lot du tick courant, exactement comme aujourd'hui.

La contrainte globale devient : le nombre de slots video libres = nombre d'ecrans -
nombre de videos actives. `plan_batch` accepte une video par ecran du lot tant que ce
quota n'est pas atteint.

### Cas du decochage en cours de lecture

Si l'utilisateur decoche la case alors que plusieurs videos sont en cours, les sessions
actives **finissent normalement**. La contrainte "1 video max au total" ne s'applique
qu'aux nouveaux tirages (prochain `apply_next`). Ce choix est delibere pour la
simplicite : il evite de tuer des sessions en cours sur une action UI, ce qui
surprendrait l'utilisateur. Les videos en cours sont donc tolerees au-dela du quota
jusqu'a leur fin naturelle ; le quota redevient actif au tick suivant.

Decision utilisateur (2026-07-10) : l'UI ne signale PAS cet etat transitoire
(sobriete ; il se resorbe seul au fil des fins de video, aucun code UI dedie).

---

## 3. Changement de donnees

### Nouveau champ Config

Ajouter dans `src/config.rs`, struct `Config` (ligne 67), apres `folder_sort` :

```rust
/// Autorise jusqu'a une video par ecran (defaut : false = une video au total).
#[serde(default)]
pub multi_videos: bool,
```

Le `#[serde(default)]` suffit car `bool` implemente `Default` avec la valeur `false`.
Les configs existantes qui ne contiennent pas le champ seront deserialisees avec
`multi_videos = false`, ce qui est exactement le comportement actuel : aucune regression
pour les utilisateurs existants. Aucune fonction `default_multi_videos()` n'est
necessaire (contrairement a `default_recursive` qui doit renvoyer `true`).

La valeur `false` implique egalement qu'il ne faut pas modifier `Config::default()`
(la valeur `false` est deja le defaut de `bool`), ni les tests de round-trip existants
(le nouveau champ sera serialise dans les configs ecrites apres mise a jour, mais les
tests qui omettent le champ continueront de migrer vers `false` correctement).

---

## 4. Generalisation de l'etat video

### 4.1 Remplacement du champ

```
// avant
video: Option<video::VideoSession>,

// apres
videos: Vec<video::VideoSession>,
```

La semantique "aucune session" est representee par un `Vec` vide. Le commentaire du
champ devient : "Sessions video actives (au plus une par ecran ; vide si aucune video
ne tourne)."

### 4.2 apply_next

#### Detection de fin par session

Remplacer la sonde unique (src/main.rs:521-537) par une iteration sur `self.videos` :
pour chaque session dont `finished_success()` renvoie `Some(ok)`, traiter la fin
(unreadable si `failed_fast`, puis retrait du Vec). L'ordre d'iteration n'importe pas.
Apres le balayage, `self.videos` ne contient plus que les sessions encore actives.

#### Ecrans exclus

`video_ecran: Option<usize>` (src/main.rs:541) devient une collection :

```rust
let ecrans_video: HashSet<usize> = self.videos.iter().map(|v| v.screen).collect();
let screens: Vec<usize> = (0..n)
    .filter(|i| !ecrans_video.contains(i))
    .collect();
```

#### Spawn multiple dans un lot

La boucle d'application du lot (src/main.rs:602-666) peut maintenant pousser plusieurs
sessions dans `self.videos`. Remplacer `self.video = Some(session)` par
`self.videos.push(session)`. Il ne peut y avoir qu'un seul spawn video par ecran dans
un meme lot (garanti par `plan_batch` qui refuse deux videos pour le meme ecran, voir 4.3).

#### Lot vide et detection d'epuisement

La garde "video active" (src/main.rs:586-593) devient `self.videos.is_empty()` a la
place de `self.video.is_none()`.

### 4.3 plan_batch : capacite au lieu de booleen

Remplacer la signature :

```rust
fn plan_batch(
    draw: &mut dyn FnMut() -> Option<PathBuf>,
    defer: &mut dyn FnMut(PathBuf),
    is_video: &dyn Fn(&Path) -> bool,
    screens: &[usize],
    video_active: bool,       // <-- a retirer
) -> Vec<(usize, PathBuf)>
```

par :

```rust
fn plan_batch(
    draw: &mut dyn FnMut() -> Option<PathBuf>,
    defer: &mut dyn FnMut(PathBuf),
    is_video: &dyn Fn(&Path) -> bool,
    screens: &[usize],
    slots_video: usize,       // nombre de slots video encore disponibles
) -> Vec<(usize, PathBuf)>
```

`slots_video` est calcule dans `apply_next` avant l'appel :

```rust
let slots_video = if self.config.multi_videos {
    // Au plus un slot video par ecran du lot (screens est deja filtre).
    screens.len()
} else {
    // Comportement original : zero slot si une video tourne, un sinon.
    if self.videos.is_empty() { 1 } else { 0 }
};
```

A l'interieur de `plan_batch`, remplacer `video_in_lot: bool` par
`slots_restants: usize = slots_video`. Quand un chemin video est accepte,
`slots_restants -= 1`. La condition de refus devient :
`is_video(&chemin) && slots_restants == 0`.

Invariant important : `plan_batch` n'attribue jamais deux videos au meme ecran.
Cet invariant est respecte car les `screens` recus sont disjoints (un indice par
ecran distinct) et la boucle externe itere une fois par ecran.

### 4.4 kill_active_video

Renommer en `kill_all_videos` ou generaliser avec un parametre optionnel d'ecran.
Deux variantes necessaires :

- `kill_all_videos()` : tue toutes les sessions (utilisee pour pause, quit, Fond suivant
  global, ecran noir global).
- `kill_video_on_screen(screen: usize)` : tue la session sur un ecran donne si elle
  existe (utilisee pour ban et recyclage d'une video sur un ecran precis).

Implementer `kill_video_on_screen` par une recherche dans `self.videos` sur `v.screen`,
`swap_remove` si trouvee, puis `v.kill()`.

### 4.5 Pause, ecran noir, quitter

Tous les sites qui appellent `kill_active_video` aujourd'hui (src/main.rs:537, 798, 804)
doivent appeler `kill_all_videos`. Le comportement est identique en mode "1 video max"
(un seul element dans le Vec au plus) et correct en mode multi-videos.

### 4.6 Ban et recyclage

`ban` (src/main.rs:756-774) : la garde `self.video.as_ref().map(|v| v.path == path)`
(src/main.rs:757) doit etre remplacee par une recherche dans `self.videos` sur le
chemin. Appeler `kill_video_on_screen(ecran_trouve)` si une session correspondante
existe.

`recycle` (src/main.rs:812-828) : meme changement, meme ligne de garde a adapter
(src/main.rs:813).

### 4.7 Revue par ecran

`review_label` (src/main.rs:245) et la boucle de revue qui itere sur `current_batch`
par indice d'ecran n'ont pas besoin de connaitre le Vec de sessions. L'information
"est-ce une video" est portee par le chemin via `scanner::is_video(path)`, ce qui est
deja le cas. Aucun changement necessaire dans la logique de revue.

Le comptage `seen` (src/main.rs:742) : une video est ajoutee a `self.seen` exactement
une fois, au moment du spawn reussi (src/main.rs:614). Ce comportement est inchange.

### 4.8 Correction associee : unreadable reserve aux fichiers en cause

Decision utilisateur (2026-07-10). Aujourd'hui, trois branches d'erreur du spawn
video marquent le chemin unreadable (src/main.rs:619, 626, 631) : echec du lancement
de mpv, echec de create_host (WorkerW), et mpv.exe introuvable. Or un echec de
create_host ou du spawn du process est une erreur d'environnement transitoire
(WorkerW recree par explorer, ressources), pas un defaut du fichier : la video est
bannie a tort de la rotation.

Nouveau comportement :

- Echec create_host ou echec de lancement du process mpv : statut d'erreur seulement
  (last_err), PAS d'insertion dans unreadable ; la video reste en rotation et sera
  retentee a un tirage ulterieur.
- mpv.exe introuvable a cote de l'exe : reste unreadable (decision existante de la
  spec 2026-07-09, inchangee).
- Sortie de mpv en erreur rapide (failed_fast, deja livre commit 4d5e82f) : reste le
  seul chemin qui bannit un fichier video en cause.

Ces branches sont de la glue Win32 non testable unitairement ; la correction est une
suppression de deux `self.unreadable.insert` et sera verifiee par relecture.

---

## 5. Generalisation du hook WinEvent

### Probleme

`RAISE_TARGET: AtomicIsize` (src/workerw.rs:241) ne stocke qu'un seul HWND. Avec N
videos actives, seule la derniere session installee serait re-raisee par le hook ; les
precedentes seraient recouvertes au premier tick de set_wallpaper d'explorer.

De plus, `install_raise_hook` (src/workerw.rs:305) ecrase inconditionnellement
`RAISE_TARGET` avec le nouveau HWND. Si deux sessions sont creees successivement,
la premiere perd la protection du hook.

La contrainte d'implementation du hook WinEvent est la suivante : la callback
`raise_event_proc` (src/workerw.rs:260) s'execute sur le thread qui a appele
`SetWinEventHook`, c'est-a-dire le thread principal egui pendant qu'il pompe les
messages. Elle est interrompante (type "system hook hors contexte" : livree via
`GetMessage`/`PeekMessage` du thread installateur). Aucune allocation non triviale,
aucun verrou a forte contention, et surtout aucun appel bloquant ne doit figurer dans
la callback. Un `Mutex::try_lock` est acceptable si la contention reste nulle en pratique
(le seul autre thread susceptible de lire la liste est le thread principal lui-meme, hors
callback) ; un `Mutex::lock` bloquant est interdit.

### Solution recommandee : liste partagee sous Mutex, hook global unique

Remplacer `static RAISE_TARGET: AtomicIsize` par :

```rust
static RAISE_TARGETS: std::sync::Mutex<Vec<isize>> = std::sync::Mutex::new(Vec::new());
```

Modifier `install_raise_hook` pour pousser le HWND dans la liste plutot que
d'ecraser une valeur unique. Le hook WinEvent global (`HWINEVENTHOOK`) est installe
une seule fois (la premiere session) et reste actif tant qu'au moins une session est
en vie. Il est desinstalle quand la liste devient vide.

Pour implementer la gestion du hook global, introduire un second atomique :

```rust
static HOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);
```

`install_raise_hook(host)` :

1. Prendre le Mutex sur `RAISE_TARGETS` ; pousser le HWND.
2. Si `HOOK_HANDLE` est 0 (pas encore de hook), appeler `SetWinEventHook` et stocker
   le handle dans `HOOK_HANDLE`.
3. Relacher le Mutex ; renvoyer un `RaiseHook` contenant uniquement le HWND a retirer.

`Drop` de `RaiseHook` :

1. Prendre le Mutex ; retirer le HWND de la liste.
2. Si la liste est vide, appeler `UnhookWinEvent(HOOK_HANDLE)` et remettre
   `HOOK_HANDLE` a 0.

`raise_event_proc` :

```rust
// try_lock acceptable : seul le thread principal ecrit dans la liste,
// et il ne peut pas etre en train d'ecrire pendant que la callback
// s'execute (la callback est interrompante du pompage de messages,
// pas d'un autre thread).
if let Ok(targets) = RAISE_TARGETS.try_lock() {
    for &hwnd_raw in targets.iter() {
        raise_host(HWND(hwnd_raw as *mut core::ffi::c_void));
    }
}
```

Avantage : un seul hook WinEvent, semantique simple, pas de course entre sessions.
Inconvenient mineur : `raise_host` est appele pour toutes les sessions a chaque
evenement, mais `raise_host` est idempotent et rapide (deux appels Win32 avec garde
de court-circuit, src/workerw.rs:211).

### Alternative : un hook par session

Conserver la structure actuelle (`RAISE_TARGET` unique par session) et installer
N hooks independants (un `SetWinEventHook` par session).

Avantage : aucune modification de la structure globale, isolation entre sessions.
Inconvenients :

- Windows limite le nombre de hooks WinEvent par thread (limite non documentee,
  experimentalement plusieurs dizaines ; 6 ecrans max en pratique, pas de risque
  reel).
- Chaque hook declenche sa propre callback pour chaque evenement : N callbacks
  identiques seront appelees successivement pour re-raiser leurs cibles respectives.
  La redondance est faible mais reelle.
- L'atomique `RAISE_TARGET` reste partagee entre sessions ; si deux sessions
  s'installent et se desinstallent dans un ordre quelconque, la valeur peut
  appartenir a une session morte. Un verrouillage supplementaire ou un
  identifiant de session dans l'atomique serait necessaire pour eviter ce cas.

**Arbitrage** : la solution recommandee (liste sous Mutex, hook global unique) est
retenue. Elle elimine le cas de course entre sessions sur l'atomique, reduit le nombre
de hooks systeme, et la contrainte "pas de lock bloquant dans la callback" est
satisfaite par `try_lock` (aucune contention possible en pratique).

---

## 6. Strategie de tests TDD

### Tests purs a ecrire

#### plan_batch avec capacite variable

Les tests suivants s'ajoutent dans le module `#[cfg(test)]` de `src/main.rs`, en
utilisant le meme patron que les tests existants (closures en-place pour `draw` et
`defer`).

| Nom du test | Scenario | Assertion principale |
|---|---|---|
| `plan_batch_slots_0_differe_les_videos` | `slots_video=0`, source = [video, image] | video differee, lot = [(ecran0, image)] |
| `plan_batch_slots_1_accepte_une_video` | `slots_video=1`, source = [video, image], 2 ecrans | lot = [(ecran0, video), (ecran1, image)] |
| `plan_batch_slots_n_accepte_n_videos` | `slots_video=3`, source = [v, v, v, img], 3 ecrans | lot contient 3 videos |
| `plan_batch_slots_epuises_differe_surplus` | `slots_video=1`, source = [v, v], 2 ecrans | premiere video acceptee, deuxieme differee, lot partiel |
| `plan_batch_lot_partiel_a_l_epuisement` | `slots_video=1`, source = [image] seule, 2 ecrans | lot de longueur 1 (garde-fou conservateur documente) |
| `plan_batch_draw_vide_renvoie_lot_vide` | source vide, `slots_video=1` | Vec vide |

Ces tests sont tous purs (pas de thread, pas de Win32) et remplacent/completent le
test existant `plan_batch_differe_video_si_video_active` (a renommer pour reflecter
le nouveau parametre).

#### Serde du nouveau champ Config

Ajouter dans `src/config.rs`, module `#[cfg(test)]` :

| Nom du test | Scenario | Assertion |
|---|---|---|
| `config_sans_multi_videos_migre_vers_false` | JSON `{"folders":[],"interval_secs":300}` | `loaded.multi_videos == false` |
| `round_trip_preserve_multi_videos_true` | `Config { multi_videos: true, ... }` -> save -> load | `loaded.multi_videos == true` |

Ces tests suivent exactement le patron de `config_sans_recursive_migre_vers_true`
(src/config.rs:162-168) et `round_trip_preserve_folder_sort_nom` (src/config.rs:264).

### Ce qui reste non testable unitairement

- **Spawn de VideoSession** (`video::VideoSession::spawn`, src/video.rs:94) : requiert
  un HWND valide cree dans WorkerW et un mpv.exe accessible, tous deux absents dans
  l'environnement de test sans bureau Windows.
- **install_raise_hook / raise_event_proc** (src/workerw.rs:305, 260) : le hook
  WinEvent exige un thread qui pompe des messages Win32 et la presence de Progman.
  Ces deux elements ne sont pas disponibles dans `cargo test`.
- **blacken_screens, create_host, raise_host, destroy_host** : API Win32 directes,
  meme contrainte.
- **Comportement du decochage en cours de lecture** : necessite plusieurs sessions mpv
  actives simultanement, verifiable seulement en test manuel.

La frontiere entre le code pur testable (plan_batch, failed_fast, build_args,
evenement_declenche_raise, rotation_status) et la glue Win32 est deja clairement
etablie dans le projet. La generalisation multi-videos ne change pas cette frontiere.

---

## 7. Hors perimetre

- **Plusieurs videos sur le meme ecran** : non prevu, l'invariant "au plus une video
  par ecran" est maintenu.
- **Son** : les videos restent sans son (`--no-audio` inchange).
- **Controles de lecture** : pas de pause/avance/retour par video individuelle.
- **Controle fin par ecran complet (P4)** : gele au backlog (note backlog-2026-07-02).
  Ce chantier n'ouvre pas P4 ; il se limite a generaliser le comptage de sessions.
- **Miniatures video dans l'UI** : hors perimetre.
- **Videos de plus d'une heure** : le comportement existant (la video tourne jusqu'a
  sa fin, la rotation des autres ecrans continue) s'applique sans modification.
  La question des videos tres longues (>1h) reste ouverte au niveau usage mais
  n'implique aucune contrainte d'implementation nouvelle.
- **Choix par ecran de l'activation video** : l'option est globale (une case pour tous
  les ecrans).

---

## Noms de code verifies dans les sources

| Symbole | Fichier:ligne | Role |
|---|---|---|
| `App::video` | src/main.rs:129-130 | Option unique actuelle |
| `plan_batch` signature | src/main.rs:202-208 | Parametre `video_active: bool` |
| `plan_batch` logique refus | src/main.rs:226 | Condition de differe video |
| `apply_next` sonde fin | src/main.rs:521-537 | Detection fin mpv |
| `apply_next` ecran exclu | src/main.rs:541-542 | `video_ecran: Option<usize>` |
| `apply_next` video_active | src/main.rs:552 | Calcul booleen passe a plan_batch |
| `apply_next` spawn | src/main.rs:609-631 | `self.video = Some(session)` |
| `apply_next` lot vide | src/main.rs:586-593 | Garde epuisement + video active |
| `kill_active_video` | src/main.rs:466-470 | `self.video.take()` + `v.kill()` |
| `ban` garde video | src/main.rs:757 | Test `v.path == path` |
| `recycle` garde video | src/main.rs:813 | Test `v.path == path` |
| `handle_hotkey` Next | src/main.rs:798 | `kill_active_video` + `apply_next` |
| `handle_hotkey` Pause | src/main.rs:804 | `kill_active_video` si pause |
| `RAISE_TARGET` | src/workerw.rs:241 | AtomicIsize unique |
| `install_raise_hook` | src/workerw.rs:305-330 | Ecrase RAISE_TARGET, installe hook |
| `raise_event_proc` | src/workerw.rs:260-283 | Callback WinEvent |
| `RaiseHook::drop` | src/workerw.rs:288-294 | Remet RAISE_TARGET a 0 |
| `VideoSession::hook` | src/video.rs:84 | `Option<RaiseHook>` par session |
| `VideoSession::kill` | src/video.rs:150-159 | `hook = None` avant destroy_host |
| `Config` struct | src/config.rs:67-87 | Champs + annotations serde |
| `default_recursive` | src/config.rs:91-93 | Patron pour valeur defaut non-false |
| `setting_checkbox` | src/ds/widgets.rs:51-53 | Helper case a cocher |
| Usage setting_checkbox | src/main.rs:1289 | "Inclure les sous-dossiers" |
