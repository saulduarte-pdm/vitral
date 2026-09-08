# Spec — Raccourcis globaux Favori et Bannir

**Date :** 2026-09-07
**Statut :** spec prête, pas implémenté
**Fiche amont :** [`BACKLOG-RACCOURCIS-FAV-BAN.md`](../BACKLOG-RACCOURCIS-FAV-BAN.md)
**Design :** [`2026-09-07-raccourcis-fav-ban-design.md`](../superpowers/specs/2026-09-07-raccourcis-fav-ban-design.md)

## 0. Décisions prises

| Question | Décision |
|---|---|
| Cible | Écran sous le curseur (index `IDesktopWallpaper`, pas GDI). |
| Défauts | `super+shift+KeyA` / `super+shift+KeyX`. Win+Maj+F est pris par la recherche visuelle Windows / Bing (constat recette 2026-09-08). |
| Miss | No-op + diag, pas de focus. |
| Toggle | Identique au tray / glyphe. |
| Ban / timer / flash favori | Hors périmètre. |

## Problème

Six raccourcis globaux (`HotkeyAction`). Ban et favori n’existent que dans les puits, le tray (par écran) et la table session. Fenêtre masquée (`--tray`) : pas de geste clavier pour annoter / bannir le fond qu’on **regarde**.

## Cible

```
Curseur sur M2, fond B affiché
Win+Maj+A → B favori (M1 inchangé)
Win+Maj+A → B plus favori
Win+Maj+X → B banni + remplacé (timer déjà réarmé par 8705333)
Curseur hors écran utilisable → rien
```

Même règle fenêtre visible ou masquée.

## Lot unique

### Hit-test

Helper pur (`src/wallpaper.rs`) :

```
index_ecran_contenant(rects: &[(i32, i32, i32, i32)], x: i32, y: i32) -> Option<usize>
```

Rectangle = `(left, top, right, bottom)`. Contient ssi `left <= x && x < right && top <= y && y < bottom`. Premier match.

Sur `App` :

```
ecran_sous_curseur(&self) -> Option<usize>
  GetCursorPos → (x, y) ou None
  pour i in 0..monitor_count :
    Ok(rect) = monitor_rect(dw, i)
    si point dans rect :
      return Some(i) si ecran_utilisable(i) sinon None
  None
```

Ne pas appeler `MonitorFromPoint`.

### Hotkeys

`src/config.rs` — `Hotkeys` :

- `favorite: String` défaut `"super+shift+KeyA"`
- `ban: String` défaut `"super+shift+KeyX"`

`#[serde(default)]` déjà sur la struct : JSON sans ces champs → défauts. Étendre le test `hotkeys_anciens_sans_previous_ni_window_migrent_vers_defaut` (ou jumeau) : config à 6 champs conserve `next` custom, pose F / X. Étendre `hotkeys_defaut_parsent` et `hotkeys_defaut_non_vides`. Fixture littérale ~L428 : ajouter les deux champs.

`src/hotkeys.rs` — `HotkeyAction::{Favorite, Ban}` + deux tuples dans `apply`.

`src/main.rs` `handle_hotkey` :

```
Favorite => if let Some(i) = self.ecran_sous_curseur() { self.basculer_favori_ecran(i) }
Ban     => if let Some(i) = self.ecran_sous_curseur() { self.basculer_ban_ecran(i) }
```

Miss : `diag::log("hotkey favori ignore: pas d'ecran sous curseur")` (idem ban). Pas de `Focus`.

`src/app_update/fenetre.rs` — capture : `Favorite => hotkeys.favorite = combo`, `Ban => hotkeys.ban = combo`.

`src/ui_parametres/raccourcis.rs` — table `[8]` : après Pause, avant Afficher/masquer. Clé **nouvelle** `TrKey::ActionFavori` (6 langues + `TrKey::ALL`). Ban : `TrKey::BtnBannir`.

### Fichiers

- Modifier : `src/wallpaper.rs` (helper + tests hit-test)
- Modifier : `src/config.rs` (champs, Default, fixture, tests migration / parse)
- Modifier : `src/hotkeys.rs` (`HotkeyAction`, `apply`)
- Modifier : `src/main.rs` (`handle_hotkey` + `ecran_sous_curseur` **ou** fonction libre à côté si ça évite d’allonger `impl App` — même fichier que `handle_hotkey` aujourd’hui)
- Modifier : `src/app_update/fenetre.rs` (capture)
- Modifier : `src/ui_parametres/raccourcis.rs` (8 lignes)
- Modifier : `src/i18n/mod.rs` + `fr.rs` `en.rs` `es.rs` `pt.rs` `hi.rs` `zh.rs`
- Modifier : `docs/UI.md` § Raccourcis + puits (plus « pas de raccourci global »)
- Relire sans modifier : `src/app_media/actions.rs` (`basculer_*_ecran`), `src/app_update/tray.rs` (`dispatcher_raccourcis` délègue déjà)

### Tests

- Hit-test : point dans M0 ; dans M1 (bi-écran) ; dans le trou entre deux rects → `None` ; sur le bord droit exclus (`x == right`) → pas cet écran.
- Migration JSON 6 champs → `favorite` / `ban` = défauts, `next` conservé.
- `hotkeys_defaut_parsent` accepte F et X.
- `aucune_traduction_vide` reste vert (`ActionFavori` dans `ALL` + 6 fichiers).

Pas de test COM `GetCursorPos` en CI.

## Hors périmètre

- Refactor `impl App` (fiche [`BACKLOG-APP-METHODES-DOMAINES.md`](../BACKLOG-APP-METHODES-DOMAINES.md)).
- Flash ~1 s après favori ([`BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md`](../BACKLOG-ROTATION-FLASH-APRES-BAN-FAV.md)).
- Alignement / séparateurs bande statut.
- Changer les 6 combos existants.

## Critères d’acceptation

- [ ] Win+Maj+A / X (ou combos perso) favorisent / bannissent **l’écran sous le curseur**, fenêtre masquée comprise.
- [ ] Second appui inverse (toggle).
- [ ] Curseur hors écran utilisable : rien, fenêtre pas ramenée.
- [ ] Paramètres → Raccourcis : 8 lignes, conflit signalé comme aujourd’hui.
- [ ] Config ancienne sans les champs : F et X posés, autres combos conservés.
- [ ] Suivant / précédent / revue / pause / tray par écran : sans régression.
- [ ] Recette sur `target\release\vitral.exe` recompilé du HEAD du chantier.

## Relance

Branche `feat/raccourcis-fav-ban` depuis `main`. TDD hit-test dans `wallpaper.rs`. Ne pas toucher `basculer_*_ecran` ni le timer.
