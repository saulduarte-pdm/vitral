# Spec — Code dormant : rebranchements utiles puis nettoyage

**Date :** 2026-09-07
**Statut :** prêt à implémenter par lots, hors sprint jusqu'à ouverture explicite
**Fiche amont :** [`BACKLOG-CODE-DORMANT.md`](../BACKLOG-CODE-DORMANT.md) (inventaire du 2026-09-04)
**Politique PRD :** pas de chasse agressive au code mort ; ce chantier **sait ce qui dort** et n'autorise qu'un nettoyage séquencé.

## 0b. Grille de décision — **validée 2026-09-07** (« ok pour tout »)

Inventaire au **2026-09-07**. Paquet retenu : réactiver A1–A3, laisser A4 + tout C + tout D, supprimer A5–A8 + tout B, nettoyer E. F inchangé.

### A — Produit (comportement utilisateur)

| # | Quoi | Où | Décision |
|---|---|---|---|
| A1 | Liste d’amorce (moteur vivant, UI absente) | `state.amorce`, `amorce.rs` | **Réactiver** via P2 — hors P3 |
| A2 | Effacer l’historique de session | `HistoriqueSession::vider` + `EffacerHistorique*` | **Réactiver** — lot 1 P3 |
| A3 | Champ intervalle Paramètres | `ui_champ_intervalle`, `largeur_champ_intervalle` | **Réactiver la logique** via P1, puis **supprimer** les 2 fn |
| A4 | `MIN_PAUSE_SECS` | `config.rs` | **Laisser** (borne future) |
| A5 | Sélecteur langue drapeaux stitch | `ui_selecteur_langue` | **Supprimer** (lot 3) |
| A6 | Panneau central legacy | `ui_panneau_central` | **Supprimer** (lot 3). Garder `ui_gestion_dossiers` |
| A7 | Pied legacy | `ui_bas/pied.rs` | **Supprimer** (lot 3) |
| A8 | Carte « Prolonger » | `prolonger::poser` | **Supprimer** la carte. **Laisser** `etats_ligne_ecran` |

### B — Charge inutile

| # | Quoi | Décision |
|---|---|---|
| B1 | `ensure_stitch_textures` sur compact/étendu | **Supprimer les appels live** (lot 2) |
| B2 | `StitchTextures::{plus1,plus10,reset}` (+ `app_icon`/`flags` avec A6) | **Supprimer** (lot 3) |
| B3 | `assets/stitch/*` | **Supprimer** avec A6/B2 |

### C — Destylisation / jetons DS

| # | Quoi | Décision |
|---|---|---|
| C1–C7 | `ACCENT`/`CTA`/`TEXT_*`/`SPACING_*`, `SEEK_INK`, alias SEEK, widgets `button_primary*`, `StatusKind::Error` | **Laisser** (PRD + `docs/PLAN.md`) |

### D — Tests / API

| # | Quoi | Décision |
|---|---|---|
| D1–D3 | `chrono_serre`, `Playlist::{len,is_empty,next_batch}`, `TrKey::ALL` | **Laisser** |

### E — Faux dormant

| # | Quoi | Décision |
|---|---|---|
| E1 | `Lang::nom_natif` | **Laisser le code**, **retirer** `#[allow(dead_code)]` (lot 1 ou 3, opportuniste) |
| E2 | Commentaire `ErreurProfil` | **Corriger** le commentaire (opportuniste) |

### F — Hors code mort (déjà tranché ailleurs)

| # | Quoi | Issue |
|---|---|---|
| F1 | Miniatures revue | Abandonné — ne pas réactiver |
| F2 | P4 contrôle par écran | Gelé — ne pas réactiver ici |

---

## 0. Décisions prises

| Question | Décision |
|---|---|
| Grand nettoyage unique ? | **Non.** Quatre lots, chacun testable seul. Un lot UI actif ailleurs → **stop**. |
| Liste d'amorce | **Hors de cette spec.** C'est [`2026-09-07-liste-amorce-premier-fond.md`](2026-09-07-liste-amorce-premier-fond.md). |
| Saisie clavier intervalle | **Hors de cette spec.** C'est [`2026-09-07-intervalle-saisie-clavier.md`](2026-09-07-intervalle-saisie-clavier.md). Le champ `ui_champ_intervalle` reste tant que cette spec-là n'est pas livrée. |
| Jetons DS `#[allow(dead_code)]` | **Laisser** (C1–C7). Lot 4 seulement avec `docs/PLAN.md`. |
| `MIN_PAUSE_SECS` | **Laisser.** |
| `assets/stitch/*` | **Supprimer** avec le lot 3 (B3). |
| Commentaire `ErreurProfil` / `nom_natif` allow | **Corriger** au passage (E1–E2), pas un lot dédié. |

## Problème

Après la refonte console, du comportement prévu n'est plus exposé, et des chemins UI hérités compilent encore (textures stitch chargées, modules `pied` / `ui_panneau_central` / `prolonger::poser`). L'inventaire existe ; il manque l'ordre d'exécution et les critères d'acceptation.

## Cible

1. Rebrancher ce qui a une **valeur produit** restante (effacer l'historique de session).
2. Arrêter de payer le **chargement stitch** si les bitmaps ne reviennent pas.
3. Retirer les modules **entièrement remplacés** une fois sûr.
4. Ne toucher aux jetons DS que pour une destylisation réelle.

## Lots

### Lot 1 — Bouton « Effacer l'historique de session »

`HistoriqueSession::vider` (`src/historique_session.rs`) n'est jamais appelé en prod. Les clés `EffacerHistorique`, `EffacerHistoriqueTitre`, `EffacerHistoriqueMessage` sont traduites et orphelines.

**Ne pas** réutiliser `BtnEffacerHistorique` / `TitreConfirmEffacerHistorique` / `CorpsConfirmEffacerHistorique` : elles servent déjà Paramètres → Avancé (`historique_memoire`). Naming ambigu, laissé tel quel.

**Cible UI**

- Vue **étendue**, filtre table **TOUT** (pas JOURNAL, pas FAVORIS/BANNIS).
- Contrôle texte discret à droite de la bande d'onglets (pas une corbeille par ligne — déjà tranché pour JOURNAL).
- Clic → dialogue de confirmation (titre + message des clés orphelines) → `vider()` → table vide, statut inchangé, rotation inchangée.
- Mémoire seule : pas d'écriture `state.json`. Nouvelle session = déjà vide.

**Fichiers :** `src/historique_session.rs` (retirer `#[allow(dead_code)]` sur `vider`), `src/ui_bas/etendu.rs`, éventuellement `src/app_interface.rs` (flag confirm, même esprit que `confirm_remove_all`). Tests unitaires : `vider` vide le vec (déjà là) + un test de garde « n'appelle pas persist ».

**Recette :** poser 3 fonds, étendu TOUT → Effacer → confirmer → 0 ligne ; JOURNAL intact ; Avancé « historique mémoire » inchangé.

### Lot 2 — Ne plus charger les textures stitch inutiles

`ensure_stitch_textures` (`src/ui.rs`) est encore appelé depuis `ui_bas/mod.rs` et `ui_bas/etendu.rs` à chaque premier rendu. Le chemin live n'affiche plus `app_icon`, `plus1`, `plus10`, `reset` ni les drapeaux.

**Cible**

- Retirer les appels depuis le panneau bas / étendu.
- Laisser la fonction et les bytes `assets/stitch/` tant que `ui_panneau_central` existe (lot 3). Au lot 3 : supprimer `ensure_stitch_textures`, `StitchTextures`, `ui_selecteur_langue` et **`assets/stitch/*`** (B3 validé).

**Recette :** compact + étendu + Paramètres + 6 langues : aucun changement visuel. Premier rendu pas plus lent (idéalement plus rapide d'un chargement RGBA).

### Lot 3 — Supprimer les modules UI remplacés

Uniquement après le lot 2. Les maquettes stitch **ne sont pas** conservées (B3).

| À retirer | Remplacé par |
|---|---|
| `App::ui_panneau_central` (`src/ui_central.rs`) | `ui_panneau_bas` → compact / étendu |
| `App::ui_selecteur_langue` (`src/ui.rs`) | combo Paramètres (`ui_parametres/langue.rs`) |
| `ui_bas/pied.rs` (`poser_compact`, `poser_etendu`) | pied intégré compact / `etendu::poser_pied` |
| `prolonger::poser` | puits. **Garder** `etats_ligne_ecran` / `EtatsLigneEcran` (compact, revue) |

`ui_gestion_dossiers` dans `ui_central.rs` reste **vivant** (onglet Dossiers). Ne pas supprimer le fichier entier sans extraire cette fonction.

`format_min_dixieme` / `chrono_serre` : **conserver** (tests de format). `MIN_PAUSE_SECS` : ne pas supprimer (borne future).

**Critère :** `cargo clippy --all-targets -- -D warnings` vert. Compact / étendu / Paramètres / tray inchangés.

### Lot 4 — Jetons DS (facultatif)

Couleurs / typo / spacing marqués `dead_code` dans `src/ds/tokens.rs` et widgets `button_primary*` dans `src/ds/widgets.rs`. À ouvrir seulement avec une tranche de destylisation (`docs/PLAN.md`). Pas de prune isolé.

## Ordre et dépendances

```
Lot 1 (produit)     ── indépendant, ouvrable maintenant
Lot 2 (stitch load) ── indépendant du lot 1
Lot 3 (modules)     ── après lot 2
Lot 4 (jetons)      ── après destylisation, jamais avant
Amorce UI           ── spec 2026-09-07-liste-amorce-premier-fond (pas ici)
Intervalle clavier  ── spec 2026-09-07-intervalle-saisie-clavier (garde ui_champ_intervalle)
```

Avant un passage : `rg "#\[allow\(dead_code\)\]" src/` et mettre à jour `docs/BACKLOG-CODE-DORMANT.md`.

## Hors périmètre

- Miniatures revue (P2 abandonné).
- P4 contrôle par écran (gelé).
- Réécrire le design system.
- Chasser `Playlist::len` / `is_empty` / `next_batch` (tests uniquement — utiles).
- Fusionner les clés i18n historique mémoire vs session (clarification future, pas ce chantier).

## Critères d'acceptation (global)

- [ ] Chaque suppression ou rebranchement est nommé dans cette spec ou dans la fiche backlog.
- [ ] `cargo clippy --all-targets -- -D warnings` vert après chaque lot.
- [ ] Aucune régression UI tray / compact / étendu / Paramètres / rotation.

## Relance

Relire `docs/BACKLOG-CODE-DORMANT.md` (inventaire) puis cette spec (ordre). Ne pas lancer le lot 3 pendant un chantier UI compact/étendu ouvert.
