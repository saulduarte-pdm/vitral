# Spec — Paramètres à onglets, capture directe des raccourcis, ancrage écran, vue étendue

**Date :** 2026-08-29
**Branche :** `rebuild/from-bd8b8dd`
**Point de départ :** `a3b4ac8` — `feat(ui): page Paramètres alignée maquette (design Claude 2)`
**Référence visuelle :** `Vitral UI redesign mockups/Vitral Console.dc.html`

## 0. Décisions prises

| Question | Décision |
|---|---|
| Organisation Dossiers / Favoris / Bannis | **Onglets dans la page Paramètres** : `Général · Dossiers · Favoris · Bannis · Raccourcis`. Chaque onglet occupe toute la hauteur sous la barre d'onglets. |
| Ordre d'exécution | **Lot 1 Raccourcis → Lot 2 Écrans → Lot 3 Onglets → Lot 4 Vue étendue.** Un commit par lot, chacun testable seul. |

---

## Lot 1 — Raccourcis globaux : capture directe

### Problème
Le flux actuel impose de cocher les modificateurs (Ctrl / Alt / Maj / Win) *avant* de cliquer
« Définir la touche ». La capture ne lit ensuite que le code de touche et recolle les
modificateurs cochés. C'est indirect et pénible.

### Cible
1. **Supprimer la ligne « Modificateurs : »** de la bande RACCOURCIS GLOBAUX.
2. « Définir la touche » capture la **combinaison réellement frappée** : `Ctrl+Alt+Maj+X`,
   `Ctrl+Z`, `Win+Maj+V`… Les modificateurs sont lus dans l'état du clavier **au moment de
   l'appui**, pas dans des cases.
3. **Supprimer le bouton « Réinitialiser les raccourcis ».** Si l'utilisateur lance une
   capture et n'enregistre rien (Échap, ou perte de focus), on **garde la combinaison en
   mémoire** — c'est la seule annulation nécessaire.
4. On conserve : le marquage **rouge « (déjà utilisé) »** sur les conflits, et le statut
   « appuyez… » pendant la capture.

### Points d'implémentation
- `src/app_update/fenetre.rs :: capture_touche` — lire `egui::Event::Key { key, pressed: true, modifiers, .. }`
  et construire le combo depuis `modifiers` (`ctrl`, `alt`, `shift`, `command`/`mac_cmd` → `super` sous Windows :
  vérifier que la touche Windows arrive bien dans `modifiers.command` avec le backend glow ; sinon
  suivre `Key::Meta` dans les events). **Fait à vérifier avant de coder.**
- **Ignorer les touches modificatrices seules** (Ctrl, Alt, Maj, Win) : sinon la capture se
  termine dès qu'on presse Ctrl. `egui_key_to_code` doit renvoyer `None` pour elles (vérifier).
- **Échap annule** la capture sans rien écrire (`capturing = None`, config inchangée).
- `src/hotkeys.rs :: build_combo_str` est conservé tel quel (ordre `super+shift+control+alt+code`).
- **Retirer** `capture_ctrl`, `capture_alt`, `capture_shift`, `capture_win` de
  `InterfaceState` (`src/app_interface.rs`) **et de ses deux constructeurs** :
  `src/main.rs` (~l.271) et `src/app_update/tests_support.rs` (~l.134).
- `src/ui_parametres/raccourcis.rs` : retirer la ligne des modificateurs et le bouton de
  réinitialisation ; garder les colonnes à largeur mesurée et le bouton ancré à droite.
  `Hotkeys::default()` n'est alors plus appelé depuis l'UI — vérifier qu'il reste utilisé
  par la migration de config (sinon `#[allow(dead_code)]` documenté).

### Tests attendus
- Combo construit depuis des modificateurs réels (table de cas : aucun / Ctrl / Ctrl+Alt / Win+Maj).
- Une touche modificatrice seule ne termine pas la capture.
- Échap laisse la config inchangée.

---

## Lot 2 — Ancrage de la fenêtre sur un écran

### Cible
Une option qui **fige la fenêtre** (compacte, étendue **et** Paramètres) sur l'écran 1 ou
l'écran 2. **L'icône de notification ne bouge pas** : elle reste où Windows la place.

### Emplacement UI
Dans la bande **ÉCRANS**, en **deuxième colonne** (la première garde « Utiliser l'écran N ») :
« Fixer la fenêtre sur l'écran 1 / 2 ». Choix **exclusif**, avec un état « aucun » par défaut
qui rend le comportement actuel (ancrage au tray).

### Points d'implémentation
- `src/config.rs` : `pub ecran_fenetre: Option<usize>` avec `#[serde(default)]`.
  Ajouter les tests de migration (absent → `None`) et le round-trip, comme pour les autres champs.
- Placement : `src/app_update/mise_en_page.rs` et `src/window.rs`. Le code existant gère
  l'ancrage au tray (`wants_tray_anchor`, `tray_anchor_frames`, `ancrage_atteint`), le clamp
  dans la zone de travail et le repli sur le coin bas-droit mémorisé (`clamp_anchor_br`).
  **Ne pas casser ces trois mécanismes** : quand `ecran_fenetre` est défini, la fenêtre est
  clampée dans la zone de travail **de cet écran** au lieu de celle du point courant.
  `work_area_rect_pour_point` existe déjà — il faut son équivalent « pour l'écran N ».
- i18n : nouvelles clés dans les **6 langues** (`fr`, `en`, `pt`, `es`, `hi`, `zh`).

---

## Lot 3 — Paramètres à onglets

### Cible
Barre d'onglets en haut de la page Paramètres, sous le bouton Retour :

`Général · Dossiers · Favoris · Bannis · Raccourcis`

- **Général** : THÈME (+ éditeur de couleurs), PROFIL, SYSTÈME, ÉCRANS.
- **Dossiers** : la gestion des dossiers *déplacée depuis la vue étendue* (voir lot 4) —
  Ajouter, Rafraîchir, Filtrer, Tout supprimer, la liste avec compteurs et Retirer.
- **Favoris** : la liste complète, **pleine hauteur**.
- **Bannis** : la liste complète, **pleine hauteur**.
- **Raccourcis** : la bande raccourcis issue du lot 1.

### Points d'implémentation
- État non persisté dans `InterfaceState` : `onglet_parametres: OngletParametres`
  (enum, `Default = General`). Ajouter aux **deux** constructeurs.
- Réutiliser `regie::piste_segmentee` + `regie::puce` pour la barre d'onglets : même
  gabarit que la bande THÈME (hauteur `PISTE_H`, puces à largeur répartie).
- Les listes pleine hauteur reprennent le motif de `hauteur_liste_bannis` : hauteur restante
  avec un plancher, jamais `available_height` brut dans un ScrollArea imbriqué.
- `src/ui_parametres/mod.rs` doit rester sous 800 lignes : chaque onglet dans son module
  (`dossiers.rs` nouveau ; `favoris.rs`, `raccourcis.rs`, `theme.rs`, `systeme.rs`, `profils.rs` existants).

---

## Lot 4 — Vue étendue : la télécommande et l'historique

### Cible
La vue étendue ne sert plus qu'à **regarder passer la session et agir dessus** :

1. Bande **statut** (profil · N dossiers · vues · épuisés) — inchangée.
2. Bande **HISTORIQUE** (onglets Tout / ★ Favoris / ⊘ Bannis / VID / IMG) — inchangée.
3. **Table d'historique en PLEINE HAUTEUR** — tout l'espace libéré lui revient.
4. **Pied télécommande** (transport, puits M1/M2, Réinitialiser le cycle, Quitter) — inchangé.

**Ce qui disparaît de la vue étendue :** toute la gestion des dossiers
(`App::ui_gestion_dossiers` — Ajouter, Rafraîchir, Filtrer, Tout supprimer, la liste),
qui part dans l'onglet **Dossiers** des Paramètres (lot 3).

### Points d'implémentation
- `src/ui_bas/etendu.rs :: poser_central` — retirer l'appel `app.ui_gestion_dossiers(ui)`.
- `src/ui_central.rs :: ui_gestion_dossiers` — devient l'onglet Dossiers ; adapter la
  densité (le mockup montre une liste dense, chemin + compteur + Retirer).
- `hauteur_corps_table` (`src/historique_session.rs`) reçoit alors plus de place : vérifier
  que le calcul `work_h - title_bar_h + bordure - bottom_used_h - above_scroll` reste juste.

---

## Contraintes permanentes

- **CI :** `cargo fmt` · `cargo clippy --all-targets -- -D warnings` (0 warning) · `cargo test` · `cargo build --release`.
- **Aucun fichier de production > 800 lignes.**
- **Palette :** les 7 jetons de `ds/palette.rs` sont la seule source de couleur ;
  l'oxyde reste réservé au transport « en lecture / armé » et à l'encre saumon des actions destructrices.
- **i18n :** toute nouvelle chaîne dans les 6 langues, avec les tests d'unicité existants.
- **CRLF :** le worktree est en CRLF, l'index en LF, sans `core.autocrlf` local.
  Committer avec `git -c core.autocrlf=true`, jamais `git add` nu depuis un shell Linux.

## Pièges egui déjà payés — ne pas les réintroduire

1. **`add_sized` centre** son widget dans la cellule. Pour caler à gauche ou à droite,
   `allocate_ui_with_layout` avec le `Layout` voulu.
2. **Un `allocate_ui` à largeur imposée dans un parent `right_to_left`** décale le curseur du
   parent : les widgets voisins se chevauchent. `bouton_action` s'ajoute donc directement.
3. **`wrap_mode = Extend` rend la largeur du conteneur infinie.** Combiné à un sous-layout
   `right_to_left` ou à `ui.available_width()`, la page déborde de la fenêtre.
4. **La hauteur d'un `egui::Button`** vaut `max(min_size.y, texte + 2 × button_padding.y)` :
   elle dépend du texte et du thème. Pour une hauteur garantie, peindre à la main
   (`regie::puce`, `regie::bouton_action_temoin`).
5. **`Label::truncate()`** provoque une boucle de repaint permanente : utiliser
   `widgets::elide_start_px` / `label_elide_px`.
6. Le **stroke d'un `Frame`** est peint sur le rectangle : il n'agrandit pas la boîte.
