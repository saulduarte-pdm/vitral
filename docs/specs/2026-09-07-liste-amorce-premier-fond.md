# Spec — Liste d'amorce au prochain démarrage

**Date :** 2026-09-07
**Statut :** prêt à implémenter, hors sprint jusqu'à ouverture explicite
**Fiches amont :** [`BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md`](../BACKLOG-AMORCE-LANCEMENT-PREMIER-FOND.md), moteur livré [`2026-08-16-amorce-persistee-premiers-fonds.md`](2026-08-16-amorce-persistee-premiers-fonds.md)
**Inventaire lié :** [`BACKLOG-CODE-DORMANT.md`](../BACKLOG-CODE-DORMANT.md) §1 (fonctionnalité dormante : UI absente)

## 0. Décisions prises

| Question | Décision |
|---|---|
| Que montre-t-on ? | Les **chemins d'amorce réellement posables** : même filtre que `amorce::lot_utilisable` (fichier existe, pas une vidéo, un par écran actif). |
| Images et vidéos ? | **Images seulement.** Le moteur exclut les vidéos (coût mpv au démarrage). La note terrain « img/vid » décrit l'ancienne UI ; on n'étend pas l'amorce aux vidéos dans ce chantier. Badge **IMG** sur chaque ligne. |
| Où ? | **Compact et étendu**, sous la bande statut, **seulement à l'arrêt** (`!running`) et si le lot utilisable n'est pas vide. Pas en Paramètres, pas pendant la lecture (les puits montrent déjà le fond courant). |
| Libellé | Nom de fichier élidé ; tooltip = chemin complet. Préfixe `M{n}` aligné sur les puits (n = index 1-based de l'écran Vitral). |
| Miniatures ? | **Non.** P2 miniatures abandonné (`2026-07-02-backlog.md`). |
| Moteur pose / scan / persistance ? | **Intouchable.** Aucun changement à `amorce::calculer`, `persist_state`, `executer_bascule`, ni au scan. |
| Accélérer le premier fond ? | **Hors périmètre.** Le ressenti passe par la visibilité, pas par un nouveau chemin de pose. |

## Problème

Au démarrage, le premier fond peut encore paraître long (scan ~2 s si l'amorce est vide ou ignorée). L'utilisateur ne voit plus **quels médias** seront posés en premier. Le moteur persiste déjà `state.amorce` ; l'UI ne l'affiche pas.

## Cible

Avant de cliquer Démarrer, et tant que la rotation est arrêtée, la console montre **une ligne par écran qui recevrait un fond d'amorce**. Ça rassure sur ce qui va être posé et explique l'attente s'il n'y a rien à afficher (amorce vide → pas de bloc).

```
À L'ARRÊT
Prochain démarrage
  M1  IMG  coucher-soleil.jpg
  M2  IMG  foret.webp
```

## Lots

### Lot 1 — Afficher l'amorce utilisable

**Comportement**

1. Calculer `lot = amorce::lot_utilisable(&state.amorce, &ecrans_actifs, &|p| p.exists())` une fois par frame du panneau bas, **uniquement** si `!rotation.running` et dossiers non vides.
2. Si `lot` est vide : n'émettre **aucun** chrome (pas de titre orphelin).
3. Sinon : titre i18n (capitale, même esprit que EN LECTURE) + une ligne par couple `(ecran, chemin)` :
   - `M{ecran+1}`
   - badge **IMG** (`badge_type_chip` déjà dans `src/ds/regie.rs`)
   - nom de fichier élidé (`label_elide_px`, tooltip = `display()` du chemin)
4. Compact : le bloc s'insère **entre** `bande_statut` et le transport, dans `src/ui_bas/compact.rs`. La hauteur compacte suit déjà le nombre d'écrans via `mise_en_page` — le bloc ajoute ~une ligne de puits par entrée ; l'auto-resize existant doit l'absorber.
5. Étendu : même widget, entre `bande_statut` et `ligne_message` / onglets, dans `src/ui_bas/etendu.rs`. Extraire un helper partagé (`src/ui_bas/amorce.rs` ou fonction dans `ui_bas/mod.rs`) pour ne pas dupliquer le filtre.
6. i18n : une clé titre (`AmorceProchain` / « Prochain démarrage ») dans les **6 langues**. Pas de nouvelle clé par ligne (M{n} + IMG déjà compris).

**Fichiers**

- Créer : helper d'affichage (nouveau module mince sous `ui_bas/`, ou fonction unique)
- Modifier : `src/ui_bas/compact.rs`, `src/ui_bas/etendu.rs`, `src/ui_bas/mod.rs`, `src/i18n/{mod,fr,en,es,pt,hi,zh}.rs`
- Relire sans modifier : `src/amorce.rs`, `src/app_update/bascule.rs`, `src/state.rs`

**Tests**

- Helper pur : lot vide → 0 lignes ; 2 chemins / 2 écrans → 2 lignes dans l'ordre des écrans ; vidéo ou fichier absent sauté (déléguer à `lot_utilisable`, ne pas re-coder le filtre).
- i18n : `aucune_traduction_vide` reste vert (clé ajoutée à `TrKey::ALL`).
- Pas de test COM. Recette manuelle : bi-écran à l'arrêt → 2 noms ; Démarrer → le bloc disparaît ; Arrêter → le bloc revient (amorce recalculée à la dernière pose).

### Lot 2 — Diagnostic du délai (optionnel, lecture seule)

À n'ouvrir **que si** le lot 1 ne suffit pas au ressenti.

- Journaliser une fois par bascule Démarrer : amorce brute (`state.amorce.len()`), lot utilisable, `exists` par chemin, durée jusqu'à première pose COM, durée du scan.
- **Aucun** changement de pose. Sortie : note dans le journal existant (`diag::log`), pas une UI chrono.

## Hors périmètre

- Inclure des vidéos dans `state.amorce`.
- Miniatures, décodeur `image`, preview stitch.
- Modifier `calculer` / `doit_recalculer` / `demarrage_apres_scan`.
- Message d'erreur si fichiers disparus (repli silencieux déjà spécifié en 2026-08-16).
- Afficher l'amorce pendant la lecture ou en Paramètres.
- Changer le scan, le pre-chauffage, ou le seuil « fond < 200 ms » de la spec moteur.

## Critères d'acceptation

- [ ] À l'arrêt, bi-écran, amorce valide : deux lignes M1/M2 + IMG + nom de fichier, compact **et** étendu.
- [ ] Clic Démarrer : le bloc disparaît à la frame où `running` passe vrai ; les puits prennent le relais.
- [ ] Amorce vide ou fichiers absents : aucun titre « Prochain démarrage ».
- [ ] Tooltip d'une ligne = chemin complet.
- [ ] Aucune régression rotation, scan, tray, persist `state.amorce`.
- [ ] Recette sur binaire **recompilé** (`target\release\vitral.exe` du HEAD courant).

## Relance

Partir de cette spec. Relire `src/amorce.rs`, `docs/UI.md` (bande statut / puits), `src/ui_bas/compact.rs` (`bande_statut` puis transport). Ne pas rouvrir la spec moteur 2026-08-16 sauf contradiction constatée.
