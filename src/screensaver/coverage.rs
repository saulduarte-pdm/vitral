//! Plan de couverture : une case par écran, image ou noir.
//!
//! Le lot vient de `amorce::lot_utilisable`. Ce module ne réassocie pas les
//! chemins : il pose le lot déjà calculé et couvre en noir les écrans restants.
//! Aucune image utilisable, ou case décochée : pas de plan, donc aucune fenêtre.

use std::path::{Path, PathBuf};

/// Ce qu'un écran couvert affiche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Content {
    Image(PathBuf),
    Black,
}

/// `None` : sortir tout de suite, sans fenêtre.
/// `Some` : une entrée par écran de `cover`, dans le même ordre.
pub(crate) fn coverage_plan(
    enabled: bool,
    cover: &[usize],
    lot: &[(usize, PathBuf)],
) -> Option<Vec<(usize, Content)>> {
    if !enabled || cover.is_empty() {
        return None;
    }
    let mut rows: Vec<(usize, Content)> =
        cover.iter().copied().map(|i| (i, Content::Black)).collect();
    let mut any = false;
    for (screen, path) in lot {
        if let Some(row) = rows.iter_mut().find(|(i, _)| i == screen) {
            row.1 = Content::Image(path.clone());
            any = true;
        }
    }
    if any {
        Some(rows)
    } else {
        None
    }
}

/// Construit le plan à partir de l'amorce, avec le lot utilisable déjà en place.
pub(crate) fn plan_from_amorce(
    enabled: bool,
    cover: &[usize],
    usable: &[usize],
    amorce: &[PathBuf],
    exists: &dyn Fn(&Path) -> bool,
) -> Option<Vec<(usize, Content)>> {
    let lot = crate::amorce::lot_utilisable(amorce, usable, exists);
    coverage_plan(enabled, cover, &lot)
}

/// Première image du plan, pour l'aperçu Windows (une seule fenêtre).
pub(crate) fn first_image(plan: &[(usize, Content)]) -> Option<&Path> {
    plan.iter().find_map(|(_, content)| match content {
        Content::Image(path) => Some(path.as_path()),
        Content::Black => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn full_lot_shows_one_image_per_screen() {
        let cover = [0, 1];
        let plan = plan_from_amorce(true, &cover, &cover, &[p("a.jpg"), p("b.jpg")], &|_| true)
            .expect("lot plein");
        assert_eq!(
            plan,
            vec![
                (0, Content::Image(p("a.jpg"))),
                (1, Content::Image(p("b.jpg"))),
            ]
        );
    }

    #[test]
    fn partial_lot_covers_the_rest_in_black() {
        let cover = [0, 1, 2];
        let plan =
            plan_from_amorce(true, &cover, &cover, &[p("a.jpg")], &|_| true).expect("lot partiel");
        assert_eq!(
            plan,
            vec![
                (0, Content::Image(p("a.jpg"))),
                (1, Content::Black),
                (2, Content::Black),
            ]
        );
    }

    #[test]
    fn screen_outside_the_lot_stays_black() {
        let cover = [0, 1];
        let usable = [0];
        let plan = plan_from_amorce(true, &cover, &usable, &[p("a.jpg")], &|_| true)
            .expect("ecran hors lot");
        assert_eq!(
            plan,
            vec![(0, Content::Image(p("a.jpg"))), (1, Content::Black)]
        );
    }

    #[test]
    fn empty_lot_exits_without_a_plan() {
        let cover = [0, 1];
        assert!(plan_from_amorce(true, &cover, &cover, &[], &|_| true).is_none());
    }

    #[test]
    fn unchecked_exits_even_with_a_full_lot() {
        let cover = [0, 1];
        assert!(
            plan_from_amorce(false, &cover, &cover, &[p("a.jpg"), p("b.jpg")], &|_| true).is_none()
        );
    }
}
