# Alt+Tab et barre des taches pendant que la fenetre est "masquee"

Date : 2026-07-22.

## Constat

Le "masquage" de la fenetre principale (fermeture par X, minimisation, action
tray Masquer) n'est pas un vrai masquage : `hide_to_tray` (src/main.rs) envoie
`ViewportCommand::OuterPosition(OFFSCREEN_POS)`, qui deplace la fenetre a
(-32000, -32000) au lieu de la rendre invisible. C'est deliberement le cas
depuis l'origine du mecanisme tray : un vrai `Visible(false)` figerait la
boucle de rendu eframe, donc la rotation de fond d'ecran et le traitement du
menu tray, tant que la fenetre reste masquee.

Consequence non voulue : une fenetre simplement deplacee hors ecran reste une
fenetre normale du point de vue du shell Windows. Elle continue d'apparaitre
dans la liste Alt+Tab et dans la barre des taches, alors qu'elle est cense
etre invisible et que l'acces a l'application passe par l'icone du tray. Ca
casse la promesse d'un outil discret.

## Piste ecartee : `ViewportBuilder::with_taskbar(false)`

Deja pose au demarrage dans `main()` (`main.rs`), ce reglage ne resout pas le
probleme a l'execution : winit l'implemente via `ITaskbarList::DeleteTab`, qui
retire uniquement le bouton de la barre des taches. L'entree Alt+Tab n'est pas
touchee. De plus, il n'existe aucune `ViewportCommand` runtime pour faire
varier ce reglage entre les etats masque et visible : il n'est applicable
qu'une fois, a la construction du viewport.

## Solution retenue : style etendu Win32 `WS_EX_TOOLWINDOW`

Une fenetre qui porte le bit de style etendu `WS_EX_TOOLWINDOW` est exclue a
la fois d'Alt+Tab et de la barre des taches. On pose ce bit au masquage et on
le retire a l'affichage, directement via l'API Win32 (`GetWindowLongPtrW` /
`SetWindowLongPtrW`), independamment du chemin winit/eframe.

### Recuperation du HWND

`eframe::Frame` implemente `raw_window_handle::HasWindowHandle`. Le HWND est
resolu une seule fois, a la premiere frame ou `frame.window_handle()` renvoie
un `RawWindowHandle::Win32`, et memorise dans `App::hwnd: Option<isize>` (voir
`app_update.rs::update`). Si le handle n'est pas Win32 (ne devrait pas arriver
sur ce backend, mais reste possible en theorie), `hwnd` reste `None` et la
fonctionnalite se desactive silencieusement — jamais de panique.

### Fonctions (`src/window.rs`)

- `ex_style_pour_etat(ex: u32, masquee: bool) -> u32` : fonction pure, testee.
  Pose ou retire le bit `WS_EX_TOOLWINDOW` sur le style d'entree, sans toucher
  aux autres bits.
- `appliquer_ex_style_masquage(hwnd_raw: isize, masquee: bool)` : lit le style
  courant, calcule le nouveau via `ex_style_pour_etat`, ne fait rien si le
  style est deja celui attendu (evite l'operation a chaque frame), sinon
  l'ecrit puis force un cycle `ShowWindow(SW_HIDE)` / `ShowWindow(SW_SHOWNOACTIVATE)`.

### Pourquoi la danse ShowWindow

Un changement de `WS_EX_TOOLWINDOW` sur une fenetre deja affichee n'est pas
repris de facon fiable par le shell (la barre des taches en particulier) sans
un cycle masquage/reaffichage qui force sa relecture. Cette danse n'a pas
d'impact visuel dans ce projet precisement parce que, dans les deux
transitions ou elle est declenchee, la fenetre est deja hors ecran au moment
de l'appel :

- au masquage (`hide_to_tray`), le style est applique APRES l'envoi de
  `OuterPosition(OFFSCREEN_POS)` : la fenetre est deja hors champ visuel ;
- a l'affichage (`show_from_tray`), le style est applique AVANT
  `ViewportCommand::Focus`, et la position reelle (ancrage tray) n'est
  reappliquee par le systeme existant qu'apres stabilisation de la taille via
  `wants_tray_anchor` — donc la fenetre est encore a sa position hors ecran
  precedente au moment de la danse ShowWindow.

### Cablage

- `hide_to_tray` : applique `appliquer_ex_style_masquage(hwnd, true)` apres
  `OuterPosition` et la pose de `self.hidden = true`.
- `show_from_tray` : applique `appliquer_ex_style_masquage(hwnd, false)` AVANT
  `ViewportCommand::Focus`, pour que la fenetre soit redevenue normale au
  moment ou elle recoit le focus.
- Demarrage `--tray` : la fenetre nait masquee (hors ecran) sans passer par
  `hide_to_tray`. Le style correct est applique dans `update()`, au moment ou
  le HWND devient connu pour la premiere fois, via
  `appliquer_ex_style_masquage(hwnd, self.hidden)`.

## Validation manuelle

Verifications que l'auteur du chantier ne peut pas faire depuis un
environnement sans interface graphique interactive ; a faire par
l'utilisateur sur une machine Windows reelle :

Note : `with_taskbar(false)` etant pose en permanence a la construction du
viewport, l'application n'a de toute facon jamais de bouton dans la barre des
taches, masquee ou non. Le changement observable de ce chantier porte donc
uniquement sur la liste Alt+Tab ; le bit `WS_EX_TOOLWINDOW` couvre les deux,
mais la barre des taches etait deja traitee.

1. Lancer l'application normalement, la masquer (X, minimiser, ou "Masquer"
   depuis le tray) : elle doit disparaitre de la liste Alt+Tab.
2. Depuis l'icone du tray, choisir "Afficher" (ou equivalent) : la fenetre
   doit reapparaitre normalement, prendre le focus, et redevenir presente dans
   Alt+Tab.
3. Pendant que la fenetre est masquee, verifier que la rotation de fond
   d'ecran continue de se declencher a l'intervalle configure, et que le menu
   tray reste reactif (Suivant / Precedent / Pause / etc.) — confirme que la
   danse `ShowWindow` interne a `appliquer_ex_style_masquage` n'a pas fige la
   boucle eframe.
4. Lancer l'application avec l'argument `--tray` : elle doit demarrer
   directement masquee (hors ecran) et deja absente d'Alt+Tab, sans etape
   intermediaire visible.
