# P1 — Refonte de la liste des dossiers

Date : 2026-07-02.
Taille : moyen (src/config.rs, src/main.rs).

## Contexte

La liste des dossiers est actuellement affichee dans une `ScrollArea::vertical()`
avec `max_height(140.0)`, ce qui la coince a une hauteur fixe petite. Tout ce qui
suit (controles de rotation, intervalle, revue, raccourcis, demarrage auto, theme,
statut) est empilement sequentiel dans le `CentralPanel`. La liste ne profite pas
de la hauteur disponible quand la fenetre est agrandie.

Deux fonctionnalites manquent aussi : le tri de la liste (par ordre d'ajout, par
nom, par avancement) et un filtre textuel rapide par sous-chaine sur le chemin.

## Decisions de design

### a) Restructuration du layout egui

Regle egui critique : les panels supplementaires (TopBottomPanel, SidePanel) doivent
etre declares AVANT le CentralPanel dans chaque frame. Violer cette regle produit un
panic au runtime.

Nouveau layout :

- `egui::TopBottomPanel::bottom("panneau_bas")` declare EN PREMIER dans `update` :
  il recoit tous les widgets qui se trouvent actuellement apres la liste des dossiers
  dans le CentralPanel, dans cet ordre :
    - separateur
    - intervalle (s) + champ texte
    - espace + bouton Demarrer/Arreter
    - espace + boutons "Revoir en cours" / "Revoir precedentes"
    - panneau de revue conditionnel (if let Some(kind) = self.review { ... })
    - separateur + CollapsingHeader "Raccourcis"
    - separateur + case "Lancer au demarrage de Windows"
    - selecteur de theme (Clair / Sombre / Auto)
    - separateur + label statut

- `egui::CentralPanel::default()` declare APRES le panneau bas, il conserve :
    - heading "Wallpaper Rotator" + separateur
    - ligne horizontale : bouton "Ajouter un dossier" + bouton "Rafraichir les
      dossiers"
    - bouton "Tout reinitialiser le cycle"
    - case "Inclure les sous-dossiers"
    - ligne de synthese (voir point e ci-dessous)
    - ligne de controles : ComboBox de tri + TextEdit filtre + bouton effacer filtre
    - `egui::ScrollArea::vertical().auto_shrink([false, false])` sans `max_height` :
      la liste des dossiers occupe toute la hauteur restante du CentralPanel.

La suppression du `max_height(140.0)` est la cle : `auto_shrink([false, false])`
permet a la ScrollArea de s'etirer pour remplir l'espace disponible.

### b) Tri — nouvel enum FolderSort dans src/config.rs

```rust
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FolderSort {
    #[default]
    Ajout,
    Nom,
    Avancement,
}
```

Champ ajoute a `Config` :

```rust
#[serde(default)]
pub folder_sort: FolderSort,
```

Semantique du tri (voir point c) :
- `Ajout` : ordre original de `config.folders` (aucun tri, identite).
- `Nom` : tri insensible a la casse sur le chemin complet (`to_lowercase()`).
- `Avancement` : ratio `vues / total` decroissant ; dossiers avec `total == 0`
  en dernier (tri stable : deux dossiers au meme ratio gardent leur ordre d'ajout).
  Les dossiers epuises (`vues >= total > 0`) arrivent naturellement en tete (ratio 1).

Persistance : `self.persist()` appele a chaque changement du ComboBox.

Migration : `#[serde(default)]` garantit que tout JSON existant sans le champ
`folder_sort` charge `FolderSort::Ajout` (test de migration requis, voir point b
du prompt).

### c) Fonction pure ordre_dossiers

```rust
pub struct FolderInfo {
    pub chemin: String,
    pub vues: usize,
    pub total: usize,
}

pub fn ordre_dossiers(infos: &[FolderInfo], tri: FolderSort, filtre: &str) -> Vec<usize>
```

La fonction renvoie les INDICES ORIGINAUX dans `infos` (= indices dans
`config.folders` et dans `folder_images`). Elle ne reordonne jamais `config.folders`
ni `folder_images`.

Semantique du filtre : sous-chaine insensible a la casse sur `chemin`. Filtre vide
= tout passe.

La suppression (bouton croix) et le bouton "Recommencer" indexent toujours
`config.folders` et `folder_images` avec l'indice original renvoye par la fonction,
pas la position dans la liste affichee.

### d) Filtre

Champ `filter_input: String` dans `App`, non persiste (reinitialie a `""` au
demarrage). Dans l'UI : `egui::TextEdit::singleline(&mut self.filter_input)` sur
une ligne avec un label "Filtrer :" et un petit bouton "x" (libelle : "Effacer")
qui remet `filter_input` a `""`.

### e) Ligne de synthese

Une seule ligne de texte au-dessus de la liste (calculee apres filtrage) :

- Sans filtre actif : `"N dossiers — E epuises — X/Y vues"`
- Avec filtre actif : `"N dossiers — E epuises — X/Y vues — affiches : M/N"`

Definitions :
- N = nombre total de dossiers dans `config.folders`
- E = nombre de dossiers avec `total > 0` et `vues >= total`
- X = somme des `vues` sur tous les dossiers
- Y = somme des `total` sur tous les dossiers
- M = nombre de dossiers affiches apres filtrage
- Le compteur E utilise la couleur `egui::Color32::from_rgb(180, 140, 0)` si E > 0,
  sinon couleur normale.

### f) Pieges egui (contraintes dures)

- NE JAMAIS utiliser `Label::truncate()` : provoque une boucle de repaint
  permanente (largeur du galley qui oscille, CPU a fond). Ce piege est deja
  documente dans le code existant (commentaires lignes 597-599 et 720-723 de
  src/main.rs). Utiliser a la place la fonction `elide_start` deja presente dans
  src/main.rs pour toutes les troncatures de chemin ou de libelle.

- La couleur `Color32::from_rgb(180, 140, 0)` du compteur "epuise" est a conserver
  telle quelle (coherence avec l'existant).

### g) UI du tri

`egui::ComboBox::from_label("Tri")` avec trois variantes :
- `FolderSort::Ajout` -> libelle "Ordre d'ajout"
- `FolderSort::Nom` -> libelle "Nom"
- `FolderSort::Avancement` -> libelle "Avancement"

---

## Prompt Sonnet autosuffisant — P1

```
Role : developpeur Rust/egui pour le projet iwallpaper.

Objectif de session : refonte de la liste des dossiers dans src/main.rs et
ajout de l'enum FolderSort dans src/config.rs, avec tri, filtre et ligne de
synthese. Restructuration du layout egui pour que la liste occupe toute la
hauteur disponible.

Verification du depot avant de commencer :
- Dossier de travail : <session>
- Verifier avec `git remote -v` que le remote pointe vers
  github.com/Sauldu/iwallpaper. Si ce n'est pas le cas, ARRETE et signale-le.
- Verifier avec `git status` qu'il n'y a pas de modifications non commitees
  qui pourraient entrer en conflit.

Fichiers a lire INTEGRALEMENT avant de coder :
- src/config.rs (structure Config, pattern serde default, tests de migration)
- src/main.rs (struct App lignes 60-115, methode App::new lignes 120-172,
  methode App::refresh lignes 226-260, methode update / UI lignes 560-848)

Livrables numerotes :

1. Ajouter dans src/config.rs l'enum FolderSort et le champ dans Config.

   a) Juste avant la definition de `Config`, ajouter :

      #[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
      pub enum FolderSort {
          #[default]
          Ajout,
          Nom,
          Avancement,
      }

   b) Dans la struct `Config`, apres le champ `theme`, ajouter :

      #[serde(default)]
      pub folder_sort: FolderSort,

   c) Dans `impl Default for Config`, initialiser :
      folder_sort: FolderSort::Ajout,

   d) Ajouter deux tests de migration dans le module tests de src/config.rs,
      en suivant le pattern exact de `config_sans_theme_migre_vers_auto` :

      - `config_sans_folder_sort_migre_vers_ajout` : charge un JSON sans le
        champ `folder_sort` et verifie que `loaded.folder_sort == FolderSort::Ajout`.
      - `round_trip_preserve_folder_sort_nom` : cree une Config avec
        `folder_sort: FolderSort::Nom`, sauvegarde, recharge, verifie l'egalite.

2. Ajouter dans src/main.rs la struct FolderInfo et la fonction pure
   ordre_dossiers.

   a) Juste avant `impl App`, ajouter :

      pub struct FolderInfo {
          pub chemin: String,
          pub vues: usize,
          pub total: usize,
      }

      /// Renvoie les indices originaux de `infos` selon le tri et le filtre.
      /// Le filtre est une sous-chaine insensible a la casse sur le chemin complet.
      /// Un filtre vide laisse passer tous les dossiers.
      /// La fonction ne modifie jamais l'ordre de config.folders ni de folder_images.
      pub fn ordre_dossiers(infos: &[FolderInfo], tri: FolderSort, filtre: &str) -> Vec<usize> {
          let filtre_lower = filtre.to_lowercase();
          let mut indices: Vec<usize> = (0..infos.len())
              .filter(|&i| {
                  filtre_lower.is_empty()
                      || infos[i].chemin.to_lowercase().contains(&filtre_lower)
              })
              .collect();
          match tri {
              FolderSort::Ajout => {}
              FolderSort::Nom => {
                  indices.sort_by(|&a, &b| {
                      infos[a].chemin.to_lowercase().cmp(&infos[b].chemin.to_lowercase())
                  });
              }
              FolderSort::Avancement => {
                  indices.sort_by(|&a, &b| {
                      let ratio = |info: &FolderInfo| -> (bool, std::cmp::Reverse<u64>) {
                          if info.total == 0 {
                              // total nul : place en dernier (ratio negatif fictif)
                              return (true, std::cmp::Reverse(0));
                          }
                          // Ratio en millionieme pour eviter la division flottante
                          let r = info.vues as u64 * 1_000_000 / info.total as u64;
                          (false, std::cmp::Reverse(r))
                      };
                      ratio(&infos[a]).cmp(&ratio(&infos[b]))
                  });
              }
          }
          indices
      }

   b) Ajouter des tests unitaires pour `ordre_dossiers` dans le module tests
      existant de src/main.rs (ou creer un module `#[cfg(test)]` en bas de
      fichier si il n'en existe pas). Ecrire UN test par comportement :

      - `ordre_dossiers_ajout_preserve_ordre` : 3 dossiers, tri Ajout, filtre "",
        resultat [0, 1, 2].
      - `ordre_dossiers_nom_tri_insensible` : dossiers avec noms "Zebra", "apple",
        "Mango", tri Nom, filtre "", verifie l'ordre insensible a la casse.
      - `ordre_dossiers_avancement_decroissant` : dossiers avec ratios 2/4, 3/3,
        0/5 et total==0 ; verifie l'ordre : 3/3 (epuise) en tete, 2/4, 0/5,
        puis le total==0 en dernier.
      - `ordre_dossiers_filtre_sous_chaine` : 3 dossiers dont 2 contiennent "art"
        dans le chemin ; filtre "art" ; verifie que seuls leurs indices sont renvoyes.
      - `ordre_dossiers_filtre_vide_tout_passe` : filtre "" avec 3 dossiers ;
        verifie que 3 indices sont renvoyes.
      - `ordre_dossiers_indices_originaux_preservation` : apres un tri Nom, la
        suppression avec l'indice renvoye doit pointer vers le bon dossier dans
        un Vec de reference.

      Chaque test doit echouer (test rouge) si la fonction n'est pas encore
      implementee, et passer (vert) apres l'implementation.

3. Ajouter le champ filtre dans la struct App et initialiser dans App::new.

   Dans la struct App (lignes 55-115 de src/main.rs), apres le champ
   `capture_win: bool`, ajouter :

      /// Filtre textuel de la liste des dossiers (non persiste).
      filter_input: String,

   Dans `App::new` (dans le bloc `Self { ... }`), ajouter :
      filter_input: String::new(),

4. Restructurer le layout egui dans la methode `update` de src/main.rs.

   La methode `update` se trouve approximativement aux lignes 495-848.
   Actuellement elle contient un unique `egui::CentralPanel::default().show(...)`.

   ATTENTION regle egui : TopBottomPanel doit etre declare AVANT le CentralPanel
   dans chaque frame. Le non-respect de cette regle provoque un panic.

   Nouveau squelette de `update` apres les blocs de gestion viewport/capture
   existants (ne pas toucher a ces blocs) :

   a) Declarer le panneau bas EN PREMIER, avant le CentralPanel :

      egui::TopBottomPanel::bottom("panneau_bas").show(ctx, |ui| {
          // ... tout ce qui suit la liste des dossiers dans le CentralPanel actuel
      });

   Contenu du panneau bas (dans cet ordre, copie conforme de l'existant) :
   - separateur
   - horizontal : label "Intervalle (s) :" + text_edit_singleline(&mut self.interval_input)
     avec la logique lost_focus existante
   - add_space(6.0) + bouton Demarrer/Arreter avec la logique existante
   - add_space(4.0) + horizontal : boutons "Revoir en cours" / "Revoir precedentes"
   - panneau de revue conditionnel (if let Some(kind) = self.review { ... })
     exact de l'existant
   - separateur + CollapsingHeader "Raccourcis" avec tout son contenu existant
   - separateur + checkbox "Lancer au demarrage de Windows" avec logique existante
   - horizontal selecteur theme (Clair / Sombre / Auto) avec logique existante
   - separateur + label(&self.status)

   b) Declarer ensuite le CentralPanel :

      egui::CentralPanel::default().show(ctx, |ui| {
          ui.heading("Wallpaper Rotator");
          ui.separator();

          // Boutons d'action
          ui.horizontal(|ui| {
              if ui.button("Ajouter un dossier").clicked() { self.pick_folder(); }
              if ui.button("Rafraichir les dossiers").clicked() { self.refresh(); }
          });
          if ui.button("Tout reinitialiser le cycle").clicked() { /* logique existante */ }

          ui.add_space(4.0);
          // checkbox recursive (logique existante)

          // Ligne de synthese (voir livrable 5)

          // Controles tri + filtre sur une ligne horizontale
          ui.horizontal(|ui| {
              egui::ComboBox::from_label("Tri")
                  .selected_text(match self.config.folder_sort {
                      FolderSort::Ajout => "Ordre d'ajout",
                      FolderSort::Nom => "Nom",
                      FolderSort::Avancement => "Avancement",
                  })
                  .show_ui(ui, |ui| {
                      let mut changed = false;
                      changed |= ui.selectable_value(
                          &mut self.config.folder_sort, FolderSort::Ajout, "Ordre d'ajout"
                      ).clicked();
                      changed |= ui.selectable_value(
                          &mut self.config.folder_sort, FolderSort::Nom, "Nom"
                      ).clicked();
                      changed |= ui.selectable_value(
                          &mut self.config.folder_sort, FolderSort::Avancement, "Avancement"
                      ).clicked();
                      if changed { self.persist(); }
                  });
              ui.label("Filtrer :");
              ui.text_edit_singleline(&mut self.filter_input);
              if ui.small_button("Effacer").clicked() {
                  self.filter_input.clear();
              }
          });

          // ScrollArea sans max_height ni auto_shrink vertical
          egui::ScrollArea::vertical()
              .auto_shrink([false, false])
              .show(ui, |ui| {
                  // iteration sur ordre_dossiers(...) (voir livrable 5)
              });
      });

5. Implementer la ligne de synthese et l'iteration sur ordre_dossiers dans
   le CentralPanel.

   Avant la ScrollArea, calculer :
   - Construire un Vec<FolderInfo> a partir de config.folders et folder_images,
     avec vues et total calcules exactement comme dans le code existant
     (lignes 585-610 de src/main.rs) :
       let total = images.map(|v| v.len()).unwrap_or(0);
       let seen = images.map(|v| v.iter().filter(|p| self.seen.contains(*p)).count())
                        .unwrap_or(0);
   - Calculer N, E (total > 0 && vues >= total), X (somme vues), Y (somme total).
   - Appeler ordre_dossiers(&folder_infos, self.config.folder_sort, &self.filter_input).
   - M = nombre d'indices renvoyes.

   Ligne de synthese (avec ui.horizontal) :
   - Afficher "N dossiers — E epuises — X/Y vues" avec E en
     egui::Color32::from_rgb(180, 140, 0) si E > 0, sinon couleur normale.
   - Si !self.filter_input.is_empty(), ajouter " — affiches : M/N".

   Dans la ScrollArea, iterer sur les indices renvoyes par ordre_dossiers.
   Dans la boucle, utiliser l'indice ORIGINAL (valeur dans le Vec d'indices,
   pas la position dans ce Vec) pour acceder a config.folders[idx] et
   folder_images.get(idx). Les mutations `to_remove` et `reset_folder` stockent
   l'indice original (pas la position d'affichage).

   Conserver EXACTEMENT le code existant par dossier :
   - petit bouton de suppression existant (small_button avec le symbole croix
     actuel, a reprendre tel quel du code)
   - elide_start(&full, 40) avec on_hover_text (NE PAS utiliser Label::truncate)
   - compteur vues/total avec colored_label si epuise (Color32::from_rgb(180, 140, 0))
   - bouton "Recommencer" avec add_enabled(seen > 0)

Contraintes :
- Pas d'emoji dans le code ni dans la documentation.
- NE JAMAIS utiliser Label::truncate() (boucle de repaint permanente deja
  rencontree dans ce projet). Utiliser exclusivement la fonction elide_start
  existante dans src/main.rs pour toutes les troncatures.
- La couleur Color32::from_rgb(180, 140, 0) du compteur "epuise" doit etre
  conservee telle quelle (coherence avec l'existant).
- L'API publique de Config (tous les champs existants, Config::load, Config::save)
  reste inchangee ; seuls des ajouts sont autorises.
- Pour chaque comportement testable, ecrire le test avant le code (rouge) et
  verifier qu'il passe apres (vert).
- La suite `cargo test` doit etre completement verte a la fin.
- `cargo fmt --all --check` et `cargo clippy --all-targets -- -D warnings`
  doivent etre verts.
- Ne commiter rien.

Livrable final :
- Lister les fichiers modifies.
- Montrer la sortie complete de `cargo test` (tous les tests, en particulier
  les nouveaux).
- Confirmer `cargo fmt --all --check` et `cargo clippy --all-targets -- -D warnings`
  verts.
```
