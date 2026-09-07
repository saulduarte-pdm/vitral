# Backlog — Fonctionnalités dormantes & symboles inutilisés

**Statut :** inventaire ouvert, priorité basse, hors sprint courant.  
**Date d’inventaire :** 2026-09-04.  
**Spec d’implémentation :** [`specs/2026-09-07-code-dormant.md`](specs/2026-09-07-code-dormant.md) — lots 1–4 séquencés.  
**Périmètre :** *ne pas nettoyer tant que le chantier n’est pas ouvert.* Cette fiche recense le code présent mais non branché au chemin live, ou marqué mort volontairement. Elle complète [`BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md`](BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md).

## Méthode

- `cargo check` et `cargo clippy --all-targets` (2026-09-04) : **aucun warning `unused` / `dead_code`** en build dev — tout est soit utilisé, soit couvert par `#[allow(dead_code)]`.
- Recherche systématique de `#[allow(dead_code)]`, `#[allow(unused_imports)]`, et relecture des chemins UI remplacés par la refonte console (compact / étendu / Paramètres).

## Politique volontaire

Le PRD et la clôture design (2026-08-20) **excluent une chasse agressive au code mort** : jetons DS, widgets et textures stitch sont conservés pour une réutilisation future ou une tranche de destylisation. Ce backlog sert à **savoir ce qui dort**, pas à justifier un grand nettoyage immédiat.

---

## 1. Fonctionnalités dormantes (comportement prévu, non exposé à l’utilisateur)

| Fonctionnalité | État | Fichiers / symboles | Note |
|----------------|------|---------------------|------|
| **Liste des médias d’amorce au démarrage** | Moteur OK, UI absente | `state.amorce`, `src/amorce.rs`, `bascule.rs` | Fiche : [`BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md`](BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md) — spec : [`specs/2026-09-07-liste-amorce-premier-fond.md`](specs/2026-09-07-liste-amorce-premier-fond.md) |
| **Effacer l’historique de session** (table vue étendue) | **Réactivé** (lot 1 P3, 2026-09-07) | `HistoriqueSession::vider` + `confirm_effacer_session` (`etendu.rs`) | Vue étendue, filtre TOUT ; confirmation in-place ; pas d’écriture `state.json` |
| **Sélecteur de langue drapeaux** (popup stitch) | Remplacé par combo texte Paramètres | `App::ui_selecteur_langue` (`ui.rs`) | Appelé uniquement depuis `ui_panneau_central` (§2), lui-même mort |
| **Panneau central legacy** (vignette + « Vue étendue » + drapeaux) | Remplacé par console compacte / étendue | `App::ui_panneau_central` (`ui_central.rs`) | `ui_gestion_dossiers` du même fichier reste **vivant** (onglet Dossiers Paramètres) |
| **Pied compact / étendu legacy** | Remplacé par pied intégré compact / `etendu::poser_pied` | Module `ui_bas/pied.rs` (`poser_compact`, `poser_etendu`) | Module entier marqué `dead_code` |
| **Carte « Prolonger » legacy** | Remplacée par les **puits** (bande surface) | `prolonger::poser` (`prolonger.rs`) | `etats_ligne_ecran` / `EtatsLigneEcran` restent **vivants** (compact, revue) |
| **Formats chrono condensés** | Remplacés par affichage puits actuel | `format_min_dixieme`, `chrono_serre` (`compact.rs`) | Conservés pour les tests unitaires du format |
| **Champ intervalle éditable (ancienne ligne Paramètres)** | Remplacé par ± dans le pied | `largeur_champ_intervalle`, `ui_champ_intervalle` (`ui.rs`) | Spec : `docs/specs/2026-08-30-intervalle-saisie-clavier.md` (backlog saisie clavier) |
| **Pause minimale configurable** | Constante jamais branchée | `MIN_PAUSE_SECS` (`config.rs`) | Réservée à une future borne basse de pause |

---

## 2. Chemins UI remplacés (code hérité encore compilé)

```
Ancien flux (dormant)                    Flux live (2026)
─────────────────────                    ─────────────────
ui_panneau_central                       ui_panneau_bas → compact / etendu
  ├─ vignette app_icon (stitch)            ├─ bande statut + transport + puits
  ├─ ui_selecteur_langue (drapeaux)        └─ pied intégré (intervalle, engrenage)
  └─ bouton Vue étendue
pied::poser_compact / poser_etendu         compact::poser / etendu::poser_pied
prolonger::poser                           puits par écran (compact + étendu)
```

**Effet secondaire :** `ensure_stitch_textures` est encore appelé depuis `ui_bas/mod.rs` à chaque frame du panneau bas, mais le chemin live **n’affiche plus** `app_icon`, `plus1`, `plus10`, `reset` ni les drapeaux — seuls les glyphes Lucide / texte sont utilisés. Les bitmaps stitch sont donc **chargés en RAM sans consommation UI** (coût mémoire + temps de premier rendu).

---

## 3. Inventaire `#[allow(dead_code)]` (par fichier)

### `src/ui.rs` — textures et champs intervalle

| Symbole | Rôle historique |
|---------|-----------------|
| `StitchTextures::plus1`, `plus10`, `reset` | Boutons seek / reset en icônes bitmap (Phase 8 → texte Lucide) |
| `largeur_champ_intervalle`, `ui_champ_intervalle` | Saisie intervalle sur une ligne Paramètres |

`ui_selecteur_langue` n’est pas marqué `dead_code` mais n’est **pas sur le chemin live** (voir §1).

### `src/ui_central.rs`

| Symbole | Rôle |
|---------|------|
| `ui_panneau_central` | Ancien `CentralPanel` compact avec vignette + drapeaux |

### `src/ui_bas/`

| Fichier / symbole | Rôle |
|-------------------|------|
| `mod pied` | Pied legacy |
| `mod prolonger` (module) | Supprime l’avertissement sur `poser` ; le sous-module reste importé pour `etats_ligne_ecran` |
| `prolonger::poser` | Carte Prolonger |
| `compact::format_min_dixieme`, `chrono_serre` | Format chrono condensé (tests) |

### `src/ds/tokens.rs` — jetons design réservés

Couleurs : `ACCENT`, `SEEK_INK`, `SEEK_REWIND`, `SEEK_FORWARD`, `SURFACE`, `BG`, `SURFACE_1`, `SURFACE_2`, `CTA`.  
Typo : `TEXT_HEADING`, `TEXT_BODY`, `TEXT_BTN_FULL`, `TEXT_BTN_XL`, `TEXT_LABEL_LG`, `TEXT_LABEL_XL`, `STAT_TEXT_SIZE`, `STAT_POWER_COMPACT_SIZE`.  
Espacement : `SPACING_SM`, `SPACING_MD`.

### `src/ds/widgets.rs` — widgets legacy

| Symbole | Rôle |
|---------|------|
| `StatusKind::Error` | Variante seule morte ; `Warning` / `Empty` vivants via `status_label` |
| `button_primary`, `toggle_button`, `button_primary_sized`, `button_danger_sized` | Boutons orange / danger taille fixe |
| `pastille_intervalle`, `button_primary_full`, `button_utility_full` | Cartes compactes historiques |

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
| `HistoriqueSession::vider` | Effacer la table session (UI non branchée) |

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
| `EffacerHistorique`, `EffacerHistoriqueTitre`, `EffacerHistoriqueMessage` | Dialogue de confirmation « effacer l’historique de session » |

Les clés `BtnEffacerHistorique` / `TitreConfirmEffacerHistorique` / `CorpsConfirmEffacerHistorique` sont **vivantes** mais servent à activer `config.historique_memoire` (Paramètres → Avancé), pas à vider la table session — naming ambigu à clarifier si le bouton session est remonté.

---

## 5. Chantiers gelés / abandonnés (hors code mort strict)

Référence : `docs/specs/2026-07-02-backlog.md`

| Chantier | Statut |
|----------|--------|
| P2 — Miniatures revue | Abandonné (coût binaire `image`) |
| P4 — Contrôle par écran | Gelé |
| Saisie clavier intervalle | Spec [`2026-09-07-intervalle-saisie-clavier.md`](specs/2026-09-07-intervalle-saisie-clavier.md) (idée : `2026-08-30-intervalle-saisie-clavier.md`) |
| Proportions compact multi-écran | Spec [`2026-09-07-vue-compacte-proportions-dpi.md`](specs/2026-09-07-vue-compacte-proportions-dpi.md) (idée : `2026-08-30-vue-compacte-proportions-multi-ecran.md`) |

---

## 6. Quand traiter ce backlog

**Ne pas** lancer un grand nettoyage en parallèle d’un chantier UI actif.

Ordre d’exécution : [`specs/2026-09-07-code-dormant.md`](specs/2026-09-07-code-dormant.md). Résumé :

1. **Réactiver** ce qui a une valeur produit : liste d’amorce (spec dédiée), bouton effacer historique session (lot 1 de la spec code dormant).
2. **Retirer le chargement stitch inutile** si les drapeaux / icônes bitmap ne reviennent pas (lot 2).
3. **Supprimer** les modules entièrement remplacés (`pied.rs`, `ui_panneau_central`, `prolonger::poser`) une fois sûr qu’aucune maquette ne les réutilise (lot 3).
4. **Réduire** les `#[allow(dead_code)]` sur jetons DS seulement quand une tranche de destylisation le justifie (lot 4).

## Critère d’acceptation (futur nettoyage)

- Chaque suppression ou rebranchement est listée ici ou dans une fiche chantier.
- `cargo clippy --all-targets -D warnings` reste vert.
- Aucune régression UI tray / compact / étendu / Paramètres / rotation.

## Relance

Avant un passage nettoyage : suivre [`specs/2026-09-07-code-dormant.md`](specs/2026-09-07-code-dormant.md). Relancer `rg '#\[allow\(dead_code\)\]' src/` et mettre à jour ce document ; comparer avec les audits `FABL-AUDIT-REDESIGN.md` et `KIMI-AUDIT-REDESIGN.md` (points P0/P2 sur code mort).
