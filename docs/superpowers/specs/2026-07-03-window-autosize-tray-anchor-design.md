# Design : auto-sizing fenetre + ancrage tray

Date : 2026-07-03
Statut : approuve

## Problemes resolus

1. Espace vide en bas de la fenetre quand peu de dossiers sont configures.
2. En mode plein ecran / fenetre agrandie, l'espace inutilise est enorme.
3. Quand la fenetre revient du tray, elle s'ouvre a sa derniere position
   arbitraire plutot qu'au-dessus de l'icone tray.

## Perimetre

Fichier unique : `src/main.rs`. Aucune API publique ne change. Aucun nouveau
fichier. Aucune dependance supplementaire (les crates `windows` et `egui` deja
presentes suffisent).

---

## Section 1 — ScrollArea et layout

### Etat actuel

```rust
egui::ScrollArea::vertical()
    .auto_shrink([false, false])
    .show(ui, |ui| { ... });
```

`auto_shrink([false, false])` force la ScrollArea a occuper toute la hauteur
restante du CentralPanel, meme si les dossiers tiennent en quelques lignes.

### Changement

```rust
const MAX_FOLDER_LIST_PX: f32 = 220.0;

egui::ScrollArea::vertical()
    .auto_shrink([false, true])
    .max_height(MAX_FOLDER_LIST_PX)
    .show(ui, |ui| { ... });
```

- `auto_shrink([false, true])` : la ScrollArea ne s'etire plus verticalement
  au-dela de son contenu.
- `.max_height(MAX_FOLDER_LIST_PX)` : plafond a ~8 lignes. En dessous, la
  liste prend exactement la hauteur de son contenu. Au-dessus, elle scrolle.

Le reste du CentralPanel (heading, boutons, synthese, tri+filtre) est inchange.

---

## Section 2 — Auto-sizing de la fenetre

A la fin de chaque `update()`, apres le rendu de tous les panels, on envoie
`InnerSize` uniquement quand la taille calculee differe de la derniere taille
envoyee. Cela preserve la possibilite pour l'utilisateur de redimensionner
manuellement : la fenetre ne se remet pas a la taille du contenu tant que
celui-ci n'a pas change.

```rust
const MIN_WIDTH: f32  = 520.0;
const MIN_HEIGHT: f32 = 260.0;
const TRAY_MARGIN: f32 = 8.0;

// Hauteur max = zone de travail (barre des taches exclue).
let work  = work_area_rect(); // Section 3
let max_h = (work.bottom - work.top) as f32;
let used  = ctx.used_size();
let w = used.x.max(MIN_WIDTH);
let h = used.y.clamp(MIN_HEIGHT, max_h);
let desired = egui::vec2(w, h);
if !self.hidden && Some(desired) != self.last_auto_size {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(desired));
    self.last_auto_size = Some(desired);
}
```

Nouveau champ dans `App` : `last_auto_size: Option<egui::Vec2>` (initialise a `None`).

Regles :
- Largeur : fixe a `MIN_WIDTH` (ne change pas).
- Hauteur min : `MIN_HEIGHT = 260.0` (fenetre jamais trop petite, meme sans dossier).
- Hauteur max : hauteur de `work_area_rect()` (SPI_GETWORKAREA, Section 3).
- `InnerSize` envoye seulement quand la taille voulue change : l'utilisateur
  peut redimensionner manuellement sans que la fenetre lui resiste.
- Initialisation : `with_inner_size([520.0, 260.0])` dans `main` (taille minimale
  au lieu de 640px).

---

## Section 3 — Ancrage au-dessus de l'icone tray

### `show_from_tray` : nouvelle logique de position

```rust
fn show_from_tray(&mut self, ctx: &egui::Context) {
    let pos = tray_anchor_pos(ctx);
    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    self.hidden = false;
}
```

### Fonction `tray_anchor_pos`

```rust
fn tray_anchor_pos(ctx: &egui::Context) -> egui::Pos2 {
    let work = work_area_rect(); // RECT Windows via SPI_GETWORKAREA
    let win_size = ctx
        .input(|i| i.viewport().inner_size)
        .unwrap_or(egui::vec2(MIN_WIDTH, MIN_HEIGHT));
    egui::pos2(
        work.right  as f32 - win_size.x - TRAY_MARGIN,
        work.bottom as f32 - win_size.y - TRAY_MARGIN,
    )
}
```

### Fonction `work_area_rect`

```rust
fn work_area_rect() -> windows::Win32::Foundation::RECT {
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut rect = windows::Win32::Foundation::RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    rect
}
```

`work_area_rect` est aussi appelee dans `update()` pour calculer `max_h`
(Section 2). Comme `InnerSize` n'est envoye que sur changement de taille
(comparaison avec `last_auto_size`), l'appel a `work_area_rect` n'a lieu
en pratique que lors des changements de contenu, pas a chaque frame.

### Champ `shown_pos` supprime

Le champ `shown_pos: Option<egui::Pos2>` et toute reference a celui-ci sont
retires. `hide_to_tray` n'a plus besoin de memoriser la position.

---

## Constantes resumees

| Constante            | Valeur   | Role                                      |
|----------------------|----------|-------------------------------------------|
| `MAX_FOLDER_LIST_PX` | 220.0    | Hauteur max de la liste avant scroll      |
| `MIN_WIDTH`          | 520.0    | Largeur minimale de la fenetre            |
| `MIN_HEIGHT`         | 260.0    | Hauteur minimale de la fenetre            |
| `TRAY_MARGIN`        | 8.0      | Marge entre fenetre et bord zone travail  |

---

## Tests manuels a valider

- [ ] 0 dossier : fenetre compacte, pas d'espace vide.
- [ ] 3 dossiers : fenetre s'adapte a la hauteur exacte.
- [ ] 15 dossiers : liste scrolle, fenetre plafonnee a la hauteur ecran.
- [ ] Clic icone tray : fenetre apparait au-dessus de l'icone, coin bas-droit.
- [ ] Barre des taches en haut : fenetre apparait en haut a droite (SPI_GETWORKAREA correct).
- [ ] Suite de tests unitaires : verte (aucune regression).
