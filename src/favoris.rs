//! Noyau pur des favoris : marquer/demarquer le fond courant d'un ecran.
//!
//! Liste GLOBALE (voir `State::favoris` dans `src/state.rs`), pas d'acces
//! disque ici -- la persistance est geree par l'appelant (`App::persist_state`
//! dans `src/main.rs`). Meme motif que le bannissement (`src/app_media.rs`,
//! `decider_action_ban`), en plus simple : pas d'effet de bord sur l'affichage
//! (voir `ActionFavori`).

use std::path::{Path, PathBuf};

/// Vrai si `chemin` figure dans `favoris`.
#[allow(dead_code)]
pub(crate) fn est_favori(favoris: &[PathBuf], chemin: &Path) -> bool {
    favoris.iter().any(|p| p == chemin)
}

/// Action a executer sur la liste des favoris pour le clic sur l'item de menu
/// tray "Ajouter aux favoris / Retirer des favoris" d'un ecran.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum ActionFavori {
    /// Aucun fond courant sur cet ecran (ou ecran noir) : rien a faire.
    Rien,
    Ajouter,
    Retirer,
}

/// Fonction pure (testable) : determine l'action a executer pour le clic sur
/// l'item de menu tray "Ajouter aux favoris / Retirer des favoris" d'un
/// ecran.
///
/// `courant` : chemin du fond actuellement affiche sur l'ecran cible (`None`
/// ou chemin vide si l'ecran n'affiche rien -- convention d'ecran noir du
/// projet, un ecran noir ne se met pas en favori). `deja_favori` :
/// appartenance de ce chemin a la liste des favoris.
///
/// Regles : chemin absent ou vide -> `Rien` ; deja favori -> `Retirer` ;
/// sinon -> `Ajouter`.
#[allow(dead_code)]
pub(crate) fn decider_action_favori(courant: Option<&Path>, deja_favori: bool) -> ActionFavori {
    let Some(chemin) = courant else {
        return ActionFavori::Rien;
    };
    if chemin.as_os_str().is_empty() {
        return ActionFavori::Rien;
    }
    if deja_favori {
        return ActionFavori::Retirer;
    }
    ActionFavori::Ajouter
}

/// Applique `decider_action_favori` a la liste `favoris` pour `chemin` :
/// ajoute en fin de liste si absent, retire toutes les occurrences si
/// present, et renvoie l'action effectuee. Ne cree jamais de doublon. Sur un
/// chemin vide, ne touche a rien et renvoie `Rien`.
#[allow(dead_code)]
pub(crate) fn basculer(favoris: &mut Vec<PathBuf>, chemin: &Path) -> ActionFavori {
    if chemin.as_os_str().is_empty() {
        return ActionFavori::Rien;
    }
    let deja_favori = est_favori(favoris, chemin);
    let action = decider_action_favori(Some(chemin), deja_favori);
    match action {
        ActionFavori::Ajouter => favoris.push(chemin.to_path_buf()),
        ActionFavori::Retirer => favoris.retain(|p| p != chemin),
        ActionFavori::Rien => {}
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn est_favori_chemin_absent() {
        let favoris = vec![PathBuf::from("C:/a/x.jpg")];
        assert!(!est_favori(&favoris, Path::new("C:/a/y.jpg")));
    }

    #[test]
    fn est_favori_chemin_present() {
        let favoris = vec![PathBuf::from("C:/a/x.jpg")];
        assert!(est_favori(&favoris, Path::new("C:/a/x.jpg")));
    }

    #[test]
    fn decider_action_favori_courant_absent() {
        assert_eq!(decider_action_favori(None, false), ActionFavori::Rien);
    }

    #[test]
    fn decider_action_favori_chemin_vide() {
        assert_eq!(
            decider_action_favori(Some(Path::new("")), false),
            ActionFavori::Rien
        );
    }

    #[test]
    fn decider_action_favori_deja_favori() {
        assert_eq!(
            decider_action_favori(Some(Path::new("C:/a/x.jpg")), true),
            ActionFavori::Retirer
        );
    }

    #[test]
    fn decider_action_favori_pas_encore_favori() {
        assert_eq!(
            decider_action_favori(Some(Path::new("C:/a/x.jpg")), false),
            ActionFavori::Ajouter
        );
    }

    #[test]
    fn basculer_chemin_vide_ne_touche_a_rien() {
        let mut favoris: Vec<PathBuf> = vec![PathBuf::from("C:/a/x.jpg")];
        let original = favoris.clone();
        let action = basculer(&mut favoris, Path::new(""));
        assert_eq!(action, ActionFavori::Rien);
        assert_eq!(favoris, original);
    }

    #[test]
    fn basculer_ajout_sur_liste_vide() {
        let mut favoris: Vec<PathBuf> = Vec::new();
        let action = basculer(&mut favoris, Path::new("C:/a/x.jpg"));
        assert_eq!(action, ActionFavori::Ajouter);
        assert_eq!(favoris, vec![PathBuf::from("C:/a/x.jpg")]);
    }

    #[test]
    fn basculer_ajout_sur_liste_non_vide_preserve_ordre_et_ajoute_en_fin() {
        let mut favoris: Vec<PathBuf> =
            vec![PathBuf::from("C:/a/a.jpg"), PathBuf::from("C:/a/b.jpg")];
        let action = basculer(&mut favoris, Path::new("C:/a/c.jpg"));
        assert_eq!(action, ActionFavori::Ajouter);
        assert_eq!(
            favoris,
            vec![
                PathBuf::from("C:/a/a.jpg"),
                PathBuf::from("C:/a/b.jpg"),
                PathBuf::from("C:/a/c.jpg"),
            ]
        );
    }

    #[test]
    fn basculer_retrait() {
        let mut favoris: Vec<PathBuf> =
            vec![PathBuf::from("C:/a/a.jpg"), PathBuf::from("C:/a/b.jpg")];
        let action = basculer(&mut favoris, Path::new("C:/a/a.jpg"));
        assert_eq!(action, ActionFavori::Retirer);
        assert_eq!(favoris, vec![PathBuf::from("C:/a/b.jpg")]);
    }

    #[test]
    fn basculer_aller_retour_rend_liste_identique_a_originale() {
        let original: Vec<PathBuf> = vec![PathBuf::from("C:/a/a.jpg"), PathBuf::from("C:/a/b.jpg")];
        let mut favoris = original.clone();
        let chemin = PathBuf::from("C:/a/c.jpg");
        let action_ajout = basculer(&mut favoris, &chemin);
        assert_eq!(action_ajout, ActionFavori::Ajouter);
        let action_retrait = basculer(&mut favoris, &chemin);
        assert_eq!(action_retrait, ActionFavori::Retirer);
        assert_eq!(favoris, original);
    }

    #[test]
    fn basculer_retrait_sur_doublon_enleve_les_deux() {
        let chemin = PathBuf::from("C:/a/a.jpg");
        let mut favoris: Vec<PathBuf> =
            vec![chemin.clone(), chemin.clone(), PathBuf::from("C:/a/b.jpg")];
        let action = basculer(&mut favoris, &chemin);
        assert_eq!(action, ActionFavori::Retirer);
        assert_eq!(favoris, vec![PathBuf::from("C:/a/b.jpg")]);
    }
}
