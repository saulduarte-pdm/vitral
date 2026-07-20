# Systeme de design - Vitral

Document autoportant : centralise le systeme de design du projet Rust
"Vitral" (crate `vitral`, Cargo.toml) pour pouvoir le
reappliquer tel quel a une prochaine application. Toutes les valeurs citees
sont recopiees depuis le code source (aucune valeur inventee) ; les fichiers
sources sont indiques a chaque section.

Sources lues : `src/ds/tokens.rs`, `src/ds/widgets.rs`, `src/ds/icons.rs`,
`src/ui.rs`, `src/tray.rs`, `src/main.rs`, `Cargo.toml`.

---

## 1. Identite et ton

- Application utilitaire Windows 11 (rotation de fonds d'ecran multi-ecran),
  tourne en tache de fond avec icone de zone de notification (tray).
- Theme sombre par defaut (avec suivi du theme systeme possible), fond
  quasi noir. Deux accents de couleur issus de maquettes visuelles "Stitch" :
  orange (actions primaires) et violet (actions utilitaires).
- Sobriete assumee :
  - i18n maison sans crate de traduction (fonctions `tr(lang, TrKey::...)`,
    voir `src/i18n.rs`), libelles composes par segments et jamais par
    template pour rester grammaticalement corrects dans chaque langue.
  - Peu de dependances UI : `eframe`/`egui` 0.29, `lucide-icons` 1.24.0,
    `tray-icon` 0.19 (voir Cargo.toml section 3).
  - Aucune fioriture : composants dessines a la main (peinture directe via
    `ui.painter()`) plutot que d'empiler des widgets tiers, des que le
    layout par defaut d'egui ne convient pas (ex. centrage de bouton,
    alignement optique de glyphes).
  - Aucun emoji nulle part : ni dans le code, ni dans la documentation, ni
    dans l'UI. Les drapeaux de langue sont des IMAGES embarquees (RGBA),
    jamais des emoji (egui ne les rend pas correctement de toute facon).
- Le nom du produit est un nom propre : jamais traduit, jamais compose par
  template, et jamais ecrit en dur dans l'UI. Il vit dans une constante
  unique `APP_NAME` (`src/main.rs`), consommee par le titre de fenetre,
  l'en-tete de la vue etendue, l'en-tete et l'infobulle du tray et les
  titres de dialogues. Un renommage de produit ne doit toucher que cette
  constante, pas une dizaine de litteraux disperses.

---

## 2. Palette (src/ds/tokens.rs)

| Constante | Valeur hex | RGB | Role |
|---|---|---|---|
| `PRIMARY` | `#FD723B` | (253, 114, 59) | Orange maquette. Actions primaires : Demarrer/Arreter. |
| `ACCENT` | `#AE72F8` | (174, 114, 248) | Violet maquette. Actions utilitaires (navigation, revoir, gestion dossiers), selection et liens (`apply_style`). |
| `SURFACE` | `#2E2E2E` | (46, 46, 46) | Fond des boutons neutres et des cartes en theme sombre (`faint_bg_color`). |
| `BG_DARK` | `#0A0A0A` | (10, 10, 10) | Fond de fenetre et de panneau quasi noir en theme sombre. |
| `COLOR_ERROR` | `#DC2626` | (220, 38, 38) | Rouge : erreurs, action destructrice (Quitter en vue etendue). |
| `COLOR_WARNING` | `#EA580C` | (234, 88, 12) | Orange fonce : avertissements. |
| `COLOR_EMPTY` | `#EA580C` | (234, 88, 12) | Identique a `COLOR_WARNING` (etat "aucune image"). |

Couleurs de widgets sombres supplementaires posees dans `apply_style`
(theme `Dark` uniquement, non nommees en constantes) :

| Usage | Couleur | Role |
|---|---|---|
| `extreme_bg_color` | `rgb(24, 24, 24)` | Fond des champs de saisie, extremement sombre. |
| `widgets.inactive.weak_bg_fill` / `bg_fill` | `rgb(68, 68, 68)` | Boutons neutres inactifs, plus lumineux que les cartes pour ressortir. |
| `widgets.inactive.fg_stroke` | `gray(225)` | Texte des boutons neutres inactifs, eclairci. |
| `widgets.hovered.weak_bg_fill` | `rgb(84, 84, 84)` | Survol : legerement plus clair. |
| `widgets.hovered.fg_stroke` | `gray(245)` | Texte au survol. |
| `widgets.active.weak_bg_fill` | `rgb(100, 100, 100)` | Etat actif : encore plus clair. |
| `widgets.active.fg_stroke` | `gray(255)` (blanc) | Texte a l'etat actif. |

`apply_style` fixe aussi : `selection.bg_fill = ACCENT`,
`hyperlink_color = ACCENT`, coins arrondis (`rounding = RADIUS`) sur tous
les etats de widgets (noninteractive/inactive/hovered/active/open),
`window_rounding` et `menu_rounding`.

---

## 3. Typographie

### Fontes embarquees (src/ds/icons.rs, fonction `install_fonts`)

Chargement au demarrage, jamais a chaud (voir piege ci-dessous) :

1. Police systeme Windows 11 en tete de la famille `Proportional` :
   `C:\Windows\Fonts\SegUIVar.ttf` (Segoe UI Variable) en priorite, repli
   sur `segoeui.ttf` (Segoe UI) si absente. Aucun panic si les fichiers
   sont introuvables (les polices par defaut d'egui restent).
2. Fonte Lucide (`lucide_icons::LUCIDE_FONT_BYTES`, embarquee au
   compile-time via `include_bytes!`/crate) ajoutee en FIN de liste des
   familles `Proportional` et `Monospace` : sert de fallback glyphes pour
   les icones, sans jamais perturber le rendu du texte normal.
3. Famille nommee `"accent"` (`FontFamily::Name("accent")`) : Bahnschrift
   (`C:\Windows\Fonts\bahnschrift.ttf`, DIN moderne fournie avec
   Windows 10/11) en tete, repli sur Segoe UI Semibold
   (`seguisb.ttf`). Cette famille reprend ensuite toute la pile
   `Proportional` (texte + Lucide) pour que les glyphes non couverts
   restent rendus. Utilisee pour les libelles forts "Ecran N" et "Theme"
   via `accent_font(size)`.

### Piege egui : installation des fontes (src/main.rs)

`ctx.set_fonts(...)` n'est effectif qu'a partir de la frame SUIVANTE, pas
immediatement. Or la famille `"accent"` est utilisee des le tout premier
rendu. Consequence : installer les fontes dans `App::update()` panique
("not bound to any fonts"). La regle retenue est donc : les fontes ET le
style (`apply_style`) sont installes UNE SEULE FOIS, dans la closure passee
a `eframe::run_native`, AVANT la creation de `App` :

```rust
let result = eframe::run_native(
    APP_NAME,
    options,
    Box::new(move |cc| {
        // Fontes installees AVANT la premiere frame : ctx.set_fonts ne prend
        // effet qu'au debut de la frame suivante, or la famille "accent"
        // (libelles Ecran/Theme) est utilisee des le premier rendu -- l'installer
        // dans update() paniquerait ("not bound to any fonts").
        crate::ds::install_fonts(&cc.egui_ctx);
        crate::ds::apply_style(&cc.egui_ctx);
        Ok(Box::new(App::new(start_hidden, primary)))
    }),
);
```

A reappliquer telle quelle sur toute prochaine app eframe/egui : jamais de
`set_fonts`/fontes custom dans `update()`.

### Echelle de tailles de texte (src/ds/tokens.rs)

| Constante | Valeur | Usage |
|---|---|---|
| `TEXT_HEADING` | 32.0 | Titres. |
| `TEXT_BODY` | 18.0 | Corps de texte, style `TextStyle::Body` et `TextStyle::Button`. |
| `TEXT_SMALL` | 13.0 | Texte petit, style `TextStyle::Small`. |
| `TEXT_BTN_FULL` | 22.0 | Texte des boutons pleine largeur (Parametres, Quitter, Retour, Vue etendue). |
| `TEXT_BTN_XL` | 26.0 | Texte du bouton principal Demarrer/Arreter : le plus grand des boutons, action centrale de l'app. |
| `TEXT_LABEL_LG` | 20.0 | Libelles forts des cartes compactes (Ecran N, Theme). |
| `TEXT_LABEL_XL` | 24.0 | Libelle "Theme" seul sur sa ligne. |
| `STAT_TEXT_SIZE` | 16.0 | Texte des colonnes de la carte de statut (entre Small et Body). |
| `STAT_POWER_COMPACT_SIZE` | 22.0 | Glyphe Power de la ligne Parametres/intervalle/demarrage, dimensionne pour tenir dans un bouton `BTN_H_MD`. |

Ordre garanti par les tests d'invariants de `tokens.rs` :
`TEXT_BODY < TEXT_BTN_FULL < TEXT_BTN_XL < TEXT_HEADING`.

---

## 4. Geometrie et espacements (src/ds/tokens.rs, src/main.rs)

### Rayons et hauteurs

| Constante | Valeur | Usage |
|---|---|---|
| `RADIUS` | 8.0 | Rayon de coin unifie (widgets standard, style Windows 11). |
| `RADIUS_LG` | 12.0 | Rayon elargi pour cartes et gros boutons. |
| `BTN_H_LG` | 48.0 | Hauteur minimale des gros boutons pleine largeur (Demarrer/Arreter, dossiers). |
| `BTN_H_MD` | 44.0 | Hauteur minimale des boutons de navigation a demi-largeur. |

### Fenetre et espacements

| Constante | Valeur | Usage |
|---|---|---|
| `WINDOW_MIN_W` | 520.0 | Largeur minimale de fenetre. |
| `COMPACT_W` | 400.0 | Largeur en mode compact (plus etroite que le mode etendu). |
| `REVIEW_W` | 800.0 | Plafond de largeur quand la revue (historique) est ouverte. |
| `REVIEW_SLACK_W` | 8.0 | Respiration ajoutee a droite du texte dans la largeur ajustee de la revue. |
| `WINDOW_MIN_H` | 260.0 | Hauteur minimale de fenetre. |
| `TRAY_MARGIN` | 8.0 | Marge par rapport au bord de la zone de travail (cote tray). |
| `SPACING_XS` | 4.0 | Espacement vertical fin. |
| `SPACING_SM` | 6.0 | Espacement intermediaire (reserve, non utilise actuellement dans le binaire). |
| `SPACING_MD` | 12.0 | Espacement de section (reserve, non utilise actuellement dans le binaire). |
| `SCROLL_REVIEW_H` | 160.0 | Hauteur de zone de defilement de la revue. |
| `SCROLL_BAN_H` | 130.0 | Hauteur de zone de defilement de la liste des bannis. |
| `FILTER_INPUT_W` | 130.0 | Largeur du champ de filtre. |
| `COMPACT_PADDING_H` | 24.0 | Marge horizontale cumulee des deux panels (CentralPanel + BottomPanel) en mode compact, valeur empirique couvrant paddings internes + separateur. |

Padding des boutons pose globalement dans `apply_style` :
`style.spacing.button_padding = egui::vec2(12.0, 6.0)`.

### Ancrage bas-droite de la fenetre (src/main.rs)

La fenetre s'ancre en BAS-DROITE de la zone de travail, pres de la zone de
notification (tray), avec compensation de la bordure de redimensionnement
invisible de Windows 10/11 :

- `bordure_invisible(ppp)` mesure la bordure invisible via
  `GetSystemMetrics(SM_CXSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER)`,
  convertie de pixels physiques en points logiques via le facteur `ppp`.
- `ANCRAGE_RETRAIT = 3.0` (points logiques) : la metrique Windows brute (8)
  depasse la bordure reellement visible (7) d'un pixel, ET l'utilisateur
  veut voir le bord gris de la fenetre 1-2 px EN DEDANS du coin plutot
  qu'affleurant exactement (choix explicite du 2026-07-18, calibre
  visuellement). D'ou :
  `compensation_ancrage_from_bordure(bordure) = (bordure - ANCRAGE_RETRAIT).max(0.0)`.
- Cote gauche : marge `TRAY_MARGIN` (8.0). En haut : bord exact de la zone
  de travail (la vue etendue pleine hauteur pose sa barre de titre au ras
  du haut, retour utilisateur 2026-07-19). Cote bas-droit : tolerance de
  `bordure` (meme tolerance que l'ancrage tray, pour qu'un depli de la vue
  ne deplace pas une fenetre deja ancree).
- Priorite au bord haut/gauche si la fenetre est plus grande que la zone de
  travail (barre de titre toujours accessible).
- Vue etendue : hauteur pleine (occupe toute la hauteur de la zone de
  travail), contrairement au mode compact qui est plus court.

Choix REJETE documente : ancrage haut-droite essaye puis explicitement
rejete par retour utilisateur (voir section 9).

---

## 5. Composants (src/ds/widgets.rs)

Tous les composants suivent le meme principe : peinture directe via
`ui.painter()` plutot que d'empiler les widgets standard d'egui des que le
layout par defaut ne convient pas (notamment pour un centrage reel du
contenu).

| Fonction | Apparence | Usage |
|---|---|---|
| `card(ui, contents)` | Fond `faint_bg_color` (suit le theme), coins `RADIUS_LG`, marge interne 12 px, largeur = disponible. | Conteneur de section (cases a cocher Parametres, bloc Ecrans, etc.). |
| `button_primary_full(ui, glyph, text)` | Pleine largeur, hauteur `BTN_H_LG`, fond `PRIMARY` (orange), texte blanc `TEXT_BTN_XL`, glyphe Lucide + texte peints a la main avec un decalage vertical calibre `GLYPH_PRIMARY_DY = 3.0` (le glyphe Lucide flotte trop haut par rapport au texte dans une galley unique). | Bouton Demarrer/Arreter, action centrale de l'app. |
| `button_danger_sized(ui, text, w)` | Taille explicite (w, `BTN_H_MD`), fond `COLOR_ERROR` (rouge), texte blanc `TEXT_BTN_FULL`, coins `RADIUS_LG`. | Actions de sortie (Quitter en vue etendue). |
| `button_primary_sized` / `button_utility_sized` | Taille explicite (w, `BTN_H_MD`), fond `PRIMARY`/`ACCENT`, texte blanc centre, coins `RADIUS_LG`. | Boutons dimensionnes explicitement, primaires ou utilitaires. |
| `button_neutral_sized(ui, text, w, h)` | Fond par defaut du theme, texte centre, coins `RADIUS_LG`. Accepte `WidgetText` (RichText/LayoutJob : icone + texte). | Bouton Parametres, actions neutres. |
| `button_icon_text_centered` | Icone bitmap optionnelle + glyphe Lucide colore optionnel + texte, le TOUT reellement centre horizontalement (peint a la main). `enabled=false` attenue et desactive le clic. | Selecteur de langue, boutons Retour/Vue etendue avec icone. |
| `button_danger` / `small_button_danger` | Fond secondaire du theme, texte en `COLOR_ERROR`. | Actions destructives discretes. |
| `button_utility` / `small_button_utility` | Fond `ACCENT`, texte blanc. | Actions utilitaires de taille normale/compacte. |
| `pill_selected(ui, selected, text)` | Selectionne : fond `ACCENT`, texte blanc, coins `RADIUS_LG`. Non selectionne : fond transparent, sans bordure. | Pilules d'un selecteur segmente (ex. Theme Clair/Sombre/Auto). |
| `segmented_track(ui, contents)` | Cadre sombre (`extreme_bg_color`) arrondi (`RADIUS_LG`), marge interne 4 px, contenu en ligne. | Piste contenant les pilules `pill_selected`. |
| `stat_chip(ui, value, label, color, w)` | Fond `faint_bg_color`, coins `RADIUS_LG`, largeur imposee, "valeur + libelle" centre en une seule galley. | Puces de statistiques (chips). |
| `status_label(ui, text, kind)` | Texte colore selon `StatusKind::Error/Warning/Empty` (`COLOR_ERROR`/`COLOR_WARNING`/`COLOR_EMPTY`). | Messages de statut semantiques. |
| `setting_checkbox(ui, value, label)` | Checkbox standard, retourne `true` si la valeur a change. | Cases a cocher de la carte Parametres. |
| `label_slot_accent` | Libelle en famille `"accent"` (Bahnschrift) dans un slot de largeur fixe `LABEL_SLOT_W = 96.0`, avec compensation OPTIQUE verticale calibree par ligne (`tweak` : 0.2 pour "Ecran N", 0.4 pour "Theme") car Bahnschrift a peu de jambages et parait trop haute au centrage geometrique pur. | Libelles forts "Ecran N :" / "Theme :" alignes sur un meme bord gauche. |
| `label_elide_px` / `label_elide_px_weak` | Elision de texte par la GAUCHE base sur une mesure en pixels reelle (jamais `Label::truncate()`, qui provoque une boucle de repaint permanente -- piege documente). | Chemins de fichiers longs, avec tooltip du chemin complet. |

### Cases a cocher dans une carte Parametres (src/ui.rs)

La carte Parametres regroupe 5 cases a cocher dans un seul `card(ui, ...)` :
inclure les sous-dossiers, plusieurs videos simultanees, lancer au
demarrage de Windows, lancer la rotation au demarrage de l'app, et
"Toujours demarrer en vue etendue" (`ChkDemarrerVueEtendue`, agit sur
`config.start_expanded`, n'affecte que le PROCHAIN lancement, pas la
session en cours).

### Ligne "Demarrage | Parametres | Intervalle" en trois blocs a pilules

Rangee construite de DROITE A GAUCHE (`Layout::right_to_left`), ancree au
bord HAUT (`Align::Min`) pour que les trois blocs partagent le meme top :

1. Pilule "Intervalle" (bord droit) : titre dans sa pilule grise (fond
   `widgets.inactive.weak_bg_fill`, coins `RADIUS_LG`) + champ numerique
   d'intervalle + libelle "s" (secondes).
2. Bouton "Parametres" au centre, neutre (`button_neutral_sized`), absorbe
   toute la largeur restante.
3. Pilule "Demarrage" (bord gauche) : titre dans sa pilule + glyphe Power
   Lucide cliquable (bouton transparent), colore en `ACCENT` si
   `launch_at_startup` est actif, sinon `weak_text_color()`.

Chaque titre de bloc vit dans SA PROPRE pilule grise separee plutot que
d'etre juxtapose a un autre titre : evite une impression de decalage visuel
entre deux mots dont les hampes/jambages different.

### Champ intervalle + bouton Power carre

Le champ d'intervalle est un champ numerique suivi du libelle "s", inscrit
dans la pilule "Intervalle" decrite ci-dessus. Le glyphe Power (Lucide,
taille `STAT_POWER_COMPACT_SIZE = 22.0`) est peint dans un bouton
transparent carre au centre de la pilule "Demarrage".

### Chips de dossiers

`stat_chip` sert de brique pour les puces/chips affichant une paire
valeur+libelle sur fond `faint_bg_color`, coins `RADIUS_LG`, largeur
imposee, texte compose en une seule `LayoutJob` pour un centrage exact.

---

## 6. Iconographie

### Fonte Lucide embarquee (src/ds/icons.rs, Cargo.toml)

Crate `lucide-icons = "1.24.0"`. Les octets de la fonte
(`lucide_icons::LUCIDE_FONT_BYTES`) sont embarques au compile-time et
inseres en FIN de liste des familles `Proportional` et `Monospace` (jamais
en tete, pour ne pas perturber le rendu texte). `pub use lucide_icons::Icon`
expose l'enum de glyphes ; `icon_label(icon, text)` compose un libelle
"glyphe texte" (`format!("{} {}", char::from(icon), text)`).

Exemples de glyphes utilises et leur role (releves dans `src/ui.rs`) :

| Glyphe | Role |
|---|---|
| `Icon::Play` / `Icon::Square` | Demarrer / Arreter (bouton principal). |
| `Icon::SkipBack` / `Icon::SkipForward` | Fond precedent / Fond suivant. |
| `Icon::History` | Revoir (historique). |
| `Icon::Eye` | Action de revue/apercu. |
| `Icon::Monitor` | Represente un ECRAN, prefixe des libelles "Ecran N" (glyphe + numero, au lieu du seul texte "Ecran N"). |
| `Icon::Settings` | Bouton Parametres. |
| `Icon::Power` | Glyphe de la pilule Demarrage (lancement au demarrage de Windows). |
| `Icon::LogOut` | Quitter (glyphe rouge `COLOR_ERROR` dans le bouton Quitter compact, et dans le bouton Quitter pleine largeur en vue etendue). |
| `Icon::Maximize2` / `Icon::Minimize2` | Bascule vers la vue etendue / vers la vue compacte. |
| `Icon::ArrowLeft` | Bouton Retour (vue Parametres -> vue principale). |
| `Icon::Keyboard` | Definir un raccourci clavier. |
| `Icon::RotateCcw` | Reinitialiser (raccourcis, cycle, dossiers). |
| `Icon::Trash2` | Supprimer (banni, dossier). |
| `Icon::Undo2` | Annuler une suppression. |
| `Icon::FolderOpen` / `Icon::FolderPlus` / `Icon::Folder` | Gestion de dossiers (ouvrir, ajouter, chip dossier). |
| `Icon::RefreshCw` | Rafraichir. |
| `Icon::Filter` | Filtrer. |
| `Icon::Ban` | Bannir. |
| `Icon::X` | Fermer / effacer. |

### Drapeaux = images embarquees, jamais d'emoji

Le selecteur de langue (`ui_selecteur_langue` dans `src/ui.rs`) charge deux
textures RGBA embarquees au compile-time
(`include_bytes!("../assets/stitch/flag-fr-24.rgba")` et
`flag-en-24.rgba`), taille 24x16 en mode compact et 36x24 en vue etendue.
Le bouton affiche UNIQUEMENT le drapeau de la langue courante (drapeau
seul, sans code ni nom de langue a cote). Repli texte "FR"/"EN" (meme
geometrie) uniquement si la texture n'est pas encore chargee. Le popup
qui s'ouvre au clic liste les deux drapeaux seuls, cliquables directement
(pas de selection textuelle intermediaire quand les textures sont
chargees).

### Icones colorees dans le menu tray

Voir section 7.

---

## 7. Tray et fenetres systeme (src/tray.rs)

- Popups sombres : `activer_menus_sombres()` appelle l'API non documentee
  `SetPreferredAppMode` de `uxtheme.dll` par ordinal 135 (signature C
  `int SetPreferredAppMode(int mode)`, `mode=1` = AllowDark), chargee via
  `LoadLibraryA` + `GetProcAddress(hmod, PCSTR(135usize as *const u8))`.
  Doit etre appelee AVANT la creation du `Menu`. Ordinal stable depuis
  Windows 10 1903, utilise par de nombreux projets open source (winit,
  tauri, everything).
- Detection du theme systeme : `theme_apps_sombre()` lit la valeur DWORD
  `AppsUseLightTheme` dans
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`
  (0 = sombre, 1 ou absent = clair) via `RegGetValueW`.
- Icones de menu colorees selon le role (fonction `charger_icone_menu`,
  RGBA 16x16 embarque, `include_bytes!`) :
  - Actions de LECTURE (demarrer, suivant, precedent, pause) : orange,
    memes couleurs dans les deux themes (fichiers `*-color-16.rgba`).
  - Actions UTILITAIRES (seek par ecran, revoir, ouvrir la fenetre) :
    violet, memes couleurs dans les deux themes.
  - Icone applicative de l'en-tete ("app") : en couleurs natives du logo.
  - Seuls "ecran-noir" (blackout) et "quitter" restent monochromes et
    suivent le theme systeme : glyphe clair (`-light-16`) si le theme est
    sombre, glyphe fonce (`-dark-16`) sinon.
- Icone de zone de notification (32x32, `make_icon`) : logo "stitch"
  (moniteur + montagnes) en couleurs quand la rotation est ACTIVE
  (`tray-active-32.rgba`), version grisee quand elle est en PAUSE
  (`tray-pause-32.rgba`). Reflete donc l'etat de rotation en un coup
  d'oeil.
- Structure du menu (ordre de la maquette stitch) : en-tete cliquable
  (icone appli + nom du produit `APP_NAME`, ouvre la fenetre) -> separateur
  -> Demarrer/Arreter, Suivant, Precedent, Pause -> separateur -> items de
  seek par ecran actif (+1 min / +10 min) -> separateur -> Ouvrir la
  fenetre principale, Revoir -> separateur -> Ecran noir, Quitter.
- Piege de reveil de la boucle eframe : le handler `MenuEvent` s'execute
  sur le fil principal PENDANT la boucle modale `TrackPopupMenu`.
  `ctx.request_repaint()` appele depuis ce fil ne reveille pas la boucle
  winit en attente (delai de plusieurs secondes observe). Solution : un
  thread waker dedie dort sur une `Condvar`, reveille par le handler, qui
  appelle `request_repaint()` en CROSS-THREAD (ca, ca reveille bien la
  boucle). Aucun polling au repos.

---

## 8. Preferences utilisateur transverses (a reappliquer telles quelles)

- JAMAIS d'emoji, nulle part : ni dans le code, ni dans la documentation,
  ni dans l'UI. Les drapeaux sont des images embarquees, jamais des
  caracteres emoji.
- Sobriete : peu de dependances (voir Cargo.toml, section 3), modules
  maison preferes a une dependance des que la logique reste simple
  (i18n maison, elision de texte maison plutot que `Label::truncate()`).
- Boutons larges et lisibles, textes de boutons agrandis par rapport aux
  tailles par defaut d'egui : `TEXT_BTN_FULL = 22.0` pour les boutons
  pleine largeur usuels, `TEXT_BTN_XL = 26.0` pour le bouton d'action
  centrale (Demarrer/Arreter).
- Fenetre utilitaire ancree bas-droite pres de la zone de notification,
  avec compensation fine (au pixel pres) de la bordure invisible Windows ;
  pleine hauteur en vue etendue.
- Quand une detection automatique est ambigue, donner le controle a
  l'utilisateur plutot que de deviner : exemple, cases "Utiliser l'ecran N"
  dans la carte Ecrans des Parametres, pour exclure manuellement un ecran
  allume cote systeme mais eteint physiquement (cas non detectable par les
  API Windows).
- Validation visuelle iterative : les details fins sont calibres au pixel
  avec retour utilisateur direct, pas devines a priori. Exemples concrets
  dans le code : `ANCRAGE_RETRAIT = 3.0` (bordure de fenetre), le facteur
  `tweak` de `label_slot_accent` (0.2 pour "Ecran N", 0.4 pour "Theme"),
  `GLYPH_PRIMARY_DY = 3.0` (decalage vertical du glyphe dans le bouton
  Demarrer/Arreter).

---

## 9. Choix rejetes (anti-patterns a ne pas reproduire)

- Ancrage de fenetre en HAUT-DROITE : essaye, puis rejete par retour
  utilisateur au profit d'un ancrage BAS-DROITE permanent pleine hauteur
  (voir section 4 et memoire projet "fenetre-ancrage-haut-droite").
- `Icon::Tv` pour representer un ecran : `Icon::Monitor` a ete retenu a la
  place (voir section 6, glyphe utilise devant "Ecran N").
- Emoji comme drapeaux de langue : impossible a bien rendre dans egui et de
  toute facon interdit par la regle "aucun emoji" (section 8) ; des images
  RGBA embarquees sont utilisees a la place (section 6).
- Nom de la langue affiche a cote du drapeau dans le selecteur : rejete au
  profit du drapeau SEUL (voir `ui_selecteur_langue`, section 6) -- plus
  compact, la langue courante est deja portee par le drapeau lui-meme.

---

## Divergences constatees entre le prompt de redaction et le code reel

- Les fichiers `tokens.rs`, `widgets.rs` et `icons.rs` ne sont pas
  directement a la racine de `src/` mais dans le sous-module `src/ds/`
  (`src/ds/tokens.rs`, `src/ds/widgets.rs`, `src/ds/icons.rs`). Chemins
  corriges dans ce document.
- Tous les autres elements demandes par le prompt (tokens exacts dont
  `TEXT_BTN_FULL`/`TEXT_BTN_XL`, helpers de `widgets.rs`, fonte Lucide,
  structure de `ui.rs`, menu tray avec icones colorees et ordinal 135,
  piege `set_fonts`/`run_native`, `ANCRAGE_RETRAIT`, versions de
  Cargo.toml) ont ete retrouves tels quels dans le code et sont recopies
  fidelement ci-dessus.
