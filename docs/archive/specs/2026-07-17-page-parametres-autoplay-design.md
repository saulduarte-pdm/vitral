# Page Parametres et auto-play au lancement

Date : 2026-07-17.
Taille : moyen (src/config.rs, src/ui.rs, src/main.rs, tests unitaires).

## Probleme

Trois problemes distincts convergent vers le meme chantier :

1. **Accumulation dans le panneau du bas.** La vue etendue empile dans
   `ui_panneau_bas` (src/ui.rs, fonction `ui_panneau_bas`, ligne 190) : les
   accordeons Raccourcis (ligne 654) et Bannissements (ligne 722), les trois
   cases a cocher Inclure les sous-dossiers / Plusieurs videos simultanees /
   Lancer au demarrage de Windows (lignes 798-823), et la carte Theme (ligne
   829). Cet empilement allonge la fenetre et melange des reglages de frequences
   d'utilisation tres differentes avec les commandes de rotation.

2. **Mode compact sans acces aux reglages.** Quand `self.config.compact` est
   vrai (champ defini dans `Config`, src/config.rs, ligne 92), la branche
   `if !self.config.compact` de la ligne 652 saute entierement les accordeons,
   les cases et la carte Theme. L'utilisateur en mode compact ne peut pas
   modifier son theme ni ses raccourcis sans repasser en mode etendu.

3. **Application en pause au lancement automatique.** Lorsque Windows lance
   l'application au demarrage (via le registre, gere par `startup::is_enabled`
   et `apply_startup_setting`), `self.running` est initialise a `false` dans
   `App::new` (src/main.rs, ligne 283). La rotation ne demarre que si
   l'utilisateur clique Demarrer. Il n'existe aucun mecanisme pour demarrer
   automatiquement.

## Decisions

### Decision A : auto-play (nouveau booleen de config)

Ajouter dans `Config` (src/config.rs, struct `Config`, ligne 67) un nouveau
champ booleen :

```rust
/// Demarre la rotation automatiquement au lancement de l'application.
#[serde(default)]
pub autoplay: bool,
```

- Nom retenu : `autoplay`.
- Valeur par defaut serde : `false` (grace a `#[serde(default)]`, retro-compatible
  avec tous les `config.json` existants qui ne contiennent pas le champ).
- Valeur dans `Config::default()` : `false`.
- Aucune autre modification de l'API publique de `Config` (champs existants,
  signatures de `Config::load` et `Config::save` inchangees).

Si `autoplay` est vrai, la rotation demarre automatiquement au lancement, que
ce soit un lancement manuel ou un lancement par Windows. Le point de declenchement
est `App::new` (src/main.rs, ligne 238) : apres l'initialisation de tous les
champs, si `config.autoplay` est vrai, positionner `running: true` et appeler
`apply_next` + `rearm_timer` dans la meme passe d'initialisation (ou via un
drapeau `wants_autoplay` consomme a la premiere frame dans `update`, selon ce que
l'analyse de la logique COM rend possible sans risque de panique).

### Decision B : bouton Parametres

Remplacer, dans le panneau du bas, les blocs conditionnels accordeons +
cases + carte Theme par un unique bouton "Parametres" :

- Style : `button_neutral_sized(ui, libelle, ui.available_width(), BTN_H_MD)`
  (bouton pleine largeur, style neutre du design system, meme gabarit que les
  boutons Fond precedent / Fond suivant). NOTE : il n'existe pas de helper
  `button_neutral_full` dans le design system ; la pleine largeur s'obtient en
  passant `ui.available_width()` a `button_neutral_sized`.
- Icone : `Icon::Settings` (disponible dans la crate `lucide-icons 1.24.0`,
  variante `Settings` de l'enum `Icon`, src/ds/icons.rs re-exporte
  `pub use lucide_icons::Icon`). Libelle compose via `icon_label` :
  `icon_label(Icon::Settings, "Parametres")`.
- Position : en bas du panneau du bas, dans les DEUX modes (compact et etendu).
  En mode etendu, il remplace les accordeons Raccourcis et Bannissements et les
  cases (les elements de la branche `if !self.config.compact`, lignes 652-825),
  ainsi que la carte Theme (lignes 827-865). En mode compact, il s'ajoute a la
  suite des elements compacts existants, avant les actions destructives et le
  label de statut.
- Clic : bascule un booleen d'affichage `show_settings: bool` (champ de l'etat
  de l'application `App`, non persiste, valeur initiale `false`).

### Decision C : page Parametres

L'etat `show_settings == true` REMPLACE le contenu de la fenetre (meme fenetre,
meme taille, pas de deuxieme fenetre ni de popup). La bascule est geree dans
`update` avant le rendu des panneaux : si `show_settings`, afficher la page
Parametres a la place du panneau central et du panneau du bas habituels.

Contenu de la page Parametres, de haut en bas :

1. **Bouton Retour** : pleine largeur via `button_neutral_sized` (meme note que
   le bouton Parametres), icone `Icon::ArrowLeft`, libelle
   `icon_label(Icon::ArrowLeft, "Retour")`. Clic : `show_settings = false`.
2. **Carte Theme** : la carte existante (piste segmentee Clair / Sombre / Auto,
   src/ui.rs ligne 829) est reutilisee telle quelle, extraite dans une fonction
   privee ou inlinee dans la page.
3. **Quatre cases a cocher** : dans l'ordre,
   - "Inclure les sous-dossiers" (lie a `config.recursive`),
   - "Plusieurs videos simultanees (au plus une par ecran)" (lie a
     `config.multi_videos`),
   - "Lancer au demarrage de Windows" (lie a `launch_at_startup`, non persiste
     dans Config, appelle `apply_startup_setting`),
   - "Lancer la rotation au demarrage" (nouvelle case, liee a `config.autoplay`,
     persistee via `persist()`).
   Rendu via le helper `setting_checkbox` existant.
4. **Liste des Raccourcis** : le contenu de l'accordeon Raccourcis actuel
   (src/ui.rs, lignes 655-720) affiche directement, sans accordeon repliable.
5. **Liste des Bannissements** : le contenu de l'accordeon Bannissements actuel
   (src/ui.rs, lignes 722-793) affiche directement, avec le compteur dans le
   titre de section (`"Bannissements (N)"`), sans accordeon repliable.

Tout au design system existant : cartes (`card`), boutons dimensionnes
(`button_neutral_sized`), separateurs (`section_separator`),
espacements constants (`SPACING_XS`). Les helpers `setting_checkbox`,
`collapsing_section`, `bounded_scroll`, `label_elide_px`, `small_button_danger`
sont reutilises tel quels dans la page.

L'etat `show_settings` est un simple booleen d'affichage NON persiste dans
`Config`. L'application se rouvre toujours sur la vue principale (`show_settings`
initialise a `false` dans `App::new`).

## Perimetre et non-objectifs

Perimetre :
- `src/config.rs` : ajout du champ `autoplay: bool` dans `Config` et
  `Config::default()`.
- `src/main.rs` : demarrage conditionnel de la rotation dans `App::new` si
  `config.autoplay`.
- `src/ui.rs` : ajout du champ `show_settings` dans `App`, bouton Parametres
  dans `ui_panneau_bas`, rendu de la page Parametres en remplacement des panneaux
  habituels.
- Tests unitaires dans `src/config.rs` (round-trip `autoplay`, migration depuis
  JSON sans le champ).

Hors perimetre (non-objectifs) :
- Aucune modification de l'API publique de `Config` autre que l'ajout du champ
  `autoplay`.
- Aucun changement de comportement de rotation, de scan, de gestion video, ou
  de la logique tray.
- Aucun changement du mode compact / etendu lui-meme (le champ `config.compact`
  et son toggle restent inchanges).
- Aucune deuxieme fenetre, aucune popup, aucune navigation multi-niveaux.
- Aucune internationalisation ni traduction.

## Details du design

### Champ `show_settings` dans `App`

```rust
// Dans la struct App (src/main.rs) :
show_settings: bool,
// Initialise a false dans App::new.
```

Ce champ n'est pas dans `Config` (pas de persistance). A chaque ouverture de
l'application, la vue principale est affichee.

### Declenchement de l'auto-play dans `App::new`

Apres l'initialisation de tous les champs de `App`, si `config.autoplay` est
vrai et que des dossiers sont configures (`!config.folders.is_empty()`), la
rotation demarre immediatement. Le point precis d'integration (appel direct dans
`new` ou drapeau `wants_autoplay` consomme a la premiere frame) est a decider
lors de l'implementation selon les contraintes COM de l'initialisation.

### Bouton Parametres dans `ui_panneau_bas`

Le bouton remplace les blocs conditionnels lignes 652-865 de src/ui.rs. La carte
Theme et les cases quittent `ui_panneau_bas` pour migrer dans la page Parametres.
La structure simplifiee du panneau du bas devient :

```
[section_separator]
[Demarrer / Arreter]          -- inchange
[Fond precedent | Fond suivant]  -- inchange
[Historique | Revoir en cours]   -- inchange
[section revue detaillee]        -- inchange
[carte statistiques (4 colonnes)]  -- inchangee
[Parametres]                     -- nouveau, pleine largeur, neutre
[actions destructives compact]   -- compact uniquement, inchange
[label statut]                   -- etendu uniquement, inchange
```

### Page Parametres dans `update`

La page Parametres est conditionnee par `self.show_settings` avant le rendu
des panneaux habituels. Elle utilise un `egui::CentralPanel` unique et remplit
la fenetre avec un `ScrollArea` vertical pour gerer les contenus longs
(notamment la liste des bannissements).

### Retro-compatibilite de `Config`

Le champ `autoplay` porte `#[serde(default)]`. Aucune fonction
`default_autoplay` n'est necessaire car `bool` implemente `Default` (valeur
`false`). Le pattern est identique a celui de `multi_videos` (ligne 89 de
src/config.rs) et de `compact` (ligne 92).

## Tests

Les tests sont ecrits AVANT l'implementation (rouge d'abord, vert apres).
La suite complete `cargo test` doit etre verte a l'issue de l'implementation.

### Tests dans `src/config.rs`

Reproduire le meme patron que les tests existants (`config_sans_multi_videos_migre_vers_false`,
`round_trip_preserve_multi_videos_true`).

**(a) Migration : config sans `autoplay` migre vers `false`**

```rust
#[test]
fn config_sans_autoplay_migre_vers_false() {
    let path = temp_path("autoplay_migr");
    std::fs::write(&path, r#"{"folders":[],"interval_secs":300}"#).unwrap();
    let loaded = Config::load(&path);
    assert!(!loaded.autoplay);
    let _ = std::fs::remove_file(&path);
}
```

**(b) Round-trip : `autoplay = true` est preserve**

```rust
#[test]
fn round_trip_preserve_autoplay_true() {
    let path = temp_path("autoplay_rt");
    let config = Config {
        folders: vec![],
        interval_secs: 300,
        banned: vec![],
        hotkeys: Hotkeys::default(),
        recursive: true,
        theme: ThemeMode::Auto,
        folder_sort: FolderSort::Ajout,
        multi_videos: false,
        compact: false,
        autoplay: true,
    };
    config.save(&path).unwrap();
    let loaded = Config::load(&path);
    assert!(loaded.autoplay);
    let _ = std::fs::remove_file(&path);
}
```

**(c) Declenchement de l'auto-play : test d'integration unitaire**

Verifier que, lorsque `config.autoplay == true` et que des dossiers sont
configures, l'etat `running` de l'application est `true` apres initialisation.
Ce test necessite un mock ou un constructeur de test de `App` ; sa forme precise
depend de l'architecture choisie lors de l'implementation (appel dans `new` ou
drapeau `wants_autoplay`). Le comportement attendu est : `app.running == true`
quand `config.autoplay == true && !config.folders.is_empty()`.

### Contrainte de non-regression

Les tests existants de `src/config.rs` doivent rester verts sans modification
(notamment `round_trip_preserve_les_donnees`, qui devra inclure le champ
`autoplay: false` dans la valeur construite a la main pour rester exhaustif).

### Contrainte de style

- `cargo fmt --all --check` vert.
- `cargo clippy --all-targets -- -D warnings` vert.
