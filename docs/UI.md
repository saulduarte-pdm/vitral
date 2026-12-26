# Interface utilisateur

Guide de l'interface **Legacy**, que gardent les installations antérieures à la
0.21.0. L'interface **Moderne**, celle d'une nouvelle installation, est décrite dans [`DESIGN.md`](DESIGN.md#interface-moderne) et dans
le [mode d'emploi](UTILISATION.md).

---

## Modes

| Mode | Largeur | Contenu |
|---|---|---|
| **Compact** | 480 px | bande statut (overlay message si vivant) → amorce → transport → puits → pied |
| **Étendu** | 760 px | bande statut → ligne message → amorce → table session → puits (2 col.) → pied |
| **Paramètres** | 760 px | Retour, onglets, contenu (sans transport) |

La hauteur du mode compact s'ajuste au nombre d'écrans actifs. Les modes
étendu et Paramètres occupent la hauteur de la zone de travail.

---

## Composants

### Bande statut (surface)

- Pastille 7 px : pleine oxide (lecture), anneau oxide (pause), atténuée (arrêt / aucune source)
- Libellé capitale : EN LECTURE, EN PAUSE, À L'ARRÊT, AUCUNE SOURCE
- Droite : profil (compact) ou synthèse dossiers/épuisés (étendu) ; engrenage + bascule de vue (étendu)
- Vue compacte : « Jouer les favoris » coché → slot Profil = **Favoris** (`TrKey::ProfilFavoris`) ; décoché → nom du profil réel. Étendu : synthèse au profil réel (inchangé) — [`BACKLOG-PROFIL-FAVORIS-COMPACT.md`](archive/BACKLOG-PROFIL-FAVORIS-COMPACT.md) (fait, recette compacte + étendu 2026-09-09).
- À l'arrêt, si une amorce posable existe : bloc « Prochain démarrage » (une ligne `Mn IMG fichier` par écran). Disparaît dès que la rotation tourne.
- Vue étendue : ligne statut centrée verticalement dans la bande (allocation RTL d'abord) — [`BACKLOG-BANDE-STATUT-ALIGNEMENT.md`](archive/BACKLOG-BANDE-STATUT-ALIGNEMENT.md) (fait, recette 2026-09-09).
- Vue compacte : rythme `STATUT · N dossiers · vues/total` (si sources présentes) — [`BACKLOG-BANDE-STATUT-SEPARATEURS.md`](archive/BACKLOG-BANDE-STATUT-SEPARATEURS.md).
- Vue compacte + Favoris : `vues/total` = curseur / taille de la playlist du cycle (pas `seen`) ; profil réel : somme `folder_infos` — [`BACKLOG-COMPTEUR-VUES-FAVORIS-COMPACT.md`](archive/BACKLOG-COMPTEUR-VUES-FAVORIS-COMPACT.md) (fait, 2026-09-10).
- Ligne message : compact = overlay dans la bande statut ; étendu = rangée sous la bande — geste ou panne seulement (journal pour le reste) — [`BACKLOG-LIGNE-MESSAGE-SURSAUTS.md`](archive/BACKLOG-LIGNE-MESSAGE-SURSAUTS.md) (fait, 2026-09-09).

### Ligne message

**Compact :** pas de rangée sous la bande. Un AFFICHER vivant (ou le texte `cycle_epuise`) **remplace** le libellé EN LECTURE / comptes / profil dans la bande statut. La pastille play/pause/arrêt reste. Une ligne, élision en fin, infobulle = texte entier. TTL inchangés. La fenêtre compacte ne change pas de hauteur pour un commentaire.

**Étendu :** `ligne_message` sous la bande, hauteur 0 si rien de vivant ; CTA Recommencer si cycle épuisé (D5 : pas de CTA en compact).

- **AFFICHER** : résultat d'un geste (ban, favori, débannir, corbeille, dossiers retirés, cycle réinitialisé, précédent vide, profil, démarrage auto, historique effacé) **ou** panne (`Erreur` : pose, sauvegarde, corbeille, mpv ; avertissements d'échec réel : stock épuisé, aucun favori, aucune image). TTL : Info 3 s, avertissement 5 s, erreur 8 s. Un AFFICHER non-Erreur **tient** jusqu'à la fin de son TTL (un scan ne l'écrase pas).
- **JOURNAL session** (onglet HISTORIQUE) : scan, « N images à voir », « N écrans détectés », recyclage, « seules des vidéos restent », « dernières images », « fond appliqué », intégrité mpv. Pas d'overlay compact, pas de rangée étendue.
- **`diagnostic.log`** : toute `Erreur` affichée (et les traces techniques déjà journalisées à part). Distinct du JOURNAL de session.
- Épuisement du cycle : canal dédié `cycle_epuise` (texte ambre, sans TTL ; bouton Recommencer en étendu seulement), pas un `poser`. Sous épuisement, une `Erreur` TTL perce puis le texte d'épuisement reprend dans la **même** surface (bande compacte / rangée étendue).

Ne pas réserver de hauteur morte sous la bande.

### Transport

- **Gauche** : Démarrer (chrome + filet) ou Arrêter (oxide_dim + LED)
- **Droite** : ◀◀ pause ▶▶ STOP (bouton noir : LED 6 px + libellé)
- **◀◀ Fond précédent** : remonte jusqu'à 5 fonds de la session en cours
  (pas un toggle −1). Même geste au tray et via Win+Maj+P.
- **▶▶ Fond suivant** : si on a reculé, repose le lot quitté (puis le présent) ;
  hors recul, pose un lot neuf. Même règle pour le tick, le tray et Win+Maj+N.
  Désactivé si la rotation est arrêtée.

### Puits (bande surface)

Un puits par écran actif (M1, M2, …) :

- Chrono `mm:ss` et durée totale (vidéo) ou tirets (image)
- Badge **VID** (sable) ou **IMG** (cyan)
- Seeks −10 / −1 / +1 / +10 minutes (vidéo en cours)
- Favori, ban et corbeille (glyphes teintés). Raccourcis globaux : Win+Maj+G (favori) et Win+Maj+X (bannir) sur l'écran sous le curseur — [`BACKLOG-RACCOURCIS-FAV-BAN.md`](archive/BACKLOG-RACCOURCIS-FAV-BAN.md). Flash ~1 s après ban qui remplace : **livré** 2026-09-14 (PR #9, `rearm_timer`) — [`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](archive/BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md). Favori : timer inchangé.
- Vue compacte : libellés puits `M1`–`M9` en `FONT_CHRONO` ; `M10+` en `FONT_MONO_MICRO` afin de tenir dans le slot 22 px (sans élargissement ni troncature). Étendu inchangé. Recette visuelle runtime OK (2026-09-09) — [`BACKLOG-PUITS-LABEL-M-COMPACT.md`](archive/BACKLOG-PUITS-LABEL-M-COMPACT.md).

En vue étendue avec 2+ écrans : grille deux colonnes, chrono condensé.

### Table session (étendu uniquement)

Filtres en puces : **TOUT** · **FAVORIS** · **BANNIS** · **VIDÉOS** · **IMAGES** · **JOURNAL**

Colonnes : HEURE, ÉCR, FICHIER, TYPE, VUE, ACTIONS (Ouvrir, Bannir, Corbeille, étoile).
- Listes événementielles (bannis, favoris, table FAVORIS/BANNIS, journal session) : **plus récent en haut**. Dossiers : tri Nom / Ajout / Avancement inchangé — [`BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md`](archive/BACKLOG-LISTES-PLUS-RECENT-EN-HAUT.md).
- Trop-plein « vue » / « en cours » en bas : **clos** (ordre déjà livré, pas de patch moteur) — [`BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md`](archive/BACKLOG-HISTORIQUE-VUES-ENTRE-EN-COURS.md).

### Pied

**Compact** : cadre INTERVALLE (± 20 px) · Vue étendue · engrenage · Quitter

**Étendu** : INTERVALLE · Réinitialiser le cycle · Quitter (encre saumon)

Le chiffre `N s` est éditable (clic → champ ; Entrée persiste ; Échap annule).

**État vide** (aucun dossier) : INTERVALLE, Vue étendue et engrenage restent
accessibles ; CTA Ajouter un dossier et Paramètres au centre.

---

## Navigation

| Action | Où |
|---|---|
| Compact ↔ étendu | Pied : « Vue étendue » / bande statut : « Vue compacte ». Depuis Paramètres compacte, « Vue étendue » ferme Paramètres et ouvre la console étendue. |
| Paramètres | Engrenage (pied compact ou statut étendu) |
| Retour | Haut de la page Paramètres (revient à la vue d’où on a ouvert, compacte inchangée) |
| Quitter | Pied (compact ou étendu) ou menu tray |
| Masquer | Croix ou réduire (fenêtre hors écran, rotation continue) |

Afficher depuis le tray restaure le dernier mode (compact, étendu ou Paramètres
sur son onglet) pour la session en cours.

---

## Tray

- **Clic gauche** → panneau des actions par écran
- **Double-clic gauche** → afficher la fenêtre
- **Clic droit** → menu : Démarrer/Arrêter, suivant, précédent, pause, un
  sous-menu par écran, Profils, Écran noir / Quitter, Quitter, Interface
- **Argument `--tray`** → démarrage masqué

---

## Raccourcis globaux (défauts)

| Action | Raccourci |
|---|---|
| Revoir en cours | Win+Maj+V |
| Revoir précédentes | Win+Maj+B |
| Fond suivant | Win+Maj+N |
| Fond précédent | Win+Maj+P |
| Pause / Reprise | Win+Maj+Espace |
| Favori | Win+Maj+G (écran sous le curseur) |
| Bannir | Win+Maj+X (écran sous le curseur) |
| Afficher / masquer | Win+Maj+W |

Personnalisables dans Paramètres → Raccourcis.

---

## Écran de veille

Case **Écran de veille Windows** (`TrKey::ChkEcranDeVeille`) dans Paramètres,
bande système, à côté de « Lancer au démarrage ». Décochée par défaut. L'état
affiché est relu dans Windows à l'ouverture des paramètres.

Cochée, Vitral devient l'écran de veille : le cache montre l'amorce (le bloc
« Prochain démarrage »), une image par écran. Un écran sans image reste noir
et couvert. La veille ne pose pas ces images comme fond et ne les retire pas
de l'amorce. Vitral fermé, le cache s'affiche quand même. Vitral ouvert, la
vidéo et la minuterie gèlent le temps de la veille. STOP en cours : pas de
cache, l'écran reste noir.

Le délai et la sortie (souris, clavier) sont ceux de Windows.

---

## Voir aussi

- `docs/DESIGN.md` — tokens, palette, géométrie
- [`interne/claudedesign.md`](interne/claudedesign.md) — spec détaillée et écarts vs maquette
- `README.md` — utilisation complète (rotation, vidéo, configuration JSON)
