# Système de design — Vitral (spec Claude Design)

Document autoportant : centralise le système de design du projet Rust
`vitral` pour la console de régie post-refonte (`f70f755`). Les valeurs
citées proviennent du code source ; les fichiers sont indiqués à chaque
section.

Sources : `src/ds/tokens.rs`, `src/ds/palette.rs`, `src/ds/regie.rs`,
`src/ds/widgets.rs`, `src/ui_bas/compact.rs`, `src/ui_bas/etendu.rs`,
`Vitral UI redesign mockups/Vitral Console.dc.html`.

---

## 1. Identité et ton

- Console de régie Windows 11 pour rotation de fonds multi-écran ; vit
  dans la zone de notification.
- Palette **oxide** sobre (Graphite / Ardoise / Papier), accents sable/cyan
  pour VID/IMG et seeks — l'oxyde reste réservé au transport et à la
  sélection.
- Densité calquée sur la maquette Claude Design : capitales mono, bandes
  filetées, rayons 2 px.
- Aucun emoji : drapeaux de langue = textures RGBA embarquées.
- `APP_NAME` (« Vitral ») : constante unique, jamais traduite.

---

## 2. Palette (`src/ds/palette.rs`, `src/ds/tokens.rs`)

### Variantes

| Variante | bg | Usage |
|---|---|---|
| Graphite | `#111315` | Défaut sombre |
| Ardoise | `#14181D` | Sombre froid |
| Papier | `#F4F1EA` | Thème clair |

Jetons communs (Graphite) :

| Jeton | Hex | Rôle |
|---|---|---|
| surface | `#15171A` | Bandes statut, pied |
| hairline | `#2A2D31` | Filets |
| ink | `#E4E5E7` | Texte |
| ink-muted | `#8F9398` | Libellés secondaires |
| oxide | `#D8624A` | Transport, sélection |
| oxide-dim | `#2B1C19` | Fond Arrêter |
| oxide_label | `#F0A493` | Quitter, actions destructrices |

### Accents hors oxide

| Constante | Hex | Rôle |
|---|---|---|
| `SEEK_FORWARD` | `#D69A7A` | VID, seeks +, filtre VID |
| `SEEK_REWIND` | `#7AA8BA` | IMG, seeks −, filtre IMG |
| `AMBER` | `#EAB308` | Avertissements, épuisé |
| `FAVORI` | `#FDC500` | Étoile |
| `COLOR_ERROR` | `#DC2626` | Erreurs, ban actif |

`apply_style(ctx, palette)` applique la palette chaque frame après
`set_theme` (clair / sombre / auto + variante).

---

## 3. Typographie

### Fontes (`src/ds/icons.rs`, `install_fonts`)

1. **Proportional** : Segoe UI Variable (`SegUIVar.ttf`), repli Segoe UI.
2. **Monospace** : police système egui (chrono, capitales régie).
3. **Accent** (`FontFamily::Name("accent")`) : Bahnschrift — titre « Vitral »
   uniquement.
4. Lucide en fin de pile (icônes Settings, Star, Ban, etc.).

Installation **avant** la première frame dans `eframe::run_native` (jamais
dans `update()`).

### Échelle (`src/ds/tokens.rs`)

| Constante | px | Usage |
|---|---|---|
| `FONT_BODY` / `FONT_BUTTON` | 14 | Corps, boutons |
| `FONT_TITLE` | 18 | Titres egui |
| `FONT_MONO_MICRO` | 10,5 | Capitales régie + tracking |
| `FONT_MONO_SMALL` | 11,5 | Compteurs, heure table |
| `FONT_CHRONO` | 15 | Chrono puits |
| `FONT_UI_SMALL` | 12,5 | Actions ligne, Quitter |

---

## 4. Géométrie

| Constante | Valeur | Usage |
|---|---|---|
| `COMPACT_W` | 480 | Vue compacte |
| `WINDOW_MIN_W` | 760 | Vue étendue, Paramètres |
| `RADIUS` | 2 | Coins widgets |
| `TRANSPORT_H` | 34 | Bande transport |
| `TRANSPORT_CARRE_W` | 44 | Carrés ◀◀ ▶▶ |
| `NOIR_W` | 72 | Bouton NOIR (maquette 60 + marge i18n) |
| `PIED_H` | 26 | Pied intervalle |
| `SEEK_H` | 20 | Hauteur seeks |
| `SEEK_W_LARGE` | 34 | ±10 min |
| `SEEK_W_PETIT` | 30 | ±1 min |
| `TABLE_ROW_H` | 36 | Ligne historique |

Marges panneau : 12×10. Gouttière régie (`GUTTER`) : 6.

Hauteur compacte : **auto-size** (pas de 322 px figés).

---

## 5. Composants régie (`src/ds/regie.rs`)

| Primitive | Description |
|---|---|
| `TemoinEtat` | Eteint / Lecture (plein) / Pause (anneau 7 px) |
| `libelle_capitale` | Mono, tracking, capitales |
| `badge_type` | VID/IMG bordé, encre sable/cyan |
| `glyphe_teinte` | Étoile or, ban rouge |
| `bouton_action` | Ligne historique ; accent saumon si destructif |
| `melange` / `filet_badge_type` | Dérivation filets sans 8e couleur |

CTA transport (`cta_transport` dans `compact.rs`) :

- Repos : surface + filet hairline (Démarrer)
- Lecture : oxide_dim + filet oxide (Arrêter)

---

## 6. Vues

### Compact 480

1. Statut surface (témoin + capitale + profil)
2. Transport (ou état vide)
3. Puits empilés (bande surface)
4. Pied : INTERVALLE, Vue étendue, engrenage

### Étendu 760

1. Statut + Vue compacte + engrenage
2. Bande HISTORIQUE (5 filtres)
3. Table session scrollable
4. Transport + puits 2 colonnes + pied (INTERVALLE, reset, Quitter)

### Paramètres 760

Six onglets : Général · Dossiers · Favoris · Bannis · Raccourcis · Avancé.

---

## 7. Tray (`src/tray/`)

- Menu plat natif (HMENU), sous-menu Profils
- `activer_menus_sombres()` : uxtheme ordinal 135
- Double-clic → restaurer fenêtre ; clic droit → menu
- Icône 32 px : couleur si actif, grisée si pause

---

## 8. Préférences transverses

- Pas d'image décodée en RAM ; disque silencieux entre ticks (MAO).
- Élision chemins par la gauche (`label_elide_px`), jamais `truncate()` sauf
  table fichier (cas documenté).
- Persistance JSON sur action utilisateur uniquement.
- Fenêtre sans barre des tâches (`with_taskbar(false)`), ancrage bas-droite.

---

## Écarts vs maquette (post-implémentation)

1. **Barre de titre** : HMENU / chrome Win32 natif, pas redessinée en egui
2. **NOIR** : 72 px au lieu de 60 (libellés i18n + LED 6 px)
3. **Transport étendu** : conservé au pied (accès lecture/pause en 760 px)
4. **Dossiers** : gestion dans Paramètres → Dossiers (la maquette prévoyait
   une bande DOSSIERS dédiée dans Paramètres — à venir)
5. **Filtre IMG** : 5e onglet (TOUT / FAVORIS / BANNIS / VID / IMG)
6. **Hauteur compacte** : auto-size (pas 322 px fixes ; maquette incluait
   titre natif)
7. **Typo** : Segoe UI + monospace (pas Public Sans / JetBrains Mono)
8. **Seeks** : encre sable/cyan conservée (la maquette alternait cyan/sable ;
   l'implémentation unifie le chrome des boutons seek mais garde les teintes
   directionnelles sur le glyphe)
9. **Bascule de vue** : libellés texte (« Vue étendue » / « Vue compacte »)
   plutôt qu'une double-flèche seule au pied
10. **Onglets Bandes / Intervalles** : données en `config.json`, UI à venir

---

## Divergences document historique → code actuel

L'ancienne version de ce fichier décrivait la palette orange/violet
(`PRIMARY` `#FD723B`, `ACCENT` `#AE72F8`), `COMPACT_W` 400 et `RADIUS` 8.
Ces valeurs sont **obsolètes** depuis `f70f755`. Se référer aux sections
ci-dessus et à `docs/DESIGN.md`.
