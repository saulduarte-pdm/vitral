# Design — Contrôle et nettoyage des fonds d'écran

Date : 2026-06-21
Statut : validé (en attente de revue finale utilisateur)

## Contexte

Extension de Wallpaper Rotator (app Rust/egui native Windows 11, contexte MAO).
L'app existante fait : scan non récursif de dossiers, playlist mélangée sans
répétition, une image par moniteur via `IDesktopWallpaper` (COM), mode FIT,
timer dormant, persistance `config.json`, lancement optionnel au démarrage.

Le besoin : pouvoir revoir et nettoyer les images affichées (supprimer/bannir
une image qu'on ne veut plus), agir par écran, piloter la rotation au clavier
même quand la fenêtre est masquée, et faire de l'app un véritable utilitaire
d'arrière-plan (tray) plutôt qu'une fenêtre à garder ouverte.

## Objectifs

- Revue des images du lot courant et du lot précédent, une entrée par écran.
- Par écran : ouvrir l'image dans la visionneuse Windows, la bannir, ou
  l'envoyer à la Corbeille ; remplacement automatique sur cet écran si l'image
  traitée est celle actuellement affichée.
- Liste de bannissement persistée : une image bannie n'est plus jamais affichée,
  sans toucher au fichier.
- Suppression = envoi à la Corbeille (réversible).
- Raccourcis clavier globaux, personnalisables dans l'interface, avec détection
  de conflit.
- Icône dans la zone de notification (tray) ; la fenêtre se réduit dans le tray
  au lieu de quitter ; l'app vit en arrière-plan, invisible par défaut.

## Non-objectifs (hors périmètre, contraires au parti pris MAO)

- Sources en ligne (Flickr, Unsplash, Bing, etc.) : réseau + cache + décodage.
- Collages, cadres, légendes, horloge : nécessitent de décoder/composer les
  images en RAM.
- Miniatures/aperçus dans l'app : décodage d'images en RAM.
- Planning horaire (écarté par l'utilisateur).

## Contraintes préservées

- Aucune image décodée ou chargée en RAM côté app : on ne stocke que des chemins
  (`PathBuf`). Les aperçus passent par la visionneuse Windows.
- Aucune activité disque entre deux ticks : les actions (Corbeille, bannissement,
  sauvegarde config) sont déclenchées par l'utilisateur, jamais en arrière-plan.
- Pas de polling : raccourcis globaux et tray sont event-driven ; l'UI est
  réveillée par `ctx.request_repaint()`. Le comportement dormant est conservé.
- Code en anglais, commentaires/docstrings en français, pas d'emoji.

## Architecture

Modules existants modifiés et nouveaux modules :

- `config.rs` : nouveaux champs avec `#[serde(default)]` (compatibilité des
  `config.json` existants) :
  - `banned: Vec<PathBuf>` — images bannies.
  - `hotkeys: Hotkeys` — sous-structure des combinaisons (4 champs `String`).
- `scanner.rs` :
  - `Playlist::remove(&mut self, path: &Path)` — retire toutes les occurrences
    d'un chemin et corrige le curseur.
  - Le filtrage des images bannies se fait à la (re)construction de la playlist
    (dans `App::refresh`), pas dans `scan_folders` (qui reste pur).
- `shellops.rs` (nouveau) — opérations shell via le crate `windows` uniquement :
  - `recycle(path: &Path) -> windows::core::Result<()>` via `SHFileOperationW`
    avec `FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT` (chemin terminé par
    double nul).
  - `open_in_viewer(path: &Path)` via `ShellExecuteW` verbe `open`.
- `wallpaper.rs` :
  - `monitor_rect(dw, index) -> Result<RECT>` via `GetMonitorRECT`, pour
    afficher la résolution de chaque écran dans la revue.
- `hotkeys.rs` (nouveau) — wrapper `global-hotkey` :
  - enregistre/réenregistre les 4 raccourcis depuis la config ;
  - renvoie une erreur exploitable par action en cas de conflit (raccourci déjà
    pris) ;
  - installe un gestionnaire qui appelle `ctx.request_repaint()` à chaque évènement
    pour réveiller l'UI même fenêtre masquée ;
  - expose un récepteur d'évènements drainé dans `App::update`.
- `tray.rs` (nouveau) — wrapper `tray-icon` :
  - icône générée en RGBA dans le code (aucun fichier asset) ;
  - menu : Suivant, Pause/Reprise, Revoir en cours, Afficher la fenêtre, Quitter ;
  - récepteurs d'évènements (clic icône, menu) drainés dans `App::update`.
- `main.rs` — `App` gagne :
  - `current_batch: Vec<PathBuf>`, `previous_batch: Vec<PathBuf>` ;
  - `review: Option<ReviewKind>` où `ReviewKind` ∈ { Current, Previous } ;
  - état de capture de raccourci et messages de conflit ;
  - drainage des évènements hotkey/tray dans `update`.

## Flux de données

- `apply_next()` : avant d'écraser, `current_batch` est copié dans
  `previous_batch` ; le nouveau lot est appliqué ; `current_batch` est mis à jour.
  On ne manipule que des chemins.
- Revue (Ctrl/raccourci ou bouton/menu) : positionne `review`, puis ramène la
  fenêtre au premier plan (`ViewportCommand::Visible(true)` + `Focus`).
- Panneau de revue, une ligne par écran `i` :
  `Écran i (LxH) — nom_fichier` + boutons `[Ouvrir] [Bannir] [Corbeille]`.
  - Ouvrir : `shellops::open_in_viewer`.
  - Bannir : `config.banned.push(path)`, sauvegarde, `playlist.remove(path)`.
  - Corbeille : `shellops::recycle(path)`, `playlist.remove(path)`.
  - Remplacement auto : si `path == current_batch[i]` (revue Current), tirer
    `playlist.next_batch(1)`, appliquer sur l'écran `i`, mettre à jour
    `current_batch[i]`. En revue Previous (image non affichée), pas de
    remplacement.
- Suivant : `apply_next()`. Pause/Reprise : bascule `running`.

## Raccourcis clavier

Globaux (captés système-wide), personnalisables, persistés en texte parsable
(`global_hotkey::hotkey::HotKey` via `FromStr`/`Display`).

Défauts (base `Win+Shift`, peu conflictuelle pour du global ; évite `Ctrl+Alt`
qui = AltGr sur AZERTY, et les combos d'édition de texte) :

| Action | Défaut |
| --- | --- |
| Revoir images en cours | `Win+Shift+V` |
| Revoir images précédentes | `Win+Shift+B` |
| Image suivante maintenant | `Win+Shift+N` |
| Pause / Reprise | `Win+Shift+Espace` |

Personnalisation dans l'UI :
- Section « Raccourcis » : par action, combo actuel + bouton « Modifier » →
  mode capture (l'app lit la prochaine combinaison pressée via les évènements
  egui) → enregistrement. Bouton « Réinitialiser » → défauts.
- La capture enregistre la touche réellement pressée (insensible à la
  disposition clavier).
- Détection de conflit : si `global-hotkey` échoue à enregistrer (combo déjà
  pris), l'app affiche l'action en rouge avec « déjà utilisé » et conserve
  l'ancien raccourci ; aucun échec silencieux.

## Comportement fenêtre / tray / démarrage

- Fermeture (X) : interceptée (`close_requested` → `CancelClose` +
  `Visible(false)`). L'app ne quitte pas ; elle se réduit dans le tray.
- Réduction (minimize) : également masquée dans le tray (pas de bouton barre des
  tâches résiduel).
- Réaffichage : double-clic sur l'icône tray ou menu « Afficher la fenêtre ».
- Quitter : uniquement via le menu tray « Quitter ».
- Lancement :
  - manuel (raccourci/double-clic, sans argument) : fenêtre visible.
  - au démarrage de Windows : l'entrée Run est écrite sous la forme
    `"<exe>" --tray` ; la présence de `--tray` démarre l'app masquée dans le
    tray (silencieuse).

## Dépendances ajoutées

- `global-hotkey` (raccourcis globaux, intégration winit).
- `tray-icon` (icône zone de notification, intégration winit).
- Features `windows` ajoutées : `Win32_UI_Shell` (SHFileOperation, ShellExecute),
  `Win32_UI_WindowsAndMessaging` si nécessaire pour les constantes associées.

Corbeille et ouverture visionneuse : crate `windows` uniquement, pas de
dépendance supplémentaire.

## Découpage d'implémentation

Chaque phase se termine avec `cargo fmt --check`, `cargo clippy --all-targets
-- -D warnings`, `cargo test`, `cargo build --release` au vert.

1. Cœur sans hotkey/tray : suivi `current_batch`/`previous_batch` ; champ
   `banned` (config + migration `#[serde(default)]`) ; `shellops`
   (Corbeille/Ouvrir) ; `Playlist::remove` ; filtrage banni à la construction ;
   panneau de revue accessible par des boutons in-app « Revoir en cours / Revoir
   précédentes » ; remplacement auto par écran.
   Tests : `Playlist::remove`, round-trip et migration de `banned`.
2. Raccourcis globaux : module `hotkeys`, enregistrement depuis la config,
   actions Suivant/Pause/Revue, section UI de personnalisation + capture +
   détection de conflit. Champ `hotkeys` en config (migration).
   Tests : parsing/sérialisation des combinaisons, valeurs par défaut.
3. Tray + arrière-plan : module `tray`, icône, menu ; fermeture/réduction vers
   le tray ; argument `--tray` ; `startup::set_enabled` écrit `"<exe>" --tray`.

## Tests

- Automatiques (logique pure) : `Playlist::remove` (retrait, curseur,
  occurrences multiples) ; `config` round-trip + migration des nouveaux champs ;
  parsing des raccourcis et défauts.
- Vérification contrôlée ponctuelle (comme pour le registre) : un essai réel de
  `shellops::recycle` sur un fichier temporaire, confirmant l'envoi en Corbeille,
  retiré après coup.
- Manuel (COM/hotkeys/tray, non automatisable) : checklist README mise à jour.

## Checklist de test manuel (à ajouter au README)

- [ ] Ctrl/raccourci de revue « en cours » : liste correcte par écran.
- [ ] Revue « précédentes » : montre bien le lot d'avant.
- [ ] Ouvrir : ouvre l'image dans la visionneuse.
- [ ] Bannir : l'image disparaît de la rotation et ne revient plus (même après
      Rafraîchir) ; un remplacement s'affiche sur l'écran concerné.
- [ ] Corbeille : le fichier part à la Corbeille (récupérable) ; remplacement
      sur l'écran concerné.
- [ ] Suivant / Pause via raccourci, fenêtre masquée.
- [ ] Personnalisation d'un raccourci ; tentative d'un combo déjà pris →
      message de conflit.
- [ ] X et minimize → l'app reste active dans le tray (vérifier la rotation
      continue).
- [ ] Réaffichage depuis le tray ; Quitter depuis le tray ferme réellement.
- [ ] Lancement au démarrage : démarre masqué dans le tray.

## Questions ouvertes

Aucune bloquante. Les défauts de raccourcis sont indicatifs et modifiables dans
l'UI.
