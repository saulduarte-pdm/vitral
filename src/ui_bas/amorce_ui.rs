//! Affichage de l'amorce persistée (prochain démarrage), sans poser de fond.

use crate::amorce;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::ui_bas) struct LigneAmorce {
    pub ecran_affiche: usize,
    pub nom: String,
    pub chemin_tooltip: String,
}

pub(in crate::ui_bas) fn lignes_amorce(
    amorce: &[PathBuf],
    ecrans: &[usize],
    existe: &dyn Fn(&Path) -> bool,
    running: bool,
    dossiers_vides: bool,
) -> Vec<LigneAmorce> {
    if running || dossiers_vides {
        return Vec::new();
    }
    amorce::lot_utilisable(amorce, ecrans, existe)
        .into_iter()
        .map(|(ecran, path)| LigneAmorce {
            ecran_affiche: ecran + 1,
            nom: path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            chemin_tooltip: path.display().to_string(),
        })
        .collect()
}

#[cfg(test)]
mod lignes_amorce_tests {
    use super::{lignes_amorce, LigneAmorce};
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn vide_si_rotation_en_cours() {
        let lot = lignes_amorce(&[p("a.jpg")], &[0], &|_| true, true, false);
        assert!(lot.is_empty());
    }

    #[test]
    fn vide_si_aucun_dossier() {
        let lot = lignes_amorce(&[p("a.jpg")], &[0], &|_| true, false, true);
        assert!(lot.is_empty());
    }

    #[test]
    fn vide_si_lot_utilisable_vide() {
        let lot = lignes_amorce(&[], &[0, 1], &|_| true, false, false);
        assert!(lot.is_empty());
    }

    #[test]
    fn deux_ecrans_deux_images() {
        let lot = lignes_amorce(
            &[p("C:/photos/coucher-soleil.jpg"), p("C:/photos/foret.webp")],
            &[0, 1],
            &|_| true,
            false,
            false,
        );
        assert_eq!(
            lot,
            vec![
                LigneAmorce {
                    ecran_affiche: 1,
                    nom: "coucher-soleil.jpg".into(),
                    chemin_tooltip: "C:/photos/coucher-soleil.jpg".into(),
                },
                LigneAmorce {
                    ecran_affiche: 2,
                    nom: "foret.webp".into(),
                    chemin_tooltip: "C:/photos/foret.webp".into(),
                },
            ]
        );
    }

    #[test]
    fn video_ecartee_comme_lot_utilisable() {
        let lot = lignes_amorce(
            &[p("v.mp4"), p("a.jpg")],
            &[0, 1],
            &|_| true,
            false,
            false,
        );
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].nom, "a.jpg");
        assert_eq!(lot[0].ecran_affiche, 1);
    }

    #[test]
    fn fichier_absent_ecarte() {
        let lot = lignes_amorce(
            &[p("manquant.jpg"), p("ok.jpg")],
            &[0, 1],
            &|path| path.ends_with("ok.jpg"),
            false,
            false,
        );
        assert_eq!(lot.len(), 1);
        assert_eq!(lot[0].nom, "ok.jpg");
        assert_eq!(lot[0].ecran_affiche, 1);
    }
}
