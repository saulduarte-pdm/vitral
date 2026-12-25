# Backlog — Fonctionnalités dormantes & symboles inutilisés

**Statut :** lots 1–3 **partiellement livrés** (2026-09-07). Restent : `prolonger::poser`, `assets/stitch/*`, lot 4 jetons DS.  
**Date d’inventaire :** 2026-09-04, recalé 2026-09-07.  
**Spec :** [`specs/2026-09-07-code-dormant.md`](../specs/2026-09-07-code-dormant.md).  
**Périmètre restant :** *ne pas* lancer un grand prune jetons DS ; `prolonger::poser` / stitch disque seulement si un chantier dédié s’ouvre. Complète [`BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md`](BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md).

## Méthode

- `cargo check` et `cargo clippy --all-targets` (2026-09-04) : **aucun warning `unused` / `dead_code`** en build dev — tout est soit utilisé, soit couvert par `#[allow(dead_code)]`.
- Recherche systématique de `#[allow(dead_code)]`, `#[allow(unused_imports)]`, et relecture des chemins UI remplacés par la refonte console (compact / étendu / Paramètres).

## Politique volontaire

Le PRD et la clôture design (2026-08-20) **excluent une chasse agressive au code mort** : jetons DS, widgets et textures stitch sont conservés pour une réutilisation future ou une tranche de destylisation. Ce backlog sert à **savoir ce qui dort**, pas à justifier un grand nettoyage immédiat.

---

## 1. Fonctionnalités dormantes (comportement prévu, non exposé à l’utilisateur)

| Fonctionnalité | État | Fichiers / symboles | Note |
|----------------|------|---------------------|------|
| **Liste des médias d’amorce au démarrage** | **Livré** UI (2026-09-07) | `amorce_ui.rs` + moteur | Fiche : [`BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md`](BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md) |
| **Effacer l’historique de session** (table vue étendue) | **Réactivé** (lot 1 P3, 2026-09-07) | `HistoriqueSession::vider` + `confirm_effacer_session` (`etendu.rs`) | Vue étendue, filtre TOUT ; confirmation in-place ; pas d’écriture `state.json` |
| **Sélecteur de langue drapeaux** (popup stitch) | **Retiré** (2026-09-07, P2.1) | — | `ui_selecteur_langue` plus compilé. Combo texte Paramètres (`ui_parametres/langue.rs`) reste le chemin live |
| **Panneau central legacy** (vignette + « Vue étendue » + drapeaux) | **Retiré** (2026-09-07, P2.1) | — | `ui_panneau_central` supprimé. `ui_gestion_dossiers` du même fichier reste **vivant** (onglet Dossiers Paramètres) |
| **Pied compact / étendu legacy** | **Retiré** (2026-09-07, P2.1) | — | Module `ui_bas/pied.rs` (`poser_compact`, `poser_etendu`) supprimé |
| **Carte « Prolonger » legacy** | Remplacée par les **puits** (bande surface) | `prolonger::poser` (`prolonger.rs`) | `etats_ligne_ecran` / `EtatsLigneEcran` restent **vivants** (compact, revue) |
| **Formats chrono condensés** | Remplacés par affichage puits actuel | `format_min_dixieme`, `chrono_serre` (`compact.rs`) | Conservés pour les tests unitaires du format |
| **Champ intervalle éditable (ancienne ligne Paramètres)** | **Déjà retiré** (avant P2.1) | — | `largeur_champ_intervalle` / `ui_champ_intervalle` absents du code. Spec : `docs/archive/specs/2026-08-30-intervalle-saisie-clavier.md` |
| **Pause minimale configurable** | Constante jamais branchée | `MIN_PAUSE_SECS` (`config.rs`) | Réservée à une future borne basse de pause |

---

## 2. Chemins UI remplacés (code hérité encore compilé)

```
Ancien flux (retiré 2026-09-07 P2.1)     Flux live (2026)
────────────────────────────────────     ─────────────────
ui_panneau_central                       ui_panneau_bas → compact / etendu
  ├─ vignette app_icon (stitch)            ├─ bande statut + transport + puits
  ├─ ui_selecteur_langue (drapeaux)        └─ pied intégré (intervalle, engrenage)
  └─ bouton Vue étendue
pied::poser_compact / poser_etendu         compact::poser / etendu::poser_pied
prolonger::poser (encore compilé)          puits par écran (compact + étendu)
```

**Stitch (B1, 2026-09-07 P2.1) :** `ensure_stitch_textures`, `StitchTextures` et `InterfaceState.stitch_tex` ont été retirés. Les `include_bytes!` stitch ne sont plus compilés (gain RAM / binaire). Les fichiers `assets/stitch/*` restent **sur disque** (gel cinq-entrées, ne pas les supprimer ici). Rien ne peint stitch sur le chemin live.

---

## 3. Inventaire `#[allow(dead_code)]` (par fichier)

### `src/ui.rs` — textures et champs intervalle

`StitchTextures` / `ensure_stitch_textures` / `ui_selecteur_langue` / `largeur_champ_intervalle` : **retirés** (P2.1 ou avant). Plus de `#[allow(dead_code)]` dans ce fichier pour ces symboles.

### `src/ui_central.rs`

`ui_panneau_central` : **retiré** (P2.1). `ui_gestion_dossiers` reste vivant.

### `src/ui_bas/`

| Fichier / symbole | Rôle |
|-------------------|------|
| `mod pied` | **Retiré** (P2.1) — fichier `pied.rs` supprimé |
| `mod prolonger` (module) | Supprime l’avertissement sur `poser` ; le sous-module reste importé pour `etats_ligne_ecran` |
| `prolonger::poser` | Carte Prolonger |
| `compact::format_min_dixieme`, `chrono_serre` | Format chrono condensé (tests) |

### `src/ds/tokens.rs` — jetons design réservés

Couleurs : `ACCENT`, `SEEK_INK`, `SEEK_REWIND`, `SEEK_FORWARD`, `SURFACE`, `BG`, `SURFACE_1`, `SURFACE_2`, `CTA`.  
Typo : `TEXT_HEADING`, `TEXT_BODY`, `TEXT_BTN_FULL`, `TEXT_BTN_XL`, `TEXT_LABEL_LG`, `TEXT_LABEL_XL`, `STAT_TEXT_SIZE`, `STAT_POWER_COMPACT_SIZE`.  
Espacement : `SPACING_SM`, `SPACING_MD`.  
Pied legacy (P2.1) : `PIED_H`, `PIED_BTN`, `PIED_PLUSMOINS_S`, `PIED_GAP`, `accent_font` — `#[allow(dead_code)]`, non supprimés (jetons DS / `docs/PLAN.md`).

### `src/ds/widgets.rs` — widgets legacy

| Symbole | Rôle |
|---------|------|
| `StatusKind::Error` | Variante seule morte ; `Warning` / `Empty` vivants via `status_label` |
| `button_primary`, `toggle_button`, `button_primary_sized`, `button_danger_sized` | Boutons orange / danger taille fixe |
| `pastille_intervalle`, `button_primary_full`, `button_utility_full` | Cartes compactes historiques |
| `button_icon_text_centered`, `bouton_icone_pied`, `bouton_basculer_vue_pied`, `bouton_parametres_pied` | **Dormants** depuis P2.1 (selecteur drapeaux / pied.rs) ; conservés avec `#[allow(dead_code)]` |

`small_button_danger` est **vivant** (`ui_central.rs` → gestion dossiers).

### `src/scanner.rs` — API playlist

| Méthode | Usage |
|---------|-------|
| `Playlist::len`, `is_empty`, `next_batch` | Tests uniquement ; prod utilise `next_batch_filtered`, `apercu`, etc. |

### `src/config.rs`

| Symbole | Note |
|---------|------|
| `MIN_PAUSE_SECS` | Jamais lu |

### `src/historique_session.rs`

| Symbole | Note |
|---------|------|
| `HistoriqueSession::vider` | **Réactivé** (lot 1 P3, 2026-09-07) — UI étendue, filtre TOUT |

### `src/i18n/mod.rs`

| Symbole | Note |
|---------|------|
| `Lang::nom_natif` | Attribut **périmé** : utilisé par `ui_parametres/langue.rs` (combo texte) |
| `TrKey::ALL` | Tests `aucune_traduction_vide` uniquement (hors `--release` si filtré) |

### `src/profil.rs`

Le commentaire « pas encore branché » sur `ErreurProfil` est **obsolète** : les profils sont branchés (`ui_parametres/profils.rs`, tray, `app_profils.rs`). Pas d’`#[allow(dead_code)]` sur les fonctions — module **vivant**.

---

## 4. Clés i18n orphelines (traduites, jamais affichées)

| Clés `TrKey` | Intention |
|--------------|-----------|
| `EffacerHistorique`, `EffacerHistoriqueTitre`, `EffacerHistoriqueMessage` | **Vivantes** (lot 1 P3) — confirmation « effacer l’historique de session » (étendu, filtre TOUT) |

Les clés `BtnEffacerHistorique` / `TitreConfirmEffacerHistorique` / `CorpsConfirmEffacerHistorique` sont **vivantes** mais servent à activer `config.historique_memoire` (Paramètres → Avancé), pas à vider la table session — naming ambigu à clarifier si le bouton session est remonté.

---

## 5. Chantiers gelés / abandonnés (hors code mort strict)

Référence : `docs/archive/specs/2026-07-02-backlog.md`

| Chantier | Statut |
|----------|--------|
| P2 — Miniatures revue | Abandonné (coût binaire `image`) |
| P4 — Contrôle par écran | Prévu V2 (2026-10-02) — [`specs/2026-10-02-interface-moderne-v2.md`](../specs/2026-10-02-interface-moderne-v2.md) |
| Saisie clavier intervalle | **Livré** (2026-09-07) — [`2026-09-07-intervalle-saisie-clavier.md`](../specs/2026-09-07-intervalle-saisie-clavier.md) |
| Proportions compact multi-écran | **Clos** (2026-09-07) — étirement plus observé. Spec [`2026-09-07-vue-compacte-proportions-dpi.md`](../specs/2026-09-07-vue-compacte-proportions-dpi.md) § Constat |

---

## 6. Quand traiter ce backlog

**Ne pas** lancer un grand nettoyage en parallèle d’un chantier UI actif.

Ordre d’exécution : [`specs/2026-09-07-code-dormant.md`](../specs/2026-09-07-code-dormant.md). Résumé :

1. **Réactiver** ce qui a une valeur produit : liste d’amorce — **fait** ; bouton effacer historique session — **fait** lot 1 (`vider`).
2. **Retirer le chargement stitch inutile** — **fait** P2.1 (`ensure_stitch_textures` / `StitchTextures` plus compilés). Fichiers `assets/stitch/*` encore sur disque (gel).
3. **Supprimer** les modules entièrement remplacés — **fait** P2.1 pour `pied.rs`, `ui_panneau_central`, `ui_selecteur_langue`. `prolonger::poser` reste compilé (**pas fait**).
4. **Réduire** les `#[allow(dead_code)]` sur jetons DS seulement quand une tranche de destylisation le justifie (lot 4, **pas fait**).

## Critère d’acceptation (futur nettoyage)

- Chaque suppression ou rebranchement est listée ici ou dans une fiche chantier.
- `cargo clippy --all-targets -D warnings` reste vert.
- Aucune régression UI tray / compact / étendu / Paramètres / rotation.

## Relance

Avant un passage nettoyage : suivre [`specs/2026-09-07-code-dormant.md`](../specs/2026-09-07-code-dormant.md). Relancer `rg '#\[allow\(dead_code\)\]' src/` et mettre à jour ce document ; comparer avec les audits `FABL-AUDIT-REDESIGN.md` et `KIMI-AUDIT-REDESIGN.md` (points P0/P2 sur code mort).
