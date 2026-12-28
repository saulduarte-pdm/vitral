# Changelog

Toutes les modifications notables de ce projet sont documentées dans ce fichier.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/),
et le projet adhère au [versionnage sémantique](https://semver.org/lang/fr/).

## [Non publié]

### Corrigé

- **Raccourcis globaux** : garder un raccourci enfoncé n'occupe plus un cœur du
  processeur jusqu'au relâchement.
- **Icône de la zone de notification** : après un survol, un minuteur de 15 ms
  pouvait continuer à tourner une fois le curseur parti. Il s'arrête désormais.
- **Analyse des dossiers** : en mode « hors favoris », chaque média était comparé
  à tous les favoris un par un, ce qui occupait un cœur plusieurs dizaines de
  secondes sur une grande collection. La recherche est maintenant immédiate.

### Modifié

- Dépendances : `global-hotkey` 0.11, `tray-icon` 0.29, `rfd` 0.18, `rand` 0.10,
  `sha2` 0.11. Le menu de l'icône s'ouvre au relâchement du clic droit.

## [0.21.0] — 2026-12-27

Depuis `v0.20.0` (2026-09-09).

### Ajouté

- **Interface Moderne** : seconde présentation, choisie dans Paramètres →
  Général → Interface ou dans le menu tray. Une nouvelle installation
  s'ouvre en Moderne ; une installation existante garde Legacy, inchangée. `--moderne` et `--legacy` forcent l'une ou l'autre
  pour une seule exécution, sans rien écrire.
- **Couleurs personnalisées** (Moderne) : Paramètres → Général → Thème →
  « Perso », six modèles en un clic, ou un fond et une couleur principale au
  choix. Les textes restent lisibles
  quel que soit le choix ; pause, favori, suppression et types gardent leur
  teinte. L'habillage Perso de Legacy est indépendant et ne change pas.
- **Choisir puis poser** (Moderne) : choisir un fichier pour un écran dans son
  historique, les favoris ou le disque ne change rien ; « Poser » l'applique à
  cet écran seulement. Un échec de pose s'affiche sur la voie de l'écran.
- **Suivant par écran** (Moderne) : un écran avance, les autres gardent leur
  fond et leur vidéo.
- **Gel par écran** : une fenêtre maximisée ou en plein écran arrête la rotation
  et la vidéo de cet écran seulement. Le bureau, le calque Cursor et le clavier
  tactile ne déclenchent pas le gel. Les autres écrans continuent.
- **Hors favoris** : mutex avec « Jouer les favoris » (case, libellé compacte,
  tray, `config.json`). Le scan exclut les favoris.
- **Pipe local** `\\.\pipe\vitral-acp-v1` : même utilisateur, même session.
  Vitral reste utilisable si le pipe échoue. Contrôle local du même poste
  (état, pause, Démarrer/Arrêter, STOP, suivant/précédent, suivant sur un seul
  écran, profil actif, favoris, hors favoris, interface, modèle de couleurs).
  Pas d'API publique ni d'adaptateur.
- **Accrochage à la barre** : case « Accrocher la fenêtre à la barre »
  (Paramètres, écrans), cochée par défaut. La fenêtre se colle à la tranche
  de la barre (haut, bas, gauche, droite) ; décochée, elle revient au coin
  bas-droit.
- **Corbeille tray** : dans le sous-menu d'un écran, Corbeille juste avant
  Ouvrir. Le fond courant part à la Corbeille Windows.
- **Étoile tray** : devant « Écran N » lorsque le fond affiché est un favori.
- **Overlay compacte** : les messages de statut s'affichent dans la bande,
  sans rangée dédiée. Durée 3 / 5 / 8 s. La hauteur de la bande ne change pas
  entre l'état calme et l'overlay.
- **Dossiers** : « Tout recommencer », avec confirmation, à côté de
  « Tout supprimer ».
- **Écran de veille Windows** : case « Écran de veille Windows » dans
  Paramètres, bande système, à côté de « Lancer au démarrage ». Décochée par
  défaut. Cochée, elle désigne `vitral.scr` (même binaire, à côté de
  `vitral.exe`) dans `HKCU\Control Panel\Desktop`. Décochée, elle retire
  cette désignation seulement si c'est déjà Vitral. Rien n'est inscrit à
  l'installation. La veille affiche l'amorce (images du prochain démarrage),
  une par écran ; un écran sans image reste noir et couvert. Aucune image
  utilisable, case décochée, « Configurer » (`/c`) ou STOP d'une instance
  ouverte : sortie immédiate, bureau inchangé. `state.json` n'est pas écrit.
  Si Vitral tourne, la vidéo et la minuterie gèlent le temps de la veille,
  puis reprennent au mouvement. Le délai et la sortie (souris, clavier)
  restent ceux de Windows.

### Modifié

- **Icône** : un V en deux verres sur un carreau violet remplace l'écran au
  soleil couchant (exécutable, fenêtre, menu et zone de notification). Elle
  reste grise quand la rotation est arrêtée.
- **Profil par défaut** : libellé raccourci en « Défaut » (six langues) ; l'ancien
  était coupé. Les profils enregistrés ne changent pas.
- **STOP** : tant que l'écran est noir, seuls STOP (désarmer) et Arrêter
  changent l'état. Zaps, pause, tick et puits sont verrouillés. Le second
  STOP reprend le lot.
- **Zip de release** : il contient `vitral.exe`, `vitral.scr`, `mpv.exe`,
  les empreintes SHA256, LICENSE, les notices des tiers, les licences des
  bibliothèques Rust et le texte de la GPL, sous laquelle `mpv.exe` est
  distribué.
- **Lecteur vidéo** : `mpv.exe` passe de la compilation du 2026-06-10 à celle du
  2026-12-10 (mpv 0.42.0-269, FFmpeg d'un commit de décembre). Elle inclut les
  correctifs de sécurité de FFmpeg publiés entre les deux.
- **Journal** : `diagnostic.log` est écrit à côté de l'exécutable si ce
  dossier est inscriptible, sinon dans `%APPDATA%\Vitral`.
- **Démarrage Windows** : si la valeur Run « Vitral » existe, la commande est
  réécrite vers l'exécutable courant avec `--tray`. Elle n'est pas créée si
  elle était absente.
- **Veille** : si `SCRNSAVE.EXE` désigne un fichier nommé `vitral.scr`, le
  chemin est réécrit vers le `vitral.scr` courant. Un autre écran de veille
  n'est pas modifié. `ScreenSaveActive` n'est pas touché par cette réécriture.

### Corrigé

- **Thème clair** : « Ajouter un dossier » et « Filtrer » étaient écrits en
  blanc sur crème. Les autres textes trop pâles (sauts, badges, étoile, bannir,
  ambre, textes secondaires, choix d'une liste) sont foncés, dans les deux
  interfaces. Les thèmes sombres ne changent pas.
- **Paramètres, Profil** : en espagnol, « Eliminar » sortait de la fenêtre. Le
  champ de nom rétrécit avant les boutons.
- **Infobulles** : une longue infobulle revient à la ligne avant le bord de la
  vue compacte Legacy, au lieu d'y être rognée.
- **Fond précédent** : un écran sans fond précédent garde sa vidéo. Elle était
  coupée sans que rien ne la remplace.
- **Gel par écran** : le clavier tactile (TabTip) ne gèle plus l'écran qu'il
  couvre au repos. Le fond ne reste plus noir sur cet écran.
- **Sonde plein écran** : les fenêtres cloaked sont ignorées. Le cadre
  Explorer de la zone de travail ne gèle plus les écrans. Une fenêtre
  Explorer maximisée gèle seulement le sien.
- **Intervalle** : le minuteur repart quand une vidéo se termine et libère
  l'écran, quand la corbeille remplace le fond courant, et quand un ban
  remplace le fond. Le fond posé ne tient plus seulement le reliquat du tick
  déjà armé.
- **Tray** : +10 min est omis lorsque le saut ne tient pas dans la vidéo.
- **Hors favoris** : Précédent ne repose plus un favori tiré de la pile
  d'historique du profil réel.
- **Paramètres** : « Vue étendue » depuis la vue compacte quitte Paramètres,
  au lieu de laisser un Retour pleine largeur.
- **Compteur Favoris** : vues / total du cycle sur la playlist, pas sur les
  fonds déjà vus.
- **Journal** : le compteur n'affiche plus le suffixe « session en cours »,
  illisible dès quelques chiffres. Démarrer / Arrêter reste le témoin de
  session.
- **Démarrer** ne pose plus deux séries de fonds coup sur coup.
- **Fond précédent** après « Noir » puis reprise recule dès le premier appui.
- **Suivant** après « Fond précédent » : passer en favoris ou changer de profil
  ne fait plus ressortir un fond de l'ancienne source.
- **Pipe** : pause, STOP et zaps peignent le chrome du transport. Suivant /
  précédent sous STOP répond `precondition_failed`.

## [0.20.0] — 2026-09-09

Les 43 commits `v0.19.0-alpha1..HEAD`, plus les deux anciennes sections
`[Non publié]` (P2-4 / P2-5, et la section vide). Crate : 0.18.0 → 0.20.0.

### Ajouté

- **Corbeille et flyout (P2-4, P2-5)** : glyphe Trash2 dans les puits compact
  et étendu (après l'étoile, encre saumon, désactivé sans fond courant) ;
  envoi à la Corbeille Windows, remplacement auto si un lot `ReviewKind::Current`
  est en cours. Flyout au clic gauche tray : panneau egui borderless (~300 px),
  ancré sous l'icône ; mêmes actions que les sous-menus tray ; fermeture clic
  extérieur ou Échap ; le double-clic gauche ouvre toujours la fenêtre.
- **Hotkeys Favori / Bannir** : Paramètres → Raccourcis ; dispatch vers l'écran
  sous le curseur (`IDesktopWallpaper`). Défaut **Win+Maj+G** (Favori) et
  **Win+Maj+X** (Bannir) — Win+Maj+A et Win+Maj+F sont pris par Windows.
  Fixture de config de test étendue (`favorite` / `ban`).
- **Pile fond précédent / suivant** : au premier précédent réussi, la session
  garde le présent (`lot_avant_recul`) ; Fond suivant rejoue la pile jusqu'à
  ce présent. Effacer l'historique de session (vue étendue, filtre TOUT).
- **Amorce UI** : liste des fonds d'amorce posables sous la bande statut à
  l'arrêt (sans poser) ; titre i18n « Prochain démarrage ».
- **Intervalle éditable** : clic sur le chiffre N s du pied ; brouillon ;
  valider / annuler ; commit du brouillon avant un ±.

### Modifié

- **Annulation P2-3** : seeks ±10/±1 à nouveau directionnels (bleu pastel /
  rose), plus le chrome neutre de `0.19.0-alpha1`. Sable et cyan restent aux
  badges / filtres média.
- **Listes plus récent en haut** : Favoris (Paramètres), tables FAVORIS /
  BANNIS, liste Bannis (plus de tri alpha).
- **Chrome régie** : STOP et CTA en capitales ; palette oxyde pastel Bannir /
  Corbeille ; une seule ligne LTR pour les puits étendus serrés.
- Champ intervalle mort retiré de Paramètres (le pied reste la source).

### Corrigé

- `apply_batch_on` vide `lot_avant_recul` avec le curseur.
- Intervalle : valider à la perte de focus avant de redemander le focus.
- Fenêtre ramenée au premier plan après un réveil tray explicite.
- Vue compacte : le slot Profil affiche **Favoris** lorsque « Jouer les favoris »
  est coché (`TrKey::ProfilFavoris`). L’étendu garde le nom du profil réel.

### Documentation

- Specs / plans backlog 2026-09-07, fiches amorce / code dormant / tray,
  index UI, convention « plus récent en haut », clôture Favori/Bannir,
  recette fond suivant, amorce à l'arrêt, intervalle éditable, lots working
  tree A–E, constat DPI lot 1 (pas de lot 2). Journalisation du centre
  fenêtre au changement d'écran (diag).

## [2026-09-03] — 0.19.0-alpha1 (P2-2 : journal de session, P2-3 : seeks neutres)

### Ajouté

- **Journal de session** (bande HISTORIQUE, puce JOURNAL en dernière position) :
  lignes horodatées « HH:MM · événement » de tous les messages de statut
  (scan, ban, corbeille, intégrité mpv, cycle épuisé, profils), conservées
  après expiration du TTL d'affichage. Mémoire seule, jamais persisté.
  Bouton « Effacer le journal » à droite de la bande, visible uniquement sur
  cette puce. `poser_detaille` pour les actions ban/débannir/corbeille ;
  `journaliser` pour l'intégrité mpv sans toucher à la ligne de statut.

### Modifié

- **Seeks ±10/±1** (puits compact, prolongé, revue) : encre chrome neutre
  (`SEEK_INK`), distincte du transport oxyde. Le sable et le cyan restent
  réservés aux badges VID/IMG et aux filtres VIDÉOS/IMAGES (`MEDIA_VID` /
  `MEDIA_IMG`).

## [2026-09-03] — 0.18.0-alpha1 (P2-1 : tray riche)

### Ajouté

- **Sous-menus tray par écran** : le clic droit sur l'icône de la zone de
  notification affiche désormais, après « Pause », un sous-menu par écran
  actif (« Écran 1 », « Écran 2 », ...) portant sur le fond **actuellement
  affiché sur cet écran** : Bannir/Débannir, Ajouter aux favoris/Retirer des
  favoris, quatre sauts vidéo (-10 min, -1 min, +1 min, +10 min, uniquement
  si le fond courant est une vidéo), puis Ouvrir (visionneuse par défaut de
  Windows). Le sous-menu d'un écran qui n'affiche encore rien (démarrage,
  écran noir) est grisé.

## [2026-09-03] — 0.17.1 (hotfix GDI)

### Corrigé

- **Fuite mémoire continue** (« l'application devient de plus en plus
  lourde ») : `IDesktopWallpaper::GetMonitorDevicePathAt` et `GetWallpaper`
  renvoient des chaînes allouées par le shell (`CoTaskMemAlloc`) dont
  windows-rs ne prend pas la propriété ; elles n'étaient jamais rendues. Ces
  appels ayant lieu à chaque frame (topologie des écrans) et à chaque pose de
  fond, la mémoire du processus grimpait sans fin. Toutes les chaînes COM sont
  désormais libérées avec `wallpaper::liberer_chaine_com` (`CoTaskMemFree`).
- **Menu du tray affiché tout noir** (entrées visibles seulement au survol) :
  le mode sombre des menus contextuels appelle désormais `FlushMenuThemes`
  (uxtheme, ordinal 136) juste après `SetPreferredAppMode`, comme le font winit
  et tauri. Sans cet appel, uxtheme conservait les données de thème des menus
  telles qu'elles étaient au chargement du processus, ce qui pouvait produire
  un menu au fond sombre avec le texte de l'ancien thème (donc illisible).
- **Saccades et « pertes de tour » de l'affichage quand la machine est
  chargée** : la liste des écrans actifs était recalculée à chaque frame par le
  panneau du bas, chaque calcul déclenchant deux appels COM au shell par écran
  — soit plusieurs centaines d'appels bloquants par seconde sur le fil de rendu
  dès que la souris survolait la fenêtre ou qu'une vidéo tournait. Cette liste
  est désormais mise en cache (`App::rafraichir_ecrans_actifs`) et rafraîchie
  au plus une fois par demi-seconde, avec recalcul immédiat si le nombre de
  moniteurs ou la liste d'écrans exclus change.

## [2026-08-29] — `f70f755`

### feat(ui): implémentation spec Claude Design

- Structure compact 480 (statut, transport, puits, pied INTERVALLE)
- Structure étendu 760 (statut pause anneau, pied reset+quitter)
- Marges panneau 12×10 (maquette)
- Hauteur compacte auto-size (pas de 322 px figés)
- Bande surface vs puits
- Quitter : chrome neutre, encre saumon
- `TemoinEtat` (pause = anneau), glyphes oxide
- Clés i18n 1c/1d, libellés NOIR / À L'ARRÊT
- 590 tests, 0 warning, binaire ~4,3 Mo

### Écarts documentés

- Barre de titre native (HMENU)
- NOIR 72 px (vs 60 maquette)
- Transport conservé au pied étendu
- Dossiers dans Paramètres (bande DOSSIERS dédiée à venir)
- Filtre IMG (5e onglet)
- Hauteur auto-size (vs 322 px fixes)
- Typo Segoe UI (vs Public Sans / JetBrains Mono)
- Seeks sable/cyan (directionnels, chrome unifié)

## [0.17.0] — 2026-09-03 — Redesign A1

Clôture officielle du chantier de redesign A1 (P0 + P1). Le détail de chaque
lot est déroulé dans les rubriques Ajouté / Modifié / Corrigé ci-dessous.

### Synthèse A1

**P0 — les cinq blocages de la console**

- P0-1 statut vivant : les messages écrits par l'application sont enfin
  affichés, avec témoin de sévérité et effacement automatique (6 / 10 / 15 s).
- P0-2 revue rebranchée : Win+Maj+V et Win+Maj+B affichent enfin le panneau de
  revue, en vue compacte comme en vue étendue.
- P0-3 tray restaurateur : l'affichage depuis la zone de notification rend la
  surface quittée (compacte, étendue, ou Paramètres sur son onglet).
- P0-4 langue accessible : bande LANGUE dans Paramètres > Général, six langues
  changeables sans redémarrer ni éditer `config.json`.
- P0-5 cycle épuisé : le message reste affiché sans limite de durée et porte
  une action inline de relance du cycle ; le CTA ambre est retiré de la vue
  compacte.

**P1 — les huit finitions**

- P1-1 Raccourcis dans son propre onglet (cinq onglets).
- P1-2 onglet Avancé, sixième onglet : fonctions 71 (hors cloud), 72
  (historique en mémoire seule), 81 (journal de diagnostic), 82 (intégrité
  mpv, lecture seule).
- P1-3 intervalle étendu au pied de la vue 760, plancher abaissé à 1 s.
- P1-4 état vide complété : trio INTERVALLE / Vue étendue / engrenage, sans
  Démarrer fantôme.
- P1-5 mpv absent : la vidéo n'est plus marquée illisible, l'écran n'est plus
  noirci pour rien, et le recyclage est signalé sur les deux points d'appel.
- P1-6 dictionnaire de wording : un mot par état (capitales), un par action
  (minuscules).
- P1-7 hover Démarrer (`PRIMARY_HOVER` / `PRIMARY_ACTIVE`).
- P1-8 confirmation Tout supprimer posée sous la toolbar Dossiers, in-place.

**Patches de clôture (session 1)**

- Focus rendu à ReviewPrevious.
- Retrait du CTA ambre en vue compacte.
- La ligne de statut efface aussi les erreurs (plus de figement de session).

**Documentation (session 2)**

- `DOC-RECETTE-A1.md` : recette alignée sur les hotkeys réelles de la machine.
- `MEMO-DECISIONS-A1.md` : décisions tranchées du chantier.

**Re-recette**

Quatre items hotkeys repassés OK : `shift+control+KeyR`, `shift+control+KeyZ`,
`shift+control+KeyS`, `shift+control+KeyJ`.

### Ajouté

- **État vide complété (A1, lot P1-4)** : au premier lancement (aucun
  dossier), le pied compact n'est plus réduit à « transport indisponible »
  plus l'engrenage. Il reprend le trio **INTERVALLE** ±, **Vue étendue** et
  engrenage, sans afficher le transport (pas de Démarrer fantôme). Un
  paragraphe explique que la croix masque la fenêtre et que Quitter vit
  dans le menu de la zone de notification ; un second rappelle que
  l'intervalle se règle déjà dans le pied. Le bouton **Paramètres** de cet
  écran ouvre directement l'onglet Dossiers ; l'engrenage, lui, n'écrase
  jamais l'onglet courant (non-régression une fois des dossiers ajoutés).
- **Intervalle aussi en vue étendue (A1, lot P1-3)** : le pied de la vue
  étendue (760) compte trois zones — cadre **INTERVALLE** ± (mêmes boutons
  20 px et même minimum 1 s qu'en compact), **Réinitialiser le cycle**,
  **Quitter**. La cadence des lots images se règle donc sans basculer en
  vue compacte. Une seule donnée (`interval_secs`) : les deux vues
  affichent et persistent la même valeur, immédiatement. Les vidéos
  restent cadencées par la durée du fichier, pas par cet intervalle.
- **Onglet Avancé (A1, lot P1-2)** : la page Paramètres compte désormais six
  onglets — le nouveau, Avancé, vient en dernière position après Raccourcis.
  Quatre bandes y exposent des réglages jusqu'ici invisibles (éditables
  seulement en modifiant `config.json` à la main) et deux informations de
  diagnostic, sans ajouter de logique métier nouvelle : SYNCHRONISATION
  (case à cocher pour `config.hors_cloud`, hors indexation Windows Search),
  HISTORIQUE (case à cocher pour `config.historique_memoire`, avec
  confirmation in-place à l'activation puisque cela vide l'historique
  persisté), VIDÉO (état de la dernière vérification d'intégrité de
  mpv.exe, lecture seule, jamais bloquant) et DIAGNOSTIC (chemin du journal
  `diagnostic.log`, posé à côté de l'exécutable, avec un bouton pour
  l'ouvrir dans la visionneuse par défaut). Fonctions couvertes : 71 (hors
  cloud), 72 (historique mémoire seule), 81 (journal de diagnostic), 82
  (intégrité mpv, lecture seule). Décoché, `hors_cloud` retire maintenant
  vraiment l'exclusion d'indexation posée par le JSON (auparavant, seule la
  pose existait).
- **Raccourcis dans son propre onglet (A1, lot P1-1)** : la page Paramètres
  compte désormais cinq onglets — Général, Dossiers, Favoris, Bannis,
  Raccourcis — au lieu de quatre. La bande RACCOURCIS GLOBAUX, auparavant
  posée tout en bas de Général (après Thème, Jetons, Langue, Profils,
  Système, Écrans), obligeait à scroller toute la page pour capturer une
  combinaison ; elle vit maintenant dans son propre onglet, visible sans
  scroller Général. Les six lignes de raccourcis sont déplacées telles
  quelles : capture au clavier, détection de conflit, annulation par Échap,
  les six actions et leur ordre sont inchangés. Aucun bouton de
  réinitialisation n'est ajouté.
- **Cycle épuisé visible et relançable en compact (A1, lot P0-5)** : quand
  toutes les images ont été vues, le message « Toutes les images ont été
  vues. Recommencer ? » reste affiché en ambre sans limite de durée (il
  n'expirait auparavant qu'après 10 s, sans offrir d'action) et porte un
  bouton inline « Recommencer le cycle » — même effet que le bouton
  « Réinitialiser le cycle » du pied étendu : vider les images vues, relancer
  la rotation. En vue compacte (fenêtre 480 px), l'utilisateur peut ainsi
  relancer le cycle sans passer par la vue étendue. Le message et son bouton
  disparaissent au reset du cycle ou dès que des images redeviennent
  disponibles. En mode favoris, où `seen` est délibérément ignoré, cette
  action ne s'affiche pas.
- **Langue exposée (A1, lot P0-4)** : bande **LANGUE** dans Paramètres →
  Général, entre THÈME et PROFIL. Les six langues de l'interface (français,
  anglais, portugais, espagnol, hindi, chinois) se choisissent dans un
  sélecteur texte ; le libellé donne le code puis le nom dans la langue
  elle-même (`PT · Português`, `ZH · 中文`). Les six écritures sont rendues
  correctement quel que soit la langue en cours : les fontes devanagari et
  chinoise (25 Mo à elles deux) sont chargées le temps que cet onglet est
  affiché, puis libérées — auparavant seule l'écriture de la langue courante
  était chargée, et les deux autres se seraient affichées en carrés. Le code
  devant le nom reste le repli si la fonte manque sur la machine. Le
  changement s'applique sans redémarrer :
  l'interface est repeinte, le menu de la zone de notification est retexté, et
  le choix est persisté dans `config.json` (champ `language`). Auparavant la
  langue ne pouvait être changée qu'en éditant ce fichier à la main.
- **Tray restaurateur (A1, lot P0-3)** : afficher la fenêtre depuis la zone de
  notification — double-clic sur l'icône, en-tête « Vitral » du menu, raccourci
  « Afficher / masquer », ou relance de l'exécutable — la remet dans la surface
  quittée au dernier masquage : vue compacte, vue étendue, ou page Paramètres
  **sur son onglet**. Auparavant ce geste forçait la vue compacte et fermait
  Paramètres, détruisant le travail en cours à chaque aller-retour. La mémoire
  vit le temps de la session : après une relance de l'exécutable, l'application
  rouvre la vue compacte (ou la vue étendue si l'option correspondante est
  cochée), comme avant. Le premier affichage d'une session lancée avec `--tray`
  ouvre la vue compacte, comportement inchangé.
- Le **panneau de revue est fermé au masquage** et n'est pas rouvert à
  l'affichage suivant : il liste le lot en cours, qui a tourné entre-temps.
- **Revue rebranchée (A1, lot P0-2)** : les raccourcis **Win+Maj+V** (Revoir en
  cours) et **Win+Maj+B** (Revoir précédentes) affichent enfin le panneau de
  revue. Le code du panneau existait mais n'était monté sur aucun chemin de
  rendu : les deux raccourcis posaient un état que personne ne dessinait, et la
  fenêtre s'élargissait sur une console vide. Le panneau se pose désormais
  au-dessus des puits d'écran, en vue compacte comme en vue étendue. **Échap**
  le referme, comme le bouton « Fermer la revue ».
- **Parité de saut entre la revue et les puits** : une ligne vidéo du panneau de
  revue propose les quatre sauts **-10 / -1 / +1 / +10** minutes, dans le même
  ordre et avec le même grisage que le groupe de saut d'un puits — la règle est
  partagée (`etats_ligne_ecran`), pas recopiée. Le saut **-10** manquait.

- **Statut vivant (A1, lot P0-1)** : la console affiche enfin les messages que
  l'application écrivait déjà sans jamais les montrer (analyse des dossiers,
  cycle épuisé, aucun fond précédent, image bannie ou envoyée à la corbeille,
  erreurs de sauvegarde, démarrage automatique, dernier profil). Une ligne
  apparaît sous la bande statut en vue compacte comme en vue étendue : témoin
  7 px coloré par la sévérité (encre atténuée pour une information, ambre pour
  un avertissement, oxyde pour une erreur), message élidé par la fin, texte
  complet en infobulle. **Les trois sévérités s'effacent seules** : une
  information après 6 secondes, un avertissement après 10, une erreur après
  15. Une erreur qui serait restée affichée jusqu'au message suivant figeait
  la ligne de statut de la vue compacte pour toute la session — un seul
  fichier illisible dans un lot suffisait. La trace durable est le journal :
  **toute erreur est écrite dans `diagnostic.log`**, quel que soit l'endroit
  qui la pose. Aucun message n'est ajouté, modifié ni supprimé : ils sont
  seulement lus à l'écran. Quand aucun message n'est vivant, la ligne n'existe
  pas et la console garde exactement sa hauteur d'avant.

- **Vérification d'intégrité de `mpv.exe` au lancement vidéo** : l'empreinte
  SHA256 du `mpv.exe` trouvé à côté de l'exécutable est calculée en tâche de
  fond au premier lancement d'une vidéo, puis comparée à une empreinte de
  référence compilée dans `vitral.exe` au moment de la release. La
  vérification n'est **jamais bloquante** : la vidéo se lance dans tous les
  cas, quel que soit le résultat. Quatre états sont possibles : conforme,
  non conforme (bandeau d'avertissement visible en Paramètres, vidéo lancée
  quand même), inconnu (compilation depuis les sources, aucune empreinte de
  référence, aucune alerte) et indisponible (échec de lecture ou de calcul).
  L'état se consulte dans la page Paramètres. Le workflow de release calcule
  désormais l'empreinte de `mpv.exe` avant la compilation (pour l'embarquer
  via `VITRAL_MPV_SHA256`) et publie l'asset `mpv.exe.sha256` en plus de
  `vitral.exe.sha256`.

### Modifié

- **« Fond appliqué » hors écran** : le succès nominal d'une rotation n'ouvre
  plus la ligne de statut (elle faisait sauter la hauteur de la console à
  chaque tick). Le texte reste dans `diagnostic.log`. Erreurs, vidéos
  illisibles, recyclage et dernières images s'affichent toujours.
- **Fond précédent remonte la pile (5 fonds)** : `◀◀`, l'item tray et
  Win+Maj+P ne basculent plus vers un seul lot (−1 / +1). Chaque appui
  pose le fond suivant dans la pile RAM de la session (`historique`,
  profondeur 5, plus récent en tête), sans ré-enregistrer le précédent.
  Un sixième appui ne change rien et reprend « Aucun fond précédent ».
  Fond suivant, le tick d'intervalle et Démarrer posent un lot neuf et
  remettent le curseur de recul à zéro. La revue « précédentes » et le
  fichier `state.json` restent inchangés ; Quitter peut oublier la pile.
- **Confirmation Tout supprimer (A1, lot P1-8)** : Filtrer et Tout
  supprimer restent sur la toolbar Dossiers ; Confirmer / Annuler
  s'affichent **dessous**, in-place. Liste vide : pas de rangée fantôme.
- **Hover Démarrer (A1, lot P1-7)** : le CTA compact/étendu s'éclaircit au
  survol (`PRIMARY_HOVER`) et s'assombrit à l'appui (`PRIMARY_ACTIVE`). Au
  repos le chrome surface + filet est inchangé. **Arrêter** reste oxide ;
  un CTA inerte (`bascule_disponible` faux) n'affiche pas de hover
  cliquable. Un simple clic démarre toujours (`pending_bascule`).
- **Dictionnaire wording (A1, lot P1-6)** : un mot par état (capitales) et
  par action (minuscules). Les puits arrêtés affichent **À L'ARRÊT** (plus
  « cycle arrêté »). Le survol de NOIR précise **sans quitter** ; le tray
  **Écran noir / Quitter** quitte toujours. FR : « Plusieurs vidéos
  simultanées », « débannie ». Case profil et entrée tray : **Jouer les
  favoris** ; filtre table et onglet restent **FAVORIS** / Favoris.
- **Intervalle minimum 1 s** (recette P1-3) : le plancher n'est plus 5 s.
  Le bouton − s'arrête à 1 s ; une valeur plus basse dans `config.json` est
  ramenée à 1 s.
- **Durcissement de la chaîne CI/CD** :
  - La version de Rust est désormais épinglée précisément via un fichier
    `rust-toolchain.toml` à la racine (`1.96.0`, avec les composants
    `rustfmt`/`clippy` et la cible `x86_64-pc-windows-msvc`), utilisé aussi
    bien par la CI que par la release, pour garantir que les deux compilent
    avec exactement la même toolchain.
  - Toutes les actions GitHub tierces utilisées dans `ci.yml` et
    `release.yml` (`actions/checkout`, `dtolnay/rust-toolchain`,
    `Swatinem/rust-cache`, `softprops/action-gh-release`) sont désormais
    épinglées sur un SHA de commit complet (au lieu d'un tag mobile), avec
    la version correspondante en commentaire.
  - Le workflow `ci.yml` déclare désormais des permissions minimales au
    niveau du workflow (`contents: read`).
  - Les compilations et tests s'appuient sur `Cargo.lock` de façon stricte :
    `cargo build`, `cargo test` et `cargo clippy` sont désormais lancés avec
    `--locked` dans `ci.yml` et `release.yml`.
  - `cargo-audit` est installé sur une version précise et épinglée
    (`0.22.2`) plutôt que la dernière version disponible.
  - L'étape d'installation de la toolchain dans `release.yml` s'appuie
    désormais sur `rust-toolchain.toml` (`rustup show`) au lieu de
    `rustup update stable`, pour que la release utilise la même version de
    Rust que la CI.
  - Un job `licences` a été ajouté à `ci.yml` : `cargo-deny` (action épinglée
    par SHA) vérifie que toutes les dépendances embarquées dans le binaire
    Windows portent une licence permissive autorisée. La liste blanche,
    l'unique exception justifiée (`epaint_default_fonts`, pour les licences
    de police OFL-1.1 et UFL-1.0) et la restriction à la cible
    `x86_64-pc-windows-msvc` sont décrites dans `deny.toml` à la racine.

- **Rupture — renommage du projet en « Vitral »** :
  - Le binaire s'appelle désormais `vitral.exe` (au lieu de
    `wallpaper-rotator.exe`).
  - Le nom affiché devient « Vitral » partout dans l'interface : titre de la
    fenêtre, en-tête de la vue étendue, en-tête et infobulle du menu tray,
    titres des dialogues d'erreur. Ce nom est désormais centralisé dans une
    constante unique (`APP_NAME`) au lieu d'être répété en dur.
  - Le dossier de données utilisateur devient `%APPDATA%\Vitral\` (au lieu de
    `%APPDATA%\WallpaperRotator\`) ; la configuration et l'état existants sont
    migrés automatiquement au premier lancement (copie non destructive : l'ancien
    dossier `%APPDATA%\WallpaperRotator\` est conservé et peut être supprimé
    manuellement une fois la migration vérifiée).
  - Le mutex et l'event de garde mono-instance passent de `Local\WallpaperRotator_*`
    à `Local\Vitral_*`. Conséquence : pendant la transition, une ancienne version
    et une nouvelle version de l'application peuvent tourner **simultanément**,
    la garde mono-instance ne les reconnaissant plus comme la même application.
  - La valeur de la clé de registre de démarrage automatique (`HKCU\...\Run`)
    passe de `WallpaperRotator` à `Vitral` ; l'ancienne entrée orpheline (qui
    pointait vers un exécutable qui n'existe plus) est supprimée à chaque
    démarrage de l'application, sans attendre que la case soit décochée.
    Si le démarrage automatique était activé, il doit être réactivé depuis
    l'application après la mise à jour.
  - Les identifiants internes portent le nouveau nom : le named pipe de
    contrôle mpv devient `\\.\pipe\vitral-mpv-{pid}-{seq}` et la classe de la
    fenêtre hôte vidéo devient `vitral_video_host`. Sans effet visible ; une
    ancienne et une nouvelle version qui tourneraient en parallèle utilisent
    donc des canaux distincts.
  - Le dépôt GitHub est renommé de `Sauldu/iwallpaper` à `Sauldu/vitral`.
- Les ajustements automatiques de la fenêtre (dépli/repli de section, revue,
  retour depuis le tray) se font en un seul mouvement : le repositionnement
  est envoyé dans la même frame que le redimensionnement au lieu d'attendre la
  frame suivante.

### Corrigé

- **Bannir un fond image depuis un puits ne le remplaçait plus** : le clic ⊘
  sur une image laissait le fichier affiché (seul un ban vidéo posait un
  autre média), pour permettre un débannir sans zap. En régie Daily, bannir
  doit zapper tout de suite et exclure le fichier du cycle. Les puits
  (compact et étendu) et la ligne d'historique du fond *courant* remplacent
  désormais l'image comme une vidéo ; une ligne d'historique hors écran
  reste sans remplacement.
- **mpv.exe absent rendait les vidéos illisibles pour toujours, et noircissait
  l'écran pour rien (A1, lot P1-5)** : une vidéo tentée sans `mpv.exe` à côté
  de l'exécutable était insérée dans l'ensemble `unreadable`, persisté dans
  `state.json` — la vidéo restait donc exclue de la rotation même après avoir
  remis `mpv.exe` en place, sans redémarrage possible sans réinitialiser le
  cycle. Le fichier n'a rien d'illisible, c'est le lecteur qui manque : cette
  insertion est retirée pour ce cas précis, la vidéo reste tirable et repart
  au lot suivant dès que `mpv.exe` est remis. Le fond noir statique posé
  avant de lancer mpv est désormais posé APRÈS avoir vérifié que `mpv.exe`
  existe, et non plus avant : sans lecteur, l'écran concerné garde son fond
  courant au lieu d'être noirci pour rien. Un nouveau drapeau de session
  `mpv_absent` (jamais persisté) est mis à jour à chaque tentative de
  lancement vidéo et lu par l'onglet Paramètres → Avancé (bande VIDÉO), qui
  affichait à tort « Vérification pas encore effectuée » alors qu'une vidéo
  avait bel et bien été tentée ; la nouvelle clé `StatutIntegriteMpvAbsent`
  prime désormais sur tout résultat d'intégrité déjà calculé dans la session.
- **Le recyclage d'images déjà vues restait invisible sur l'un des deux
  points d'appel (A1, lot P1-5)** : quand un lot partiel laissait des écrans
  sans média (playlist épuisée en cours de lot, pendant qu'une vidéo tourne
  encore sur un autre écran), `servir_ecrans_affames` rejouait bien une image
  déjà vue, mais sa valeur de retour était ignorée et le statut final
  affichait toujours « Fonds appliqués » — sans jamais informer l'utilisateur
  qu'un recyclage avait eu lieu. La branche « recyclées » (déjà posée en
  `Info` sur le premier point d'appel) couvre désormais aussi ce second cas.
- **L'application se fermait brutalement après la suppression d'un dossier** :
  dans Paramètres → Dossiers, le bouton « Supprimer » retirait le dossier de la
  liste sans invalider le cache `folder_infos`, qui gardait alors une entrée de
  plus. La liste étant parcourue par les indices de ce cache, l'indice de trop
  sortait des bornes à la frame suivante et l'application paniquait
  (`index out of bounds`). Le cache est désormais marqué à reconstruire dès le
  retrait, et une ligne dont l'indice n'existe plus est ignorée au lieu de
  faire tomber l'application.
- **Le menu tray documenté ne correspondait pas au menu réel** : le README
  décrivait des items « Ouvrir la fenêtre principale », « Revoir en cours » et
  « Écran N : +1 min / +10 min » qui n'existent pas dans le menu plat, et
  omettait le sous-menu « Profils » qui, lui, existe. La liste est alignée sur
  le code.
- La fenêtre posée par l'utilisateur sur un écran secondaire ne saute plus sur
  l'écran primaire lors d'un auto-resize (dépli/repli d'une section, ouverture
  ou fermeture de la revue, bascule compact/étendu) : la zone de travail
  consultée pour le clamp est désormais celle de l'écran qui porte
  effectivement la fenêtre, et non plus toujours celle de l'écran primaire.
- L'ancrage depuis le tray vise désormais le coin bas-droit de l'écran qui
  porte la zone de notification (recherché via la fenêtre du tray), et non
  plus systématiquement celui de l'écran primaire.
- **Élargissement fantôme de la fenêtre, revue ouverte** : une revue ouverte
  suffisait à étirer la fenêtre jusqu'à 760 px même quand rien n'était dessiné
  (page Paramètres, aucun dossier configuré, aucun écran actif). La largeur ne
  suit désormais que la mesure réelle du panneau rendu dans la frame courante ;
  sans mesure, la fenêtre garde la largeur de son mode (compact 480, étendu
  760). Supprime aussi le bond à 760 px pendant la première frame suivant
  l'ouverture de la revue.

## [0.16.0] — 2026-08-28

### Nouveautés

- Console régie : vue compacte / vue étendue, bascule via bouton ou tray
- Onglet Paramètres dans la console : bandes (intervalles rotation), i18n « régie »
- Cache de palette : `apply_style` appelé uniquement au changement de thème (perf idle)
- Hotkeys : repaint unique par action enfilée (CPU stable en idle)
- Traduction espagnole complétée (`FiltreTout` → `"TODOS"`)

### Corrections

- COM multi-écran : synchronisation `monitor_count` avant bascule UI, pas d'invalidation `GetWallpaper`
- Persistance : démarrage déterministe piloté par `start_expanded`, documenté dans `config.rs`
- Vidéo : intégrité mpv non-bloquante, z-order tolérant (pas de double spawn)

### Technique

- 580 tests auto, CI Windows complète
- Fichiers modifiés : `main.rs`, `tray.rs`, `config.rs`, `mod.rs`, `app_interface.rs`, `es.rs`

## [0.15.1] - 2026-07-18

### Corrigé

- Quitter remet tous les écrans au noir avant de couper les vidéos, comme
  Écran noir (auparavant certains écrans pouvaient garder leur dernier fond).
- Le passage au noir est désormais simultané sur tous les écrans : le fond noir
  est posé en un seul appel système et les vidéos sont toutes coupées avant
  d'attendre leur fermeture. Bénéficie aussi à Arrêter, Écran noir et à la fin
  de collection.
- La vérification de pose du fond commun lisait l'ancien chemin et forçait une
  re-pose à chaque fois, d'où une latence visible sur les écrans en image.

## [0.15.0] - 2026-07-18

### Ajouté

- Cases à cocher « Utiliser l'écran N » dans les Paramètres pour exclure
  manuellement un écran de la rotation (utile pour un écran éteint que Windows
  considère toujours actif) ; décocher coupe la vidéo en cours sur cet écran et
  le choix est mémorisé ; la dernière case ne peut pas être décochée.
- Bouton Quitter en mode compact, à la place de Tout retirer (le retrait des
  dossiers reste disponible en vue étendue) ; son glyphe est affiché en rouge.
- Exemple de diagnostic `diag_ecrans` (développeurs) qui compare les quatre
  APIs Windows d'état des moniteurs.

### Modifié

- L'interface n'affiche plus que les écrans réellement actifs : revue en cours,
  carte Prolonger (numéro d'écran réel) et compteur d'écrans de la carte de
  statut ignorent les écrans débranchés ou exclus.

## [0.14.0] - 2026-07-18

### Ajouté

- Bouton « -1 m » pour reculer d'une minute dans la vidéo en cours, dans la
  revue et dans la carte Prolonger (grisé en tout début de lecture) ; les
  libellés de saut sont raccourcis (« +1 min / +10 min » deviennent
  « +1 m / +10 m ») pour tenir à trois boutons par ligne.

### Modifié

- Carte Prolonger : le libellé « Écran N : » est remplacé par une icône
  moniteur suivie du numéro (la même icône que la carte de statut) ; la durée
  de la vidéo ne chevauche plus le libellé.

### Corrigé

- Écran noir au réveil ou après un changement d'écrans : la pose du fond est
  vérifiée après coup et l'instance système périmée est recréée puis la pose
  retentée.
- Un processus vidéo resté sans fenêtre de rendu est détecté par un garde-fou,
  arrêté et son fichier exclu de la rotation, au lieu de laisser un écran noir.
- Un fichier disparu (dossier supprimé ou renommé) est écarté du tirage sans
  être compté comme banni.
- Les chemins disparus sont purgés de l'état (bannissements, vues, illisibles)
  lors de l'actualisation des dossiers.

## [0.13.0] - 2026-07-17

### Ajouté

- Les boutons « +1 min / +10 min » se désactivent (estompés) quand le saut
  dépasserait la fin de la vidéo, dans la revue comme dans la carte Prolonger.
- La fenêtre s'élargit automatiquement à l'ouverture de l'historique, ajustée
  à la ligne la plus longue (plafond 800 px, extension vers la gauche pour
  rester posée côté tray), et revient à sa largeur à la fermeture.

### Modifié

- Page Paramètres : chaque zone (cases à cocher, Raccourcis, Bannissements)
  est délimitée par une carte à fond gris, comme la carte Thème et les cartes
  des deux autres vues.

### Corrigé

- La position de lecture approximée tient compte des sauts déjà effectués :
  enchaîner « +1 min » ne permet plus de dépasser la borne de fin de la vidéo.
- Messages d'erreur d'application contextualisés (écran et nom de fichier) au
  lieu de ne garder que le dernier message brut ; une vidéo illisible exclue
  en cours de rotation est désormais signalée dans le statut ; les lignes
  d'écran noir de la revue affichent un libellé explicite au lieu d'un nom de
  collection vide, sans boutons d'action inapplicables ; accents harmonisés
  sur plusieurs messages visibles par l'utilisateur.
- « Arrêter » remet tous les écrans au noir : un écran qui affichait une image
  statique gardait son image alors que les écrans vidéo redevenaient noirs.

## [0.12.0] - 2026-07-17

### Ajouté

- Page Paramètres accessible depuis les deux modes de la fenêtre (bouton
  « Paramètres » pleine largeur) : elle remplace les panneaux habituels et
  regroupe le retour, la carte Thème, les cases à cocher, les raccourcis et
  les bannissements, sans accordéons.
- Lecture automatique au lancement (case « Lancer la rotation au démarrage »,
  désactivée par défaut) : quand elle est cochée, la rotation démarre seule à
  l'ouverture de l'application, comme un appui sur « Démarrer ».

### Modifié

- Revue et historique : les entrées sont libellées par collection (le dossier
  configuré le plus spécifique) au lieu du nom de fichier ; les dimensions et
  le chemin complet restent visibles dans l'info-bulle.
- Avance +1/+10 min sur les vidéos : le saut est borné avant la fin de la
  vidéo (plus de fin accidentelle quand le saut dépasse la durée restante).

### Corrigé

- Un écran débranché ou éteint est sauté silencieusement par la rotation et
  « Fond précédent » au lieu d'afficher « monitor_rect échoue (0x80004005) » ;
  il reprend la rotation dès son rallumage.

## [0.11.0] - 2026-07-17

### Modifié

- Nouvelle identité visuelle orange/violet fidèle aux maquettes, sur les deux
  modes de la fenêtre :
  - mode compact : titre centré, vignette du logo, bouton « Afficher les
    dossiers » violet pleine largeur, « Démarrer » orange pleine largeur,
    navigation en boutons demi-largeur (précédent à gauche, suivant à
    droite), carte « Écran N » avec durée vidéo et boutons +1/+10 min,
    carte de statut (intervalle éditable, écrans, dossiers), sélecteur de
    thème en piste segmentée ;
  - mode étendu : pastilles de synthèse (dossiers, épuisés, vues) occupant
    toute la largeur au prorata de leur contenu et lisibles dans les deux
    thèmes, barre d'outils en deux colonnes (Ajouter, Rafraîchir, Filtrer,
    Tout supprimer, Réinitialiser le cycle, Masquer les dossiers), en-tête
    icône + titre centrés.
- Nouveau logo (moniteur aux montagnes et soleil couchant) appliqué partout :
  icône de l'exécutable, de la fenêtre, vignette du mode compact (détourée)
  et zone de notification — en couleurs quand la rotation est active, grisée
  en pause.
- Menu de la zone de notification refondu selon la maquette : en-tête icône +
  nom de l'application (ouvre la fenêtre), libellé « Démarrer » / « Arrêter »
  suivant l'état, libellés accentués, actions de lecture en orange et actions
  utilitaires (+1/+10 min, dossiers, revoir) en violet.
- Champ d'intervalle de la carte de statut : case ajustée au nombre de
  chiffres, centrée sous l'horloge, bas du texte aligné sur les libellés
  voisins.

### Corrigé

- La fenêtre compacte reste dans la zone de travail lors du dépli/repli des
  sections (Raccourcis, Bannissements).

## [0.10.0] - 2026-07-14

### Ajouté

- La revue affiche la durée de chaque vidéo (format `12:34` ou `1:23:45`,
  texte atténué à côté du nom), lue une seule fois à l'ouverture via la
  propriété Shell du fichier, pour choisir entre +1 min et +10 min.
- Garde-fou vidéo : si une vidéo dépasse sa durée annoncée de plus de
  30 secondes (lecteur bloqué), elle est arrêtée et la rotation enchaîne ;
  le lecteur est aussi lancé sans configuration externe et sans boucle de
  lecture.
- Menu tray : items « Écran N : +1 min / +10 min » par moniteur pour avancer
  dans la vidéo en cours de chaque écran.
- Fenêtre : boutons « Fond suivant » et « Fond précédent » dans le panneau
  du bas (mêmes actions que le tray et les raccourcis).
- Journal de diagnostic `diagnostic.log` à côté de l'exécutable : une ligne
  par événement (lots appliqués, vidéos, garde-fou, bascules marche/pause
  avec cause), avec rotation du fichier à 512 Kio.
- Mode compact : bouton « Masquer la liste » à droite du titre ; la fenêtre
  se replie à la hauteur du contenu et reste ancrée en bas à droite.

### Modifié

- Habillage « utilitaire Windows 11 » : accent bleu unique, hiérarchie de
  boutons (primaire, danger, succès, avertissement), coins arrondis 8 px,
  espacement vertical élargi.
- Famille d'icônes unique (Lucide) sur les boutons d'action de la fenêtre.
- Icône de zone de notification dédiée avec état visuel actif/pause (orange
  en pause) et info-bulle dynamique (« Rotation en pause » ou heure du
  prochain changement).
- Menu tray : icônes 16x16 colorées par action et menus contextuels en mode
  sombre quand Windows est en thème sombre ; icône de l'application allégée
  (30 Ko -> 7 Ko).

### Corrigé

- Un chemin ou nom de fichier long poussait les boutons de ligne (revue,
  bannissements, dossiers) hors de la fenêtre. Les boutons sont désormais
  ancrés au bord droit et toujours visibles ; le libellé occupe la place
  restante avec une troncature mesurée en pixels (chemin complet au survol).
- En mode compact, la hauteur de la fenêtre est mesurée correctement (le
  repli ne coupait pas au bon endroit).

## [0.9.0] - 2026-07-11

### Ajouté

- Boutons +1 min / +10 min sur les lignes video de la revue en cours (seek
  relatif via IPC mpv) : les videos actives recoivent une commande JSON de seek
  via un named pipe Windows dedie, sans polling de position ni de duree.

## [0.8.0] - 2026-07-11

### Ajouté

- Élément de menu tray « Fond précédent » : re-applique le lot précédent
  (images et vidéos) sur les écrans. Un second appui revient au lot courant
  (les rôles de courant et précédent s'inversent à chaque application).

### Corrigé

- Une vidéo lancée par « Fond suivant » alors que la rotation est arrêtée
  laissait, à sa fin, un écran noir permanent (session terminée jamais
  nettoyée). L'écran libéré reçoit désormais immédiatement un nouveau fond,
  rotation active ou non.

## [0.7.1] - 2026-07-11

### Corrigé

- Plus de flash d'une ancienne image au lancement d'une vidéo (notamment
  d'une deuxième vidéo), et plus d'images précédentes qui réapparaissent
  derrière les vidéos : un fond noir est posé comme fond statique de l'écran
  avant chaque lancement de vidéo, rendant invisibles les révélations
  transitoires du fond lors des recréations du WorkerW par explorer.

## [0.7.0] - 2026-07-10

### Ajouté

- Fonds d'écran vidéo : les vidéos (mp4, webm, mkv, avi, mov) présentes dans
  les dossiers surveillés entrent dans la rotation comme des fonds animés.
  Elles sont lues sans son par mpv (fourni dans le zip de release, à placer à
  côté de l'exécutable), affichées derrière les icônes du bureau, au format
  optimal sans étirement (fond noir autour). Une vidéo est toujours lue en
  entier, même au-delà de l'intervalle de rotation ; l'écran repasse ensuite
  immédiatement à un nouveau fond. Windows 11 24H2+ pris en charge.
- Case à cocher « Plusieurs vidéos simultanées (au plus une par écran) » :
  décochée (défaut), au plus une vidéo joue à la fois, tous écrans confondus.
- La revue (« Revoir en cours » / « Revoir précédentes ») liste aussi les
  vidéos (préfixe `[video]`) ; Ouvrir, Bannir et Supprimer opèrent sur la
  vidéo en cours (le lecteur est arrêté proprement).
- Élément de menu tray « Écran noir / Quitter » : arrête la rotation, passe
  tous les écrans au noir et quitte l'application.
- Panneau de gestion des bannissements : liste triée des images bannies avec
  boutons Ouvrir et Supprimer.
- Bouton « Tout retirer » : vide la liste des dossiers d'un coup
  (confirmation en deux clics).
- « Image suivante » renommé « Fond suivant » (raccourci et menu tray) ; il
  zappe aussi la vidéo en cours.
- Fenêtre principale : pleine hauteur permanente de la zone de travail,
  ancrée en bas à droite au lancement (même position qu'à l'ouverture depuis
  le tray). Le redimensionnement manuel n'est plus combattu.
- Le zip de release contient `mpv.exe` (version épinglée, checksum vérifié
  en CI).

### Corrigé

- Fin de vidéo : plus de réapparition de l'ancienne image ; l'écran libéré
  reçoit immédiatement un nouveau fond, sans faire tourner les autres écrans
  en avance.
- « Fond suivant » redonne un intervalle complet au nouveau fond (le timer
  est réarmé) au lieu du reliquat du tick en cours.
- Plus de flash du fond statique par-dessus une vidéo au tick de rotation
  (hook WinEvent qui replace la fenêtre vidéo dès que le bureau est recréé)
  ni au lancement d'une deuxième vidéo.
- L'écran noir (épuisement du stock ou « Écran noir / Quitter ») est
  désormais un état persistant (image noire posée sur chaque écran) : les
  anciennes images ne réapparaissent plus au lancement suivant ni lors d'un
  « Rafraîchir les dossiers ».
- Une vidéo que mpv rejette immédiatement (fichier corrompu, codec absent)
  est marquée illisible et retirée de la rotation ; une interruption externe
  en cours de lecture n'est pas comptée comme illisible.
- Le lecteur vidéo est arrêté sur pause, arrêt, écran noir, quitter,
  bannissement et suppression.

## [0.6.0] - 2026-07-07

### Interne

- Extraction d'un module `ds/` (design system) : constantes de taille et
  d'espacement (`tokens`), helpers de widgets réutilisables (`widgets`) et
  helpers de mise en page (`layouts`). `main.rs` utilise ces helpers à la place
  des motifs egui répétés.
- Nettoyage post-DS : `FolderInfo` et `ordre_dossiers` déplacés dans
  `src/folders.rs` ; `egui_key_to_code`, `build_combo_str` et `display_combo`
  déplacés dans `src/hotkeys.rs` ; conversion de thème implémentée comme
  `From<ThemeMode>` dans `main.rs` (supprime la dépendance `egui` de
  `config.rs`). `main.rs` passe de 1500 à ~1180 lignes.
- Correction d'un bras mort dans `display_combo` : `"ctrl"` remplacé par
  `"control"` pour correspondre à ce que `build_combo_str` émet réellement.

## [0.5.0] - 2026-07-03

### Ajouté

- Refonte de la liste des dossiers : elle occupe désormais toute la hauteur
  disponible de la fenêtre. Ajout d'un tri (« Ordre d'ajout », « Nom »,
  « Avancement » — les dossiers épuisés en tête), persisté dans `config.json`
  (champ `folder_sort`), d'un filtre texte (sous-chaîne du chemin, insensible
  à la casse, non persisté) et d'une ligne de synthèse (« N dossiers —
  E épuisés — X/Y vues »). Les contrôles (intervalle, revue, raccourcis,
  démarrage, thème, statut) sont regroupés dans un panneau bas.
- Chaque release GitHub est accompagnée d'un fichier `wallpaper-rotator.exe.sha256`
  pour vérifier l'intégrité du binaire téléchargé (instructions dans le README).
- Fenêtre auto-dimensionnée : la hauteur s'adapte au contenu (nombre de dossiers,
  état de la revue, sections repliées) et reste plafonnée à la zone de travail.
- Ancrage de la fenêtre au-dessus de l'icône tray à chaque affichage
  (coin inférieur droit de la zone de travail, via `SPI_GETWORKAREA`).
- Config et état migrés vers `%APPDATA%\WallpaperRotator\` (config.json,
  state.json). Migration transparente depuis l'ancien emplacement (à côté de
  l'exe) au premier lancement. Crash recovery : si l'application s'est arrêtée
  anormalement, les données survivent et sont rechargées.
- Label « aucune image » (orange-rouge) sur les dossiers scannés mais vides,
  distingué visuellement de l'état « pas encore scanné ».
- Les raccourcis s'affichent en notation lisible (« Win+Maj+V » au lieu de
  « super+shift+KeyV »).
- Section « Bannissements » repliable dans le panneau bas : liste les images
  bannies avec un bouton « Débannir » par image. Le nombre d'images bannies
  est visible dans le titre de la section.
- `ScrollArea` dans le panneau de revue, plafonnée à 160 px : la revue ne
  déborde plus avec 6+ moniteurs.

### Corrigé

- Un échec d'initialisation du gestionnaire de fonds d'écran Windows au
  démarrage affiche désormais une boîte de dialogue explicative au lieu
  d'un arrêt brutal sans message.
- Les fichiers à extension d'image valide que Windows ne sait pas appliquer comme
  fond (formats illisibles, fichiers corrompus, vidéos renommées) ne bloquent plus
  le compteur d'un dossier. Auparavant ils étaient tirés par la rotation mais
  jamais marqués vus : le dossier restait coincé sous son total (ex. 371/375) sans
  jamais afficher « épuisé », alors que le bureau passait pourtant en noir. Ils
  sont désormais détectés à l'échec d'application, mémorisés dans `state.json`
  (champ `unreadable`) puis exclus du compteur et de la rotation. « Tout
  réinitialiser le cycle » les retente. Un échec transitoire de moniteur
  (changement de topologie) n'exclut pas l'image.
- `replace_on_screen` (remplacement d'une image bannie ou recyclée sur un écran)
  ne marquait pas l'image illisible comme telle en cas d'erreur shell ; elle
  repassait indéfiniment dans la rotation.
- Supprimer un dossier de la liste n'invalidait pas la playlist courante : les
  images du dossier pouvaient encore apparaître jusqu'au prochain « Rafraîchir ».
- `config.json` et `state.json` sont désormais écrits de façon atomique (fichier
  temporaire `.tmp` puis renommage). Un crash pendant l'écriture ne corrompt plus
  le fichier existant.
- Ajouter deux fois le même dossier avec une capitalisation différente créait un
  doublon sur Windows (chemins case-insensitifs). La vérification d'unicité est
  maintenant insensible à la casse.
- Bannir une image ne la retirait pas immédiatement de l'historique vu : le
  compteur « vues/total » pouvait rester faux jusqu'au prochain Rafraîchir.

### Modifié

- À l'épuisement du stock (toutes les images vues), le bureau passe désormais en
  noir uni au lieu de rester figé sur la dernière image, pour signaler qu'il faut
  recharger ou recommencer le cycle. Chaque image, y compris la dernière, reste
  affichée son intervalle normal ; le noir n'apparaît qu'une fois qu'il n'y a plus
  rien à montrer. L'écran noir est levé automatiquement dès que des images
  redeviennent disponibles (« Recommencer », « Tout réinitialiser le cycle »,
  « Rafraîchir les dossiers » avec de nouveaux fichiers).

## [0.4.0] - 2026-06-24

### Ajouté

- Réglage de thème de l'interface : « Clair », « Sombre » ou « Auto » (suivi du
  thème clair/sombre de Windows). Sélecteur dans la fenêtre, choix persisté dans
  `config.json` (champ `theme`, défaut « Auto »).

## [0.3.0] - 2026-06-24

### Ajouté

- Scan des sous-dossiers optionnel (case « Inclure les sous-dossiers », champ
  `recursive` dans `config.json`, activé par défaut).

### Modifié

- Le bouton « Recommencer » d'un dossier est désormais toujours visible, grisé
  tant qu'aucune image de ce dossier n'a été vue.

## [0.2.0] - 2026-06-24

### Ajouté

- Option « Lancer au démarrage de Windows » (case à cocher), gérée via la clé de
  registre utilisateur `HKCU\...\Run` : activation et désactivation, sans
  privilège administrateur ni tâche planifiée. L'exécutable est inscrit avec
  l'argument `--tray` afin que l'application démarre masquée à chaque ouverture
  de session.
- Revue des fonds par écran : bouton « Revoir en cours » (lot actif) et bouton
  « Revoir précédentes » (lot précédent). Chaque entrée affiche le numéro
  d'écran, sa résolution (par exemple 2560x1440) et le nom de fichier de l'image ;
  le chemin complet s'affiche au survol.
- Action **Ouvrir** dans le panneau de revue : ouvre l'image dans la visionneuse
  Windows par défaut sans que l'application décode ou charge l'image en mémoire.
- Action **Bannir** dans le panneau de revue : exclut durablement l'image de la
  rotation sans supprimer le fichier. La liste des images bannies est persistée
  dans `config.json` (champ `banned`) et survivent aux Rafraîchir et redémarrages.
- Action **Corbeille** dans le panneau de revue : envoie le fichier à la Corbeille
  Windows (opération réversible depuis la Corbeille). Après un bannissement ou une
  suppression portant sur le lot en cours, l'écran concerné reçoit immédiatement
  une nouvelle image de remplacement (remplacement automatique par écran).
- Raccourcis clavier globaux personnalisables, actifs que la fenêtre soit au
  premier plan ou masquée. Quatre actions avec combinaisons par défaut :
  Win+Maj+V (Revoir en cours), Win+Maj+B (Revoir précédentes), Win+Maj+N (Image
  suivante), Win+Maj+Espace (Pause / Reprise). Section « Raccourcis » repliable
  dans la fenêtre : cases à cocher de modificateurs, bouton « Définir la touche »
  et bouton « Réinitialiser les raccourcis ». Détection de conflit : une
  combinaison non enregistrable (déjà réservée par Windows ou une autre
  application) est signalée en rouge avec la mention « déjà utilisé ». Les
  raccourcis sont persistés dans `config.json` (champ `hotkeys`).
- Icône de zone de notification (tray) et fonctionnement en arrière-plan :
  fermer la fenêtre (bouton X) ou la réduire (minimize) masque l'interface sans
  arrêter la rotation. Menu tray (clic droit) : « Image suivante »,
  « Pause / Reprise », « Revoir en cours », « Afficher la fenêtre » et
  « Quitter » (seule option qui termine réellement l'application). Argument
  `--tray` : démarre l'application directement masquée, présente uniquement dans
  la zone de notification.
- Arrêt à l'épuisement : la rotation s'arrête une fois toutes les images d'un
  dossier affichées, au lieu de remélanger en boucle. L'historique des images
  vues est persisté dans `state.json` (fichier séparé de `config.json`, écrit à
  chaque fond appliqué). Une image neuve déposée dans un dossier réactive
  automatiquement ce dossier au Rafraîchir ou au redémarrage.
- Compteur « vues / total » par dossier dans la fenêtre, avec la mention
  « épuisé » en ambre lorsque toutes les images d'un dossier ont été vues. Bouton
  « Recommencer » par dossier (efface les vues de ce dossier) et bouton global
  « Tout réinitialiser le cycle ».

### Modifié

- Mode d'affichage des fonds passé de `DWPOS_FILL` (remplissage avec recadrage) à
  `DWPOS_FIT` (image entière mise à l'échelle de l'écran, centrée, ratio
  préservé).

## [0.1.0] - 2026-06-21

Première version.

### Ajouté

- Rotation de fonds d'écran multiécran via `IDesktopWallpaper` (COM), une image
  par moniteur.
- Interface graphique minimale `eframe`/`egui` (feature `glow`, sans web) :
  ajout/suppression de dossiers, liste des dossiers, Démarrer/Arrêter,
  Rafraîchir, réglage de l'intervalle.
- Sélecteur de dossier natif Win32 via `rfd`.
- Scan de dossiers non récursif et ponctuel (démarrage et Rafraîchir
  uniquement), filtrage par extension insensible à la casse.
- Playlist à mélange Fisher-Yates avec curseur : aucune répétition avant
  épuisement, remélange en bout de liste.
- Attente dormante reposant sur `request_repaint_after` (aucun thread de
  polling, aucune activité disque entre deux ticks).
- Persistance `config.json` (dossiers + intervalle), écrite uniquement sur
  action utilisateur ; intervalle ramené au minimum (`MIN_INTERVAL_SECS = 5 s`)
  au chargement.
- Tests unitaires : playlist, scan/filtre d'extensions, round-trip et clamp de
  la configuration.

[Non publié]: https://github.com/saulduarte-pdm/vitral/compare/v0.21.0...HEAD
[0.21.0]: https://github.com/saulduarte-pdm/vitral/releases/tag/v0.21.0
