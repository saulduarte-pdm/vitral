# Tray plat et rangée d’actions par écran — plan d’implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Menu tray réduit aux actions globales ; ☆, ⊘, −10, −1, +1, +10 sur la ligne écran de la fenêtre (compact = étendu).

**Architecture:** Chirurgical. Une fonction pure `etats_ligne_ecran` pilote l’activation des six boutons. On étend `src/ui_bas/prolonger.rs` (déjà partagé compact/étendu). On retire de `src/tray/` la construction dynamique par écran, `Show`, `ReviewCurrent`, et les `TrayAction` associées. Pas de nouveau widget, pas de HMENU en colonnes, pas de popup.

**Tech Stack:** Rust, egui, tray-icon/muda, `cargo test`.

**Spec :** `docs/archive/superpowers/specs/2026-08-23-tray-ligne-ecran-design.md`

**Contraintes :** commentaires et commits en français ; `cargo test` vert avant chaque commit ; pas d’emoji dans le code.

---

## Fichiers

| Fichier | Rôle |
| --- | --- |
| `src/ui_bas/prolonger.rs` | Fonction pure + tests + rangée UI |
| `src/i18n/mod.rs` + `fr.rs` `en.rs` `pt.rs` `es.rs` `hi.rs` `zh.rs` | `LabelMoins10m` |
| `src/tray/construction.rs` | Menu racine fixe |
| `src/tray/mod.rs` | `Tray` et `TrayAction` allégés |
| `src/tray/menus.rs` | Plus de `rebuild_items_ecrans` |
| `src/tray/etat.rs` | Plus de setters par écran ; `set_lang` sans review/show |
| `src/tray/evenements.rs` | Dispatch sans Seek/Ban/Hist/Favori/Show/Review |
| `src/app_update/tray.rs` | Idem + plus de sync ban/hist/favoris/écrans pour le menu |
| `src/tray/specs_ecrans.rs` | Supprimé (helpers tray seek/ban/favoris) |
| `src/tray/specs_historique.rs` | Supprimé (helpers tray historique) |
| `src/app_media/decisions.rs` | Types ban/favori/hist locaux ; plus de `crate::tray::Etat*` |

Noms de fichiers tray : le disque a `construction.rs`, `menus.rs`, `etat.rs`, `evenements.rs`, `specs_ecrans.rs`, `specs_historique.rs` (casse Windows). Ouvrir ceux que `git ls-files src/tray` liste.

---

### Tâche 1 : États de la rangée (TDD)

**Fichiers :**
- Modifier : `src/ui_bas/prolonger.rs`

- [ ] **Étape 1 : Tests qui échouent**

Ajouter en bas de `src/ui_bas/prolonger.rs` :

```rust
/// Activation des six actions de la rangée écran (favori, ban, quatre seeks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EtatsLigneEcran {
    pub favori: bool,
    pub ban: bool,
    pub moins10: bool,
    pub moins1: bool,
    pub plus1: bool,
    pub plus10: bool,
}

pub(crate) fn etats_ligne_ecran(
    a_un_fond: bool,
    video: Option<(u64, Option<u64>)>,
) -> EtatsLigneEcran {
    todo!()
}

#[cfg(test)]
mod etats_ligne_ecran_tests {
    use super::etats_ligne_ecran;

    #[test]
    fn sans_fond_tout_inactif() {
        let e = etats_ligne_ecran(false, None);
        assert!(!e.favori && !e.ban && !e.moins10 && !e.moins1 && !e.plus1 && !e.plus10);
    }

    #[test]
    fn image_favori_ban_actifs_seeks_inactifs() {
        let e = etats_ligne_ecran(true, None);
        assert!(e.favori && e.ban);
        assert!(!e.moins10 && !e.moins1 && !e.plus1 && !e.plus10);
    }

    #[test]
    fn video_en_cours_seeks_selon_bornes() {
        let debut = etats_ligne_ecran(true, Some((0, Some(3600))));
        assert!(debut.favori && debut.ban);
        assert!(!debut.moins1 && !debut.moins10);
        assert!(debut.plus1 && debut.plus10);

        let milieu = etats_ligne_ecran(true, Some((1200, Some(3600))));
        assert!(milieu.moins1 && milieu.moins10 && milieu.plus1 && milieu.plus10);

        let fin = etats_ligne_ecran(true, Some((3590, Some(3600))));
        assert!(fin.moins1 && fin.moins10);
        assert!(!fin.plus1 && !fin.plus10);
    }
}
```

- [ ] **Étape 2 : Lancer les tests, constater l’échec**

```
cargo test etats_ligne_ecran --quiet
```

Attendu : échec (`todo!` ou fonction absente).

- [ ] **Étape 3 : Implémentation minimale**

Remplacer `todo!()` :

```rust
pub(crate) fn etats_ligne_ecran(
    a_un_fond: bool,
    video: Option<(u64, Option<u64>)>,
) -> EtatsLigneEcran {
    if !a_un_fond {
        return EtatsLigneEcran {
            favori: false,
            ban: false,
            moins10: false,
            moins1: false,
            plus1: false,
            plus10: false,
        };
    }
    let (moins10, moins1, plus1, plus10) = match video {
        None => (false, false, false, false),
        Some((pos, duree)) => (
            crate::video::recul_possible(pos),
            crate::video::recul_possible(pos),
            crate::video::seek_possible(pos, 60, duree),
            crate::video::seek_possible(pos, 600, duree),
        ),
    };
    EtatsLigneEcran {
        favori: true,
        ban: true,
        moins10,
        moins1,
        plus1,
        plus10,
    }
}
```

`−10` : même recul que `−1` (`recul_possible` : `pos > 0`). `+10` : `seek_possible(..., 600, ...)`.

- [ ] **Étape 4 : Tests verts**

```
cargo test etats_ligne_ecran --quiet
```

Attendu : 3 tests OK.

- [ ] **Étape 5 : Commit**

```
git add src/ui_bas/prolonger.rs
git commit -m "test(ui): etats d'activation de la rangee ecran"
```

---

### Tâche 2 : i18n `LabelMoins10m`

**Fichiers :**
- Modifier : `src/i18n/mod.rs`, `src/i18n/fr.rs`, `en.rs`, `pt.rs`, `es.rs`, `hi.rs`, `zh.rs`

- [ ] **Étape 1 : Variante + `ALL`**

Dans `src/i18n/mod.rs`, juste après `LabelMoins1m` :

```rust
    LabelMoins10m,
```

Dans `TrKey::ALL`, après `TrKey::LabelMoins1m` :

```rust
        TrKey::LabelMoins10m,
```

- [ ] **Étape 2 : Six fichiers de langue**

Même emplacement (après `LabelMoins1m`) :

| Fichier | Chaîne |
| --- | --- |
| `fr.rs` | `"-10 m"` |
| `en.rs` | `"-10 m"` |
| `pt.rs` | `"-10 m"` |
| `es.rs` | `"-10 m"` |
| `hi.rs` | `"-10 मि"` |
| `zh.rs` | `"-10 分"` |

Le match de `tr()` est exhaustif : le compilateur force les six fichiers.

- [ ] **Étape 3 : Tests i18n**

```
cargo test aucune_traduction_vide --quiet
```

Attendu : OK. Si `ALL` oublié, `cles_all_couvrent_lexhaustif` échoue.

- [ ] **Étape 4 : Commit**

```
git add src/i18n
git commit -m "i18n: libelle seek -10 min"
```

---

### Tâche 3 : Rangée dans `prolonger.rs`

**Fichiers :**
- Modifier : `src/ui_bas/prolonger.rs`

La carte utilise un layout RTL : le **premier** widget ajouté est à **droite**. Ordre visuel voulu (G→D) : durée, ☆, ⊘, −10, −1, +1, +10. Ordre d’ajout : `+10`, `+1`, `−1`, `−10`, ⊘, ☆, durée.

- [ ] **Étape 1 : Triple seek → quadruplet + flags**

Remplacer le calcul `seek_ok: Vec<(bool, bool, bool)>` par, dans la même boucle `ecrans_actifs` :

```rust
let courants = &app.media.current_batch;
let etats: Vec<EtatsLigneEcran> = ecrans_actifs
    .iter()
    .map(|&i| {
        let fond = courants.get(i).filter(|p| !p.as_os_str().is_empty());
        let a_un_fond = fond.is_some();
        let video = app
            .media
            .videos
            .iter()
            .find(|v| v.screen == i)
            .map(|v| (v.position_secs(), v.duration_secs()));
        etats_ligne_ecran(a_un_fond, video)
    })
    .collect();
```

Adapter le `get(j)` plus bas : plus de `(okrecul, ok1, ok10)` mais `let e = etats.get(j).copied().unwrap_or(etats_ligne_ecran(false, None));`

- [ ] **Étape 2 : Boutons**

Dans le closure RTL, **avant** la durée, après les trois seeks existants, insérer `−10` puis ⊘ puis ☆. Les seeks existants restent, plus `−10` :

```rust
ui.add_enabled_ui(e.plus10, |ui| {
    if small_button_utility(ui, tr(app.interface.lang, TrKey::LabelPlus10m)).clicked() {
        app.seek_video_on(i, 600);
    }
});
ui.add_enabled_ui(e.plus1, |ui| {
    if small_button_utility(ui, tr(app.interface.lang, TrKey::LabelPlus1m)).clicked() {
        app.seek_video_on(i, 60);
    }
});
ui.add_enabled_ui(e.moins1, |ui| {
    if small_button_utility(ui, tr(app.interface.lang, TrKey::LabelMoins1m)).clicked() {
        app.seek_video_on(i, -60);
    }
});
ui.add_enabled_ui(e.moins10, |ui| {
    if small_button_utility(ui, tr(app.interface.lang, TrKey::LabelMoins10m)).clicked() {
        app.seek_video_on(i, -600);
    }
});
```

Puis icônes (Lucide déjà chargé via `ds::icons`). `Icon::Star` / `Icon::Ban` comme `Icon::Monitor` dans ce fichier. Bouton small icône seule + tooltip :

```rust
let deja_favori = courants
    .get(i)
    .is_some_and(|p| crate::favoris::est_favori(&app.state.favoris, p));
let deja_banni = courants
    .get(i)
    .is_some_and(|p| app.config.banned.contains(p));
let tip_fav = if deja_favori {
    tr(app.interface.lang, TrKey::TrayActionFavoriRetirer)
} else {
    tr(app.interface.lang, TrKey::TrayActionFavoriAjouter)
};
let tip_ban = if deja_banni {
    tr(app.interface.lang, TrKey::BtnDebannir)
} else {
    tr(app.interface.lang, TrKey::BtnBannir)
};
let glyphe_fav = if deja_favori {
    char::from(Icon::Star)
} else {
    char::from(Icon::StarOff)
};
ui.add_enabled_ui(e.ban, |ui| {
    if ui
        .add(egui::Button::new(glyphe_ban).small())
        .on_hover_text(tip_ban)
        .clicked()
    {
        app.basculer_ban_ecran(i);
    }
});
ui.add_enabled_ui(e.favori, |ui| {
    if ui
        .add(egui::Button::new(glyphe_fav).small())
        .on_hover_text(tip_fav)
        .clicked()
    {
        app.basculer_favori_ecran(i);
    }
});
```

Définir `glyphe_ban = char::from(Icon::Ban)` au-dessus. Si `Icon::StarOff` n’existe pas dans la version Lucide du projet, compiler et remplacer par `Icon::Star` avec `RichText::color(ACCENT)` quand `deja_favori`.

Noms de champs config : vérifier `app.config.favorites` vs `app.config.favoris` (grep `struct Config`). Handlers : `basculer_favori_ecran` / `basculer_ban_ecran` déjà sur `App`.

- [ ] **Étape 3 : Tests**

```
cargo test etats_ligne_ecran --quiet
cargo test --quiet
```

Attendu : suite verte. Compilateur : `Icon::StarOff` / champs config.

- [ ] **Étape 4 : Commit**

```
git add src/ui_bas/prolonger.rs
git commit -m "feat(ui): favori, ban et seek -10 sur la ligne ecran"
```

---

### Tâche 4 : Menu tray racine fixe

**Fichiers :**
- Modifier : `src/tray/construction.rs`, `src/tray/mod.rs`

Ordre spec : Vitral, sep, StartStop, Next, Previous, Pause, sep, Profils, sep, Blackout, Quit. **Pas** de Show, Review, seek, ban, hist, favori.

- [ ] **Étape 1 : `Tray::new`**

Dans `construction.rs`, supprimer la création des vecteurs seek/ban/hist/favoris et des items `review` / `show`. Après `pause` :

```rust
menu.append(&[
    &entete as &dyn muda::IsMenuItem,
    &PredefinedMenuItem::separator(),
    &startstop,
    &next,
    &previous,
    &pause,
    &PredefinedMenuItem::separator(),
    &profils_submenu,
    &PredefinedMenuItem::separator(),
    &blackout,
    &quit,
])
.ok()?;
```

Adapter aux types réels du fichier (`IconMenuItem` vs `MenuItem`, `append` vs `append_items`). Le sous-menu Profils reste construit comme aujourd’hui (vide puis `set_profils`).

Retirer `review_id` / `show_id` des copies d’id.

- [ ] **Étape 2 : Struct `Tray`**

Dans `src/tray/mod.rs` :

- `TrayAction` : garder `StartStop`, `Next`, `Previous`, `Pause`, `Blackout`, `Quit`, `Profil { cible }`. Supprimer `Seek`, `ToggleBan`, `Historique`, `Favori`, `ReviewCurrent`, `Show`.
- `Tray` : supprimer champs `review_item`, `show_item`, `review_id`, `show_id`, tous les `seek_*`, `ban_*`, `hist_*`, `favoris_*`, `SEEK_INSERT_POS`.
- Garder `profils_submenu`, `profil_children`, `profil_ids`.
- Entête : `entete_id` continue d’ouvrir la fenêtre (même rôle que l’ancien Show).

Mettre à jour le `Tray { ... }` final dans `construction.rs` pour qu’il compile.

- [ ] **Étape 3 : Compiler**

```
cargo test --no-run
```

Attendu : erreurs aux sites encore branchés sur les champs/actions retirés → tâche 5.

Ne pas committer si ça ne compile pas : enchaîner la tâche 5 dans le même commit si besoin, **ou** compiler après 5. Préférer **un commit « tray : menu racine plat »** une fois 4+5 verts.

---

### Tâche 5 : Dispatch, setters, sync App

**Fichiers :**
- Modifier : `src/tray/evenements.rs`, `src/tray/etat.rs`, `src/tray/menus.rs`, `src/app_update/tray.rs`

- [ ] **Étape 1 : `evenements.rs`**

Dans le `match` d’ids, supprimer les branches seek/ban/hist/favori/review/show. Garder entête → ouvrir fenêtre (`Show` disparaît : l’entête doit produire une action d’affichage).

Ajouter une variante `TrayAction::Show` **ou** réutiliser un nom `OuvrirFenetre` **uniquement** pour l’entête. La spec dit : pas d’item « Ouvrir la fenêtre », l’entête ouvre. Donc : **garder** `TrayAction::Show` comme action interne de l’entête, sans item dédié. Documenter en commentaire sur l’enum.

Si la tâche 4 a déjà supprimé `Show`, remettre **seulement** `Show` pour l’entête (pas d’item menu).

- [ ] **Étape 2 : `etat.rs`**

- `set_lang` : retexter startstop, next, previous, pause, blackout, quit, sous-menu Profils. Ne plus toucher review/show. Ne plus forcer `rebuild_items_ecrans`.
- Supprimer `set_ecrans_actifs` **ou** le vider (no-op) si trop d’appels ; préférer supprimer et retirer les appels.
- Supprimer `set_ban_etats`, `set_favoris_etats`.

- [ ] **Étape 3 : `menus.rs`**

Supprimer `rebuild_items_ecrans` et `construire_entree_historique`. **Garder** `set_profils` / construction des check items profils.

- [ ] **Étape 4 : `app_update/tray.rs`**

- Dispatch : supprimer `Seek`, `ToggleBan`, `Historique`, `Favori`. `ReviewCurrent` : supprimer. `Show` : uniquement si produit par l’entête.
- Sync : supprimer les blocs `set_ecrans_actifs`, `set_ban_etats`, `set_historique`, `set_favoris_etats`. Garder `set_profils`, `set_lang`, icône/tooltip.

- [ ] **Étape 5 : Tests + commit**

```
cargo test --quiet
```

Corriger tout `TrayAction::` restant (grep).

```
git add src/tray src/app_update/tray.rs
git commit -m "feat(tray): menu global sans actions par ecran"
```

---

### Tâche 6 : Dead code specs tray + `decisions.rs`

**Fichiers :**
- Supprimer : `src/tray/specs_ecrans.rs`, `src/tray/specs_historique.rs` (si plus aucun usage)
- Modifier : `src/tray/mod.rs` (`mod` / `pub use`)
- Modifier : `src/app_media/decisions.rs`

- [ ] **Étape 1 : Grep**

```
rg "seek_specs|ban_specs|favoris_specs|historique_specs|EtatBanEcran|EtatFavoriEcran|EntreeHistorique" src
```

- [ ] **Étape 2 : Types encore utilisés par `decisions.rs`**

Si `etats_ban_ecrans` / `etats_favoris_ecrans` / `etats_historique` ne sont plus appelés hors tests :

- Déplacer `EtatBanEcran` et `EtatFavoriEcran` dans `decisions.rs` (à côté des tests qui les figent), **ou**
- Supprimer fonctions + tests devenus morts.

`decider_action_ban` / `effet_ban_tray` restent (toujours utilisés par `basculer_ban_ecran`).

Ne pas casser les tests de `decisions.rs` qui valent pour le clic ⊘ de la fenêtre.

- [ ] **Étape 3 : `mod.rs` tray**

Retirer `mod specs_ecrans`, `mod specs_historique` et les `pub use` associés. Plus d’`use seek_specs`.

- [ ] **Étape 4 : Tests**

```
cargo test --quiet
cargo clippy --all-targets -- -D warnings
```

Attendu : vert. Warnings dead_code sur champs tray restants → les retirer.

- [ ] **Étape 5 : Commit**

```
git add -u src/tray src/app_media/decisions.rs
git commit -m "refactor(tray): retirer specs seek/ban/favori/historique"
```

---

### Tâche 7 : Filet final

- [ ] **Étape 1 : Grep de sécurité**

```
rg "TrayAction::Seek|rebuild_items_ecrans|TrayOuvrirFenetre|BtnRevoirEnCours" src
```

`BtnRevoirEnCours` peut rester (bouton fenêtre). `TrayOuvrirFenetre` ne doit plus être posé dans le menu ; la clé i18n peut rester dans `ALL` (inoffensive).

- [ ] **Étape 2 : Suite complète**

```
cargo test --quiet
```

- [ ] **Étape 3 : Commit vide interdit ; s’il reste des rustfmt**

```
cargo fmt
git add -u
git commit -m "style: rustfmt apres tray plat"
```

seulement s’il y a un diff.

---

## Revue spec ↔ plan

| Exigence spec | Tâche |
| --- | --- |
| Tray sans action par écran, sans sous-menu Écrans, sans popup, sans HMENU colonnes | 4, 5 |
| Pas d’item Ouvrir ; entête Vitral ouvre | 4, 5 |
| Pas Revoir en cours dans le tray | 4, 5 |
| Suivant/précédent globaux, Profils, Écran noir | 4 |
| Rangée ☆ ⊘ −10 −1 +1 +10 compact=étendu | 1, 3 |
| Tooltips, étoile état, handlers existants | 3 |
| −10 nouveau, même bornes que recul / +10 | 1, 2, 3 |
| Historique seulement revue étendue | 3 (on n’y touche pas), 5 (retrait tray) |
| Tests specs tray retirés ; rangée testée en pur | 1, 6 |
| Chirurgical, pas de widget `ligne_ecran` | 1–3 dans `prolonger.rs` |

Pas de TBD. `TrayAction::Show` interne = entête uniquement, pas un item. `Icon::StarOff` a un repli documenté.
