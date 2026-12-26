# DESIGN.md — Système de design Vitral (spec Claude Design)

| Métadonnée | Valeur |
|---|---|
| Nom de l'app | **Vitral** (`APP_NAME`, jamais traduit) |
| Plateforme | Windows 11, `x86_64-pc-windows-msvc` |
| Stack UI | Rust / eframe 0.29 + egui 0.29 (`glow`, sans web) |
| Référence | Commit `f70f755` — `feat(ui): implémentation spec Claude Design` |
| Maquette | `Vitral UI redesign mockups/Vitral Console.dc.html` |
| Sources | `src/ds/*`, `src/ui_bas/*`, `src/ui_parametres/*`, `src/ds/regie.rs` |

Ce document décrit l'interface **telle qu'implémentée** après la refonte Claude
Design. Les écarts documentés par rapport à la maquette figurent dans
[`interne/claudedesign.md`](interne/claudedesign.md).

---

## Architecture UI

### Layout

- **Compact (480 px)** : statut surface → transport → puits → pied
- **Étendu (760 px)** : statut → table session → bandes (puits) → jetons (pied)
- **Paramètres (760 px)** : remplace compact/étendu ; hauteur zone de travail
- **Hauteur** : auto-size au contenu (compact), zone de travail (étendu et Paramètres)

Marges panneau : **12×10** px. Gouttière régie : **6** px.

### Interface Moderne

Seconde coquille, à côté de Legacy que décrit le reste de ce document. Code :
`src/ui_moderne/`, jetons et pièces dans `src/ds/instrument.rs`, choix dans
`src/coquille.rs`.

- **Compact 512 px** : statut (32), transport (40), voies, pied
  (32). Marge 12, écart 8. Au-delà de la zone de travail, les voies défilent ;
  transport et pied restent.
- **Touches de transport** : écart 8 en Nuit, 4 en Jour. À écart égal, le vide
  paraît plus large entre des touches blanches.
- **Étendu 760 px** : même ordre que Legacy. Filtres et table de session au
  centre ; transport, voies et pied en bas.
- **Voie** : une seule rangée de 32 par écran, toutes dans un même panneau. De
  gauche à droite : écran, type, nom du fichier ou position de la vidéo, puis
  d'un seul tenant choisir, suivant, favori, bannir, corbeille et sauts. Les
  sauts restent en place, inactifs, sur une image. Pose en cours, échec et
  choix en attente remplacent le contenu de la rangée sans en ajouter ; une
  pose réussie ne dit rien.
- **Tab suit l'ordre de lecture** : la corbeille ne vient jamais avant
  « Choisir… ».
- **État jamais porté par la couleur seule** : mot, forme du témoin (creux,
  anneau, plein) dans la bande de statut, étoile pleine ; un bouton en vigueur
  passe de l'encre colorée à l'aplat. Pas de rond dans un bouton. Focus
  clavier : anneau de 2 px.
- **Couleurs franches, une par rôle.** Les rôles viennent de Legacy, les
  teintes du design system Instrument, avivées pour le fond sombre :

| Rôle | Où | Nuit | Jour |
|---|---|---|---|
| cuivre plein | Poser, onglet choisi | `#C45131` | `#C45131` |
| cuivre cerné, sur fond `#3A1F18` / `#F8E3DC` | Arrêter, Démarrer | `#F07A58` | `#B0432A` |
| cuivre | EN LECTURE, VID, sauts avant | `#F07A58` | `#B0432A` |
| bleu | IMG, sauts arrière, pose en cours | `#6AAEFF` | `#1F5FAD` |
| violet | favori | `#AB8DFA` | `#6840C2` |
| jaune (aplat `#F0C535` dans les deux thèmes) | bannir, EN PAUSE, Pause et Noir en vigueur | `#F0C535` | `#7A5F00` |
| rouge | corbeille, Quitter, échec | `#FF6B61` | `#B42318` |

| Neutre | Nuit | Jour |
|---|---|---|
| sol / panneau | `#121314` / `#191A1C` | `#ECECEA` / `#F6F6F4` |
| relevé / filet | `#292B2F` / `#3D4046` | `#FFFFFF` / `#C4C4BF` |
| encre / encre 2 | `#F5F4F1` / `#C2C0BA` | `#1A1A19` / `#585854` |

**Perso** (`src/ds/couleurs_moderne.rs`) : l'utilisateur choisit le fond et la
couleur principale, tout le reste s'en déduit. Un fond de teinte moyenne est
assombri ou éclairci. Chaque encre est ajustée jusqu'au contraste 4,5. Jaune,
violet, rouge, bleu et le cuivre de VID et des sauts avant gardent leur teinte.
Six modèles (`MODELES`) servent de départ ; des couleurs composées à la main
remplacées par un modèle restent proposées à côté.

### Composants

| Composant | Rôle |
|---|---|
| **Statut** | Anneau ou pastille 7 px (`TemoinEtat`) ; capitales EN LECTURE / EN PAUSE / À L'ARRÊT / AUCUNE SOURCE ; synthèse profil et dossiers |
| **Transport** | play/pause/next/prev (boutons oxide, rayon 2) ; CTA Démarrer (chrome) / Arrêter (oxide_dim) ; NOIR 72×34 (LED 6 px) |
| **Puits** | Bande surface par écran M{n} : chrono, badge VID/IMG, durée, seeks, ban, favori |
| **Pied** | INTERVALLE ±, bascule compact/étendu, engrenage (Paramètres), Quitter ; étendu : + Réinitialiser le cycle |
| **Table session** | En-têtes mono, lignes 36 px, hover, selected (fond en cours) |
| **Bandes** | Progression, statut, alertes (couleurs `couleurs_bandes` en config, défauts code) |
| **Jetons** | Puces filtres HISTORIQUE, onglets Paramètres, chips dossiers |

### Palette

Variantes : **Graphite** (défaut sombre), **Ardoise**, **Papier** (clair).

Les accents sont choisis pour le sombre. Une encre d'accent passe par
`Palette::lisible`, qui la fonce en clair jusqu'au contraste 4,5 ; un texte
secondaire passe par `encre_faible`. Pas de blanc fixe hors aplat coloré.

| Jeton | Graphite | Rôle |
|---|---|---|
| bg | `#111315` | Fond fenêtre |
| surface | `#15171A` | Bandes statut, pied intervalle |
| hairline | `#2A2D31` | Filets 1 px |
| ink | `#E4E5E7` | Texte principal |
| ink-muted | `#8F9398` | Libellés, LED NOIR repos |
| oxide | `#D8624A` | CTA Arrêter, témoin lecture, sélection |
| oxide-dim | `#2B1C19` | Fond CTA Arrêter, onglet actif |
| oxide_label | `#F0A493` | Encre Quitter, Corbeille, capture hotkey |

**Accents complémentaires** (hors oxide) :

- Sable `#D69A7A` (`SEEK_FORWARD`) : VID, seeks avant, filtre VID
- Cyan `#7AA8BA` (`SEEK_REWIND`) : IMG, seeks arrière, filtre IMG
- Ambre `#EAB308` : avertissements, dossiers épuisés
- Or `#FDC500` : favori

### Typo

| Rôle | Taille | Famille |
|---|---|---|
| Corps / boutons | 14 px | Segoe UI Variable (proportional) |
| Titres | 18 px | Segoe UI Variable |
| Capitales régie | 10,5 px + tracking | Monospace système |
| Chrono puits | 15 px | Monospace |
| Dense (Quitter, actions) | 12,5 px | Segoe UI Variable |
| Accent « Vitral » | — | Bahnschrift (titre chrome / modules legacy uniquement) |

### Géométrie

| Constante | Valeur |
|---|---|
| `COMPACT_W` | 480 |
| `WINDOW_MIN_W` | 760 |
| `RADIUS` | 2 |
| Transport | 34 px |
| Carrés transport | 44×34 |
| Pied | 26 px |
| Seeks | 20 px (±10 : 34 px, ±1 : 30 px) |
| Table ligne | 36 px |

### Tray

- **Double-clic gauche** : afficher la fenêtre (restaure compact, étendu ou Paramètres + onglet)
- **Clic droit** : menu contextuel natif (HMENU plat + sous-menu Profils)
- **Clic gauche simple** : n'ouvre pas le menu

---

## Modes de fenêtre

```mermaid
flowchart TD
  Tray["Icône tray"] -->|double-clic| Restore["Restaure dernier mode"]
  Compact["Compact 480"] -->|Vue étendue| Etendu["Étendu 760"]
  Etendu -->|Vue compacte| Compact
  Compact -->|engrenage| Params["Paramètres 760"]
  Etendu -->|engrenage| Params
  Params -->|Retour| Restore
```

1. **Compact** — télécommande quotidienne, pile verticale de bandes.
2. **Étendu** — table HISTORIQUE + transport/puits en bas.
3. **Paramètres** — six onglets, pas de transport.

---

## Composants régie (`src/ds/regie.rs`)

- `temoin` / `TemoinEtat` : pastille pleine (lecture), anneau (pause), atténuée (arrêt)
- `libelle_capitale` : mono, tracking, capitales
- `badge_type` : VID/IMG bordés, encre sable/cyan
- `glyphe_teinte` : étoile (or) / ban (rouge)
- `bouton_action` : Ouvrir neutre ; Corbeille/Supprimer encre saumon

---

## Paramètres (six onglets)

| Onglet | Contenu principal |
|---|---|
| Général | Thème, jetons, langue, profil, système, écrans |
| Dossiers | Sources, filtre, tri, compteurs, Recommencer, Tout recommencer |
| Favoris | Liste globale |
| Bannis | Liste + débannir / corbeille |
| Raccourcis | Six combos globaux, capture clavier |
| Avancé | hors_cloud, historique mémoire, intégrité mpv, diagnostic |

---

## Fichiers de référence

- Tokens et style : `src/ds/tokens.rs`, `src/ds/palette.rs`
- Widgets génériques : `src/ds/widgets.rs`
- Primitives régie : `src/ds/regie.rs`
- Vue compacte : `src/ui_bas/compact.rs`
- Vue étendue : `src/ui_bas/etendu.rs`
- Paramètres : `src/ui_parametres/mod.rs`
- Mise en page fenêtre : `src/app_update/mise_en_page.rs`

---

## Écarts vs maquette

Voir la section dédiée dans [`interne/claudedesign.md`](interne/claudedesign.md) (barre de titre native, NOIR 72 px,
transport au pied étendu, seeks cyan/sable, typo Segoe UI, etc.).
