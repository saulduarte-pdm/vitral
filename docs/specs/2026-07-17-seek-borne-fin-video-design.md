# Seek borne a la fin de la video

Date : 2026-07-17.
Taille : petit (src/video.rs, src/main.rs, tests unitaires).

## Probleme

Un clic "+1 min" ou "+10 min" alors qu'il reste moins que le saut avant la fin
de la video envoie a mpv un seek relatif au-dela de la duree du fichier. mpv
termine alors la lecture immediatement et la rotation enchaine sur le fond
suivant. Cet effet de bord est une violation du principe de moindre surprise :
un bouton libelle "avancer" ne doit pas provoquer l'arret de la lecture. Pour
changer de fond, "Fond suivant" existe deja.

## Decision

Borner le seek cote application, sans polling de la position reelle de mpv.

La position approximative de la tete de lecture est calculee comme le temps
ecoule depuis le lancement du processus mpv. Ce temps ecoule est deja connu
via `VideoSession::elapsed()` (champ `started: Instant`, `src/video.rs`
ligne 152), que le watchdog utilise deja pour detecter les sessions bloquees.

Regle de borne :

- Si `duration_secs` est connu ET que `elapsed + saut > duration_secs - 10` :
  envoyer un seek ABSOLU a `duration_secs - 10` (secondes depuis le debut).
- Sinon : conserver le comportement actuel (seek relatif non borne).

La commande mpv correspondante (seek absolu via IPC JSON, meme named pipe que
l'existant) :

```json
{"command":["seek",<position_cible>,"absolute"]}
```

Terminee par un saut de ligne, comme la commande relative existante
(voir `seek_command_json` dans `src/video.rs` ligne 34).

## Details du design

### Fonction pure de calcul

Extraire la decision dans une fonction pure independamment testable :

```rust
pub fn seek_target(elapsed_secs: u64, jump_secs: i64, duration_secs: Option<u64>) -> SeekCmd
```

avec le type de retour :

```rust
pub enum SeekCmd {
    Relative(i64),
    Absolute(u64),
}
```

Algorithme :

1. Si `duration_secs` est `None` : retourner `SeekCmd::Relative(jump_secs)`.
2. Calculer `pos_approx = elapsed_secs as i64`.
3. Si `pos_approx + jump_secs > duration_secs as i64 - 10` :
   retourner `SeekCmd::Absolute(duration_secs.saturating_sub(10))`.
4. Sinon : retourner `SeekCmd::Relative(jump_secs)`.

La valeur `10` est un garde-fou de 10 secondes avant la fin (evite de se
retrouver exactement sur la derniere seconde, qui peut declencher la fin selon
le codec et l'encodage). Cette constante est definie une seule fois dans
`src/video.rs` :

```rust
const SEEK_END_MARGIN_SECS: u64 = 10;
```

### Commandes IPC JSON

Ajouter une fonction pure aux cotes de `seek_command_json` dans `src/video.rs` :

```rust
pub fn seek_absolute_command_json(pos_secs: u64) -> String {
    format!("{{\"command\":[\"seek\",{pos_secs},\"absolute\"]}}\n")
}
```

### Point d'entree unique : `VideoSession::seek_relative`

La methode `seek_relative` (src/video.rs, ligne 282) est le seul endroit ou
la commande IPC est ecrite dans le pipe. Elle doit etre remplacee par une
methode plus generale qui accepte le resultat du calcul :

```rust
pub fn seek(&self, elapsed_secs: u64, jump_secs: i64) {
    let cmd = match seek_target(elapsed_secs, jump_secs, self.duration_secs) {
        SeekCmd::Relative(s) => seek_command_json(s),
        SeekCmd::Absolute(p) => seek_absolute_command_json(p),
    };
    if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(&self.ipc_pipe) {
        let _ = f.write_all(cmd.as_bytes());
    }
}
```

`elapsed_secs` est fourni par l'appelant via `session.elapsed().as_secs()`.

L'ancienne methode `seek_relative` peut etre supprimee ou conservee comme
wrapper si d'autres appelants l'utilisent ; au moment de l'implementation,
verifier si des tests de `seek_relative` existent et les migrer.

### Chemins d'entree du seek — perimetre de la correction

Les deux points d'entree qui declenchent un seek sont :

**1. Fenetre principale (revue) — src/ui.rs, lignes 320-325 et 359-362**

Dans la boucle de revue (`bounded_scroll`), les boutons "+10 min" et "+1 min"
accumulent `seek_pending: Option<(PathBuf, i64)>`. Apres la boucle (ligne 359),
la session correspondante est retrouvee et `seek_relative(secs)` est appelee.
Ce point d'entree doit appeler `session.seek(session.elapsed().as_secs(), secs)`
a la place.

**2. Fenetre compacte (vue par ecran) — src/ui.rs, lignes 445, 458, 463, 466**

Les boutons "+10 min" et "+1 min" de la vue compacte appellent
`self.seek_video_on(i, 600)` et `self.seek_video_on(i, 60)`.

**3. Menu tray — src/main.rs, ligne 1119**

L'action `TrayAction::Seek { screen, secs }` declenche
`self.seek_video_on(screen, secs)`.

**4. `seek_video_on` — src/main.rs, ligne 1013**

```rust
pub(crate) fn seek_video_on(&self, screen: usize, secs: i64) {
    for v in &self.videos {
        if v.screen == screen {
            v.seek_relative(secs);
        }
    }
}
```

C'est le point de convergence des chemins 2 et 3. La correction dans
`seek_video_on` couvre automatiquement ces deux chemins :

```rust
pub(crate) fn seek_video_on(&self, screen: usize, secs: i64) {
    for v in &self.videos {
        if v.screen == screen {
            v.seek(v.elapsed().as_secs(), secs);
        }
    }
}
```

La correction du chemin 1 (revue) doit etre faite separement car la session
est retrouvee par chemin de fichier, pas par ecran.

En resume : la methode `VideoSession::seek_relative` est appelee depuis trois
endroits distincts. Tous doivent migrer vers `VideoSession::seek`.

### Lecture de la duree du fichier

La duree du fichier est lue une seule fois au moment du spawn via
`shellops::media_duration_secs(chemin)` (src/shellops.rs, ligne 62), qui lit
la propriete Shell `System.Media.Duration` (unites de 100 ns, converties en
secondes entieres). La valeur est stockee dans `VideoSession::duration_secs:
Option<u64>` (src/video.rs, ligne 158). Aucune nouvelle lecture de metadonnee
n'est necessaire pour cette fonctionnalite.

## Cas limites

**Duree inconnue** (`duration_secs` est `None`) : conserver le comportement
actuel, c'est-a-dire envoyer le seek relatif non borne. `seek_target` retourne
`SeekCmd::Relative(jump_secs)` dans ce cas.

**Video deja dans les 10 dernieres secondes** (`elapsed >= duration_secs - 10`) :
`seek_target` retourne `SeekCmd::Absolute(duration_secs - 10)`. La position
cible est identique ou legerement en arriere de la position actuelle. Cet
infime recul est acceptable ; mpv ignorera un seek absolu vers une position
deja depassee ou identique selon sa logique interne, sans provoquer de fin
anticipee.

**Pause eventuelle de la lecture** : si mpv a ete mis en pause, le temps
ecoule mesure par `Instant::now() - started` continue de s'ecouler tandis
que la tete de lecture mpv reste fixe. La position approximative surestime
donc la position reelle. La consequence est que la borne peut s'activer un
peu avant la vraie fin de la video — la tete de lecture reste encore plus
loin de la fin que prevu. C'est le sens conservateur de l'approximation :
on borne trop tot plutot que trop tard. Le watchdog tolere deja 30 secondes
de derive (`WATCHDOG_MARGIN_SECS`) pour la meme raison ; l'approximation est
coherente avec ce choix architectural.

## Perimetre et non-objectifs

Perimetre :
- Les deux points d'entree du seek (fenetre principale via `seek_relative`
  directe, et fenetre compacte + tray via `seek_video_on`) sont corriges.
- La methode `VideoSession::seek_relative` est remplacee par
  `VideoSession::seek(elapsed_secs, jump_secs)`.
- La fonction pure `seek_target` et l'enum `SeekCmd` sont ajoutes dans
  `src/video.rs`, aux cotes des autres fonctions pures existantes
  (`seek_command_json`, `overdue`, `failed_fast`).

Hors perimetre (non-objectifs) :
- Aucun polling de la position reelle de mpv (pas de propriete `time-pos` lue
  via IPC, pas de thread de suivi).
- Aucun changement de la structure `Config`, de l'API publique de
  `VideoSession::spawn`, ni du format de `state.json`.
- Aucun changement du seek negatif (reculer) : non implemente actuellement,
  hors sujet.
- Aucune modification du watchdog ni de `WATCHDOG_MARGIN_SECS`.
- Les boutons de seek sont toujours affiches meme si la video est proche de
  la fin : seul le seek envoye change, pas l'interface.

## Tests

Les tests sont ecrits AVANT l'implementation (rouge d'abord, vert apres).
La suite complete `cargo test` doit etre verte a l'issue de l'implementation.

### Cas obligatoires pour `seek_target`

**(a) Saut loin de la fin — seek relatif inchange**

```
elapsed_secs  = 60
jump_secs     = 60
duration_secs = Some(600)
// pos_approx + saut = 120, duration - 10 = 590 : 120 <= 590
attendu = SeekCmd::Relative(60)
```

**(b) Saut depassant la fin — seek absolu borne**

```
elapsed_secs  = 540
jump_secs     = 600
duration_secs = Some(600)
// pos_approx + saut = 1140 > 590 : borne
attendu = SeekCmd::Absolute(590)  // 600 - 10
```

**(c) Duree inconnue — seek relatif inchange**

```
elapsed_secs  = 540
jump_secs     = 600
duration_secs = None
attendu = SeekCmd::Relative(600)
```

**(d) Position deja au-dela de duree - 10 — seek absolu borne**

```
elapsed_secs  = 595
jump_secs     = 60
duration_secs = Some(600)
// pos_approx + saut = 655 > 590 : borne
attendu = SeekCmd::Absolute(590)
```

**(e) Duree exactement 10 s — borne a zero**

```
elapsed_secs  = 0
jump_secs     = 60
duration_secs = Some(10)
// duration.saturating_sub(10) = 0
attendu = SeekCmd::Absolute(0)
```

**(f) Saut negatif (hypothetique) — seek relatif inchange**

```
elapsed_secs  = 300
jump_secs     = -60
duration_secs = Some(600)
// pos_approx + saut = 240, 240 <= 590 : relatif
attendu = SeekCmd::Relative(-60)
```

### Cas pour `seek_absolute_command_json`

```
pos = 590
attendu = "{\"command\":[\"seek\",590,\"absolute\"]}\n"
```

### Contrainte de non-regression

Les tests existants de `seek_command_json`, `overdue`, `failed_fast` et
`build_args` dans `src/video.rs` doivent rester verts sans modification.

### Contrainte de style

- `cargo fmt --all --check` vert.
- `cargo clippy --all-targets -- -D warnings` vert.
