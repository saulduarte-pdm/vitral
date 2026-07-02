# S3 — Robustesse (init COM sans panic, unwrap elimine)

Date : 2026-07-02.
Taille : petit (src/main.rs uniquement).

## Contexte

Deux points de fragilite ont ete identifies dans src/main.rs :

1. Ligne ~131 dans `App::new` :
   ```rust
   let (dw, monitor_count) =
       wallpaper::create_desktop_wallpaper().expect("Echec init IDesktopWallpaper");
   ```
   Si `create_desktop_wallpaper` echoue (COM non initialise, pilote graphique
   defaillant, session non-interactive), l'application panique avec un message
   cryptique en anglais, sans dialogue visible pour l'utilisateur.

2. Lignes ~512-529 dans la methode `update`, bloc de capture de touche :
   ```rust
   if self.capturing.is_some() {
       // ... calcul de pressed_code ...
       if let Some(code) = pressed_code {
           // ...
           let action = self.capturing.take().unwrap();
           // ...
       }
   }
   ```
   Le `unwrap()` est sur `self.capturing.take()` a l'interieur du branch
   `if self.capturing.is_some()`, donc techniquement jamais None a ce point,
   mais clippy le signale (ou le signalera) comme redondant et le pattern est
   inutilement fragile. Il faut restructurer avec `if let`.

## Decisions de design

### Point 1 : init COM sans panic

`create_desktop_wallpaper` renvoie un `Result`. Actuellement le `expect` est dans
`App::new` qui est une fonction infaillible (`-> Self`). Deux approches possibles :

- Faire remonter l'erreur : changer `App::new` en `-> Result<Self, ...>` et
  gerer l'erreur dans `main` avant la construction de l'app eframe.
- Gerer l'erreur dans `App::new` directement avant de construire `Self`.

Approche retenue : gerer l'erreur au point d'appel dans `App::new` avant la
construction du reste de l'app. En cas d'erreur, afficher une boite de dialogue
native via `rfd::MessageDialog` (rfd est deja une dependance du projet), puis
quitter avec `std::process::exit(1)`.

`rfd::MessageDialog` bloque jusqu'a ce que l'utilisateur clique OK, puis la
fonction `exit(1)` termine le processus. Cela est acceptable pour un chemin
d'erreur fatal au demarrage.

Message en francais, sans emoji, expliquant le probleme et l'action a prendre.
Exemple :

```
Impossible d'initialiser le gestionnaire de fonds d'ecran Windows
(IDesktopWallpaper). Verifiez que la session est interactive et que
les pilotes graphiques fonctionnent correctement.

Detail : <message d'erreur>
```

Code de remplacement :

```rust
let (dw, monitor_count) = match wallpaper::create_desktop_wallpaper() {
    Ok(pair) => pair,
    Err(e) => {
        rfd::MessageDialog::new()
            .set_title("Wallpaper Rotator — erreur fatale")
            .set_description(&format!(
                "Impossible d'initialiser le gestionnaire de fonds d'ecran \
                 Windows (IDesktopWallpaper). Verifiez que la session est \
                 interactive et que les pilotes graphiques fonctionnent \
                 correctement.\n\nDetail : {e}"
            ))
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
        std::process::exit(1);
    }
};
```

### Point 2 : eliminer le unwrap dans le bloc de capture

Code actuel (lignes ~512-529) :

```rust
if self.capturing.is_some() {
    let pressed_code: Option<&'static str> = ctx.input(|i| { ... });
    if let Some(code) = pressed_code {
        let combo = build_combo_str(...);
        let action = self.capturing.take().unwrap();
        match action { ... }
        self.reapply_hotkeys();
    }
}
```

Restructuration cible : conserver la garde exterieure (elle evite le calcul de
`pressed_code` quand aucune capture n'est en cours), et remplacer le
`take().unwrap()` par un `if let` imbrique. ATTENTION : ne PAS ecrire
`if let (Some(code), Some(action)) = (pressed_code, self.capturing.take())` —
la construction du tuple execute `take()` inconditionnellement, donc `capturing`
passerait a None meme quand aucune touche n'est pressee, ce qui annulerait
silencieusement la capture en cours. Forme correcte :

```rust
if self.capturing.is_some() {
    let pressed_code: Option<&'static str> = ctx.input(|i| { ... });
    if let Some(code) = pressed_code {
        let combo = build_combo_str(
            self.capture_ctrl,
            self.capture_alt,
            self.capture_shift,
            self.capture_win,
            code,
        );
        if let Some(action) = self.capturing.take() {
            match action { ... }
            self.reapply_hotkeys();
        }
    }
}
```

La semantique doit rester identique : `self.capturing` n'est consomme (mis a None)
que quand une touche est effectivement captee (`pressed_code` est Some).

### Pas de nouveaux tests

Ces deux corrections ne changent pas de comportement observable par les tests
unitaires existants (un panic au demarrage ne peut pas etre teste unitairement
avec `cargo test`, et le bloc de capture est dans le chemin GUI). La verification
est :
- `cargo fmt --all --check` vert
- `cargo clippy --all-targets -- -D warnings` vert (notamment : plus de warning
  sur le `unwrap()` redondant)
- `cargo test` complet et vert (regression zero)

---

## Prompt Sonnet autosuffisant — S3

```
Role : developpeur Rust pour le projet iwallpaper.

Objectif de session : corriger deux points de fragilite dans src/main.rs :
(1) remplacer le panic sur l'init COM par un dialogue d'erreur natif et un
exit propre ; (2) eliminer le unwrap redondant dans le bloc de capture de touche.
Aucun changement de comportement observable, zero regression.

Verification du depot avant de commencer :
- Dossier de travail : <session>
- Verifier avec `git remote -v` que le remote pointe vers
  github.com/Sauldu/iwallpaper. Si ce n'est pas le cas, ARRETE et signale-le.
- Verifier avec `git status` qu'il n'y a pas de modifications non commitees
  qui pourraient entrer en conflit.

Fichiers a lire avant de modifier :
- src/main.rs : lire au minimum les lignes 120-175 (App::new, point d'appel
  create_desktop_wallpaper et construction de Self) et les lignes 495-550
  (methode update, bloc de capture de touche).
- Cargo.toml : verifier que `rfd` figure bien dans les dependances (il est
  deja utilise par pick_folder_dialog, ne pas l'ajouter une seconde fois).

Livrables numerotes :

1. Corriger l'init COM dans App::new (src/main.rs, lignes ~130-131).

   Remplacer :
     let (dw, monitor_count) =
         wallpaper::create_desktop_wallpaper().expect("Echec init IDesktopWallpaper");

   Par :
     let (dw, monitor_count) = match wallpaper::create_desktop_wallpaper() {
         Ok(pair) => pair,
         Err(e) => {
             rfd::MessageDialog::new()
                 .set_title("Wallpaper Rotator \u{2014} erreur fatale")
                 .set_description(&format!(
                     "Impossible d'initialiser le gestionnaire de fonds d'ecran \
                      Windows (IDesktopWallpaper). Verifiez que la session est \
                      interactive et que les pilotes graphiques fonctionnent \
                      correctement.\n\nDetail : {e}"
                 ))
                 .set_buttons(rfd::MessageButtons::Ok)
                 .show();
             std::process::exit(1);
         }
     };

   Le symbole \u{2014} est le tiret cadratin (emdash). Ne pas utiliser d'emoji.
   Verifier que `rfd` est bien importe en tete de fichier (chercher les `use rfd`
   ou l'usage existant de `rfd::FileDialog` dans le fichier).

2. Eliminer le unwrap dans le bloc de capture de touche (src/main.rs,
   lignes ~512-546).

   Le bloc actuel est structure ainsi :
     if self.capturing.is_some() {
         let pressed_code: Option<&'static str> = ctx.input(|i| { ... });
         if let Some(code) = pressed_code {
             let combo = build_combo_str(...);
             let action = self.capturing.take().unwrap();  // <- ligne a corriger
             match action { ... }
             self.reapply_hotkeys();
         }
     }

   Conserver la garde exterieure `if self.capturing.is_some()` telle quelle
   (elle evite le calcul de pressed_code quand aucune capture n'est en cours).
   A l'interieur du `if let Some(code) = pressed_code` existant, remplacer
   `let action = self.capturing.take().unwrap();` suivi du `match action` par
   un `if let` imbrique :

     if let Some(code) = pressed_code {
         let combo = build_combo_str(
             self.capture_ctrl,
             self.capture_alt,
             self.capture_shift,
             self.capture_win,
             code,
         );
         if let Some(action) = self.capturing.take() {
             match action {
                 // conserver exactement les memes branches que l'existant
             }
             self.reapply_hotkeys();
         }
     }

   INTERDIT : `if let (Some(code), Some(action)) = (pressed_code, self.capturing.take())`
   — la construction du tuple execute take() inconditionnellement et viderait
   capturing meme sans touche pressee, annulant silencieusement la capture.

   La semantique doit rester strictement identique : self.capturing n'est mis
   a None que lorsqu'une touche est capturee (pressed_code Some). Si pressed_code
   est None, self.capturing reste Some et aucune action n'est declenchee.

Contraintes :
- Pas d'emoji dans le code ni dans la documentation.
- L'API publique (fonctions, structs, enums exposes) reste inchangee.
- Aucun nouveau comportement ne doit etre introduit : les corrections sont
  purement defensives.
- `cargo fmt --all --check` doit etre vert.
- `cargo clippy --all-targets -- -D warnings` doit etre vert (en particulier :
  le warning eventuel sur le unwrap redondant doit avoir disparu).
- `cargo test` complet doit etre vert (zero regression).
- Ne commiter rien.

Livrable final :
- Lister les lignes modifiees dans src/main.rs (diff ou avant/apres).
- Montrer la sortie de `cargo fmt --all --check`.
- Montrer la sortie de `cargo clippy --all-targets -- -D warnings`.
- Montrer la sortie complete de `cargo test`.
```
