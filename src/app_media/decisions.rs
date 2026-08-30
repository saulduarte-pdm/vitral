use std::path::{Path, PathBuf};

/// Effet du bannissement sur l'ecran concerne.
///
/// `Remplacer` : pose aussitot un autre media sur l'ecran. `Laisser` : laisse
/// le fond banni affiche jusqu'a la prochaine rotation (utile hors puits :
/// bannir une ligne d'historique qui n'est plus a l'ecran).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EffetBan {
    Remplacer,
    Laisser,
}

/// Effet a appliquer quand le bannissement est declenche depuis le bouton
/// fenetre ⊘ (puits compact / etendu).
///
/// Toujours `Remplacer` : le Daily zappe le fond banni tout de suite, et le
/// fichier n'est plus tirable (exclu de `banned` + retire de la playlist).
/// Une video sans remplacement laisserait l'ecran noir (mpv tue dans `App::ban`).
fn effet_ban_tray(_est_video: bool) -> EffetBan {
    EffetBan::Remplacer
}

/// Profondeur maximale de l'historique par ecran. Persiste par source active
/// depuis le chantier historique par profil (voir `src/historique.rs`,
/// `State::historiques`).
pub(crate) const HISTORIQUE_MAX: usize = 5;

/// Insere `chemin` en tete de `hist`, sans duplicat, borne a `max` entrees.
///
/// Fonction pure (testable). Un chemin VIDE marque un ecran noir (convention
/// du projet) et n'entre jamais dans l'historique : rien n'est fait. Si le
/// chemin est deja present ailleurs dans `hist`, il en est d'abord retire
/// (l'historique ne contient jamais de doublon) avant d'etre insere en tete.
/// `hist` est ensuite tronque a `max` entrees.
pub(super) fn pousser_historique(hist: &mut Vec<PathBuf>, chemin: &Path, max: usize) {
    if chemin.as_os_str().is_empty() {
        return;
    }
    hist.retain(|p| p != chemin);
    hist.insert(0, chemin.to_path_buf());
    hist.truncate(max);
}

/// Decision d'action pour `App::basculer_ban_ecran`, selon l'etat du fond
/// courant de l'ecran cible.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ActionBan {
    /// Aucun fond courant sur cet ecran : rien a bannir/debannir.
    Rien,
    Bannir(EffetBan),
    Debannir,
}

/// Fonction pure (testable) : determine l'action a executer pour le clic sur
/// le bouton fenetre ⊘ d'un ecran.
///
/// `courant` : chemin du fond actuellement affiche sur l'ecran cible (`None`
/// ou chemin vide si l'ecran n'affiche rien). `deja_banni` : appartenance de
/// ce chemin a `config.banned`. `est_video` : nature du fichier, utilisee
/// uniquement pour choisir l'effet du bannissement via `effet_ban_tray`.
///
/// Regles : chemin absent ou vide -> `Rien` ; deja banni -> `Debannir` ;
/// sinon `Bannir(effet_ban_tray(est_video))`.
pub(crate) fn decider_action_ban(
    courant: Option<&Path>,
    deja_banni: bool,
    est_video: bool,
) -> ActionBan {
    let Some(chemin) = courant else {
        return ActionBan::Rien;
    };
    if chemin.as_os_str().is_empty() {
        return ActionBan::Rien;
    }
    if deja_banni {
        return ActionBan::Debannir;
    }
    ActionBan::Bannir(effet_ban_tray(est_video))
}

#[cfg(test)]
mod effet_ban_tray_tests {
    use super::{effet_ban_tray, EffetBan};

    #[test]
    fn video_remplace() {
        assert_eq!(effet_ban_tray(true), EffetBan::Remplacer);
    }

    #[test]
    fn image_remplace() {
        assert_eq!(effet_ban_tray(false), EffetBan::Remplacer);
    }
}

#[cfg(test)]
mod pousser_historique_tests {
    use super::pousser_historique;
    use std::path::PathBuf;

    #[test]
    fn insertion_simple() {
        let mut hist: Vec<PathBuf> = Vec::new();
        pousser_historique(&mut hist, &PathBuf::from("a.jpg"), 5);
        assert_eq!(hist, vec![PathBuf::from("a.jpg")]);
    }

    #[test]
    fn chemin_vide_ignore() {
        let mut hist: Vec<PathBuf> = Vec::new();
        pousser_historique(&mut hist, &PathBuf::new(), 5);
        assert!(hist.is_empty());
    }

    #[test]
    fn doublon_consecutif_non_duplique() {
        let mut hist: Vec<PathBuf> = vec![PathBuf::from("a.jpg")];
        pousser_historique(&mut hist, &PathBuf::from("a.jpg"), 5);
        assert_eq!(hist, vec![PathBuf::from("a.jpg")]);
    }

    #[test]
    fn doublon_ancien_remonte_en_tete_sans_doubler() {
        let mut hist: Vec<PathBuf> = vec![
            PathBuf::from("c.jpg"),
            PathBuf::from("b.jpg"),
            PathBuf::from("a.jpg"),
        ];
        pousser_historique(&mut hist, &PathBuf::from("a.jpg"), 5);
        assert_eq!(
            hist,
            vec![
                PathBuf::from("a.jpg"),
                PathBuf::from("c.jpg"),
                PathBuf::from("b.jpg"),
            ]
        );
    }

    #[test]
    fn depassement_capacite_evince_le_plus_ancien() {
        let mut hist: Vec<PathBuf> = vec![
            PathBuf::from("c.jpg"),
            PathBuf::from("b.jpg"),
            PathBuf::from("a.jpg"),
        ];
        pousser_historique(&mut hist, &PathBuf::from("d.jpg"), 3);
        assert_eq!(
            hist,
            vec![
                PathBuf::from("d.jpg"),
                PathBuf::from("c.jpg"),
                PathBuf::from("b.jpg"),
            ]
        );
    }
}

#[cfg(test)]
mod decider_action_ban_tests {
    use super::{decider_action_ban, ActionBan, EffetBan};
    use std::path::PathBuf;

    #[test]
    fn chemin_absent_rien() {
        assert_eq!(decider_action_ban(None, false, false), ActionBan::Rien);
    }

    #[test]
    fn chemin_vide_rien() {
        let vide = PathBuf::new();
        assert_eq!(
            decider_action_ban(Some(&vide), false, false),
            ActionBan::Rien
        );
    }

    #[test]
    fn deja_banni_debannir() {
        let path = PathBuf::from("C:/images/photo.jpg");
        assert_eq!(
            decider_action_ban(Some(&path), true, false),
            ActionBan::Debannir
        );
    }

    #[test]
    fn deja_banni_debannir_meme_video() {
        let path = PathBuf::from("C:/videos/clip.mp4");
        assert_eq!(
            decider_action_ban(Some(&path), true, true),
            ActionBan::Debannir
        );
    }

    #[test]
    fn video_non_bannie_bannir_remplacer() {
        let path = PathBuf::from("C:/videos/clip.mp4");
        assert_eq!(
            decider_action_ban(Some(&path), false, true),
            ActionBan::Bannir(EffetBan::Remplacer)
        );
    }

    #[test]
    fn image_non_bannie_bannir_remplacer() {
        let path = PathBuf::from("C:/images/photo.jpg");
        assert_eq!(
            decider_action_ban(Some(&path), false, false),
            ActionBan::Bannir(EffetBan::Remplacer)
        );
    }
}
