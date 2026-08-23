use std::path::{Path, PathBuf};

/// Effet du bannissement sur l'ecran concerne.
///
/// `Remplacer` : pose aussitot un autre media sur l'ecran (necessaire pour
/// une video, puisque `App::ban` tue la session mpv en cours : sans
/// remplacement l'ecran resterait noir). `Laisser` : laisse le fond banni
/// affiche jusqu'a la prochaine rotation, ce qui rend le clic annulable
/// (bannir puis debannir sans perturber l'affichage).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EffetBan {
    Remplacer,
    Laisser,
}

/// Effet a appliquer quand le bannissement est declenche depuis le menu tray,
/// selon la nature du fond courant de l'ecran.
///
/// `App::ban` tue toujours la session mpv du fichier banni : pour une video,
/// ne pas remplacer laisserait l'ecran noir jusqu'a la prochaine rotation.
/// Pour une image, rien ne force un remplacement : `Laisser` rend le
/// bannissement annulable d'un second clic ("Debannir").
fn effet_ban_tray(est_video: bool) -> EffetBan {
    if est_video {
        EffetBan::Remplacer
    } else {
        EffetBan::Laisser
    }
}

/// Calcule l'etat du fond courant de chaque ecran actif, pour composer les
/// libelles du menu tray "Bannir / Debannir" (`crate::tray::ban_specs`).
///
/// Fonction pure (testable sans disque ni `App`). Pour chaque ecran actif,
/// lit `courants[ecran]` : chaine vide ou index hors borne donne un `nom`
/// vide et `deja_banni` a faux. Sinon le nom de fichier est extrait
/// (`file_name`, conversion lossy) et `deja_banni` determine par
/// appartenance a `bannis`.
pub(crate) fn etats_ban_ecrans(
    actifs: &[usize],
    courants: &[PathBuf],
    bannis: &[PathBuf],
) -> Vec<crate::tray::EtatBanEcran> {
    actifs
        .iter()
        .map(|&ecran| {
            let courant = courants.get(ecran);
            let nom = courant
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let deja_banni = courant.is_some_and(|p| bannis.contains(p));
            crate::tray::EtatBanEcran {
                ecran,
                nom,
                deja_banni,
            }
        })
        .collect()
}

/// Calcule l'etat du fond courant de chaque ecran actif, pour composer les
/// libelles du menu tray "Ajouter aux favoris / Retirer des favoris"
/// (`crate::tray::favoris_specs`).
///
/// Fonction pure (testable sans disque ni `App`), calquee sur
/// `etats_ban_ecrans`. Pour chaque ecran actif, lit `courants[ecran]` :
/// chaine vide ou index hors borne donne un `nom` vide et `deja_favori` a
/// faux. Sinon le nom de fichier est extrait (`file_name`, conversion
/// lossy) et `deja_favori` determine via `crate::favoris::est_favori`.
pub(crate) fn etats_favoris_ecrans(
    actifs: &[usize],
    courants: &[PathBuf],
    favoris: &[PathBuf],
) -> Vec<crate::tray::EtatFavoriEcran> {
    actifs
        .iter()
        .map(|&ecran| {
            let courant = courants.get(ecran);
            let nom = courant
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let deja_favori = courant.is_some_and(|p| crate::favoris::est_favori(favoris, p));
            crate::tray::EtatFavoriEcran {
                ecran,
                nom,
                deja_favori,
            }
        })
        .collect()
}

/// Profondeur maximale de l'historique par ecran (lot 4, historique etendu
/// du menu tray). Persiste par source active depuis le chantier historique
/// par profil (voir `src/historique.rs`, `State::historiques`).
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

/// Decide si l'entree `chemin` doit etre retiree de l'historique d'un ecran
/// avant d'etre reposee depuis le sous-menu tray "Fond precedent" etendu
/// (`App::action_historique`).
///
/// Fonction pure (testable), acces disque injecte via `existe` -- meme style
/// que `amorce::lot_utilisable`. Vrai si le fichier n'existe plus (supprime
/// ou deplace depuis la derniere rotation) : dans ce cas l'entree ne doit pas
/// etre reposee.
pub(crate) fn historique_entree_disparue(chemin: &Path, existe: &impl Fn(&Path) -> bool) -> bool {
    !existe(chemin)
}

/// Calcule l'historique par ecran attendu pour composer les sous-menus tray
/// "Fond precedent" etendus (`crate::tray::historique_specs`).
///
/// Fonction pure (testable sans disque ni `App`), calquee sur
/// `etats_ban_ecrans`. Pour chaque ecran actif, produit une entree avec la
/// liste des medias connus dans `historique[ecran]` (vide si l'ecran n'a pas
/// encore d'historique ou depasse la longueur du vecteur). Chaque media porte
/// en plus son etat de favori (`favoris::est_favori`, sur `favoris`) et son
/// etat de bannissement (meme regle que `etats_ban_ecrans` : appartenance a
/// `bannis`) -- necessaires pour que `Tray::set_historique` compose le
/// sous-menu d'actions de chaque entree (Ajouter/Retirer des favoris,
/// Bannir/Debannir).
pub(crate) fn etats_historique(
    actifs: &[usize],
    historique: &[Vec<PathBuf>],
    favoris: &[PathBuf],
    bannis: &[PathBuf],
) -> Vec<crate::tray::EntreeHistorique> {
    actifs
        .iter()
        .map(|&ecran| {
            let medias = historique
                .get(ecran)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|chemin| {
                    let deja_favori = crate::favoris::est_favori(favoris, &chemin);
                    let deja_banni = bannis.contains(&chemin);
                    crate::tray::MediaHistorique {
                        chemin,
                        deja_favori,
                        deja_banni,
                    }
                })
                .collect();
            crate::tray::EntreeHistorique { ecran, medias }
        })
        .collect()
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
/// l'item de menu tray "Bannir / Debannir" d'un ecran.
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
    fn image_laisse() {
        assert_eq!(effet_ban_tray(false), EffetBan::Laisser);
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
mod historique_entree_disparue_tests {
    use super::historique_entree_disparue;
    use std::path::PathBuf;

    #[test]
    fn fichier_present_non_disparu() {
        let chemin = PathBuf::from("C:/images/a.jpg");
        assert!(!historique_entree_disparue(&chemin, &|_| true));
    }

    #[test]
    fn fichier_absent_disparu() {
        let chemin = PathBuf::from("C:/images/a.jpg");
        assert!(historique_entree_disparue(&chemin, &|_| false));
    }
}

#[cfg(test)]
mod etats_historique_tests {
    use super::etats_historique;
    use crate::tray::MediaHistorique;
    use std::path::PathBuf;

    fn media(chemin: &str) -> MediaHistorique {
        MediaHistorique {
            chemin: PathBuf::from(chemin),
            deja_favori: false,
            deja_banni: false,
        }
    }

    #[test]
    fn ecran_sans_historique() {
        let entrees = etats_historique(&[0], &[], &[], &[]);
        assert_eq!(entrees.len(), 1);
        assert_eq!(entrees[0].ecran, 0);
        assert!(entrees[0].medias.is_empty());
    }

    #[test]
    fn ecran_avec_historique() {
        let historique = vec![vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")]];
        let entrees = etats_historique(&[0], &historique, &[], &[]);
        assert_eq!(entrees.len(), 1);
        assert_eq!(entrees[0].ecran, 0);
        assert_eq!(entrees[0].medias, vec![media("a.jpg"), media("b.jpg")]);
    }

    #[test]
    fn ecrans_actifs_non_contigus() {
        let historique = vec![
            vec![PathBuf::from("a.jpg")],
            vec![PathBuf::from("x.jpg")],
            vec![PathBuf::from("c.jpg")],
        ];
        let entrees = etats_historique(&[0, 2], &historique, &[], &[]);
        assert_eq!(entrees.len(), 2);
        assert_eq!(entrees[0].ecran, 0);
        assert_eq!(entrees[0].medias, vec![media("a.jpg")]);
        assert_eq!(entrees[1].ecran, 2);
        assert_eq!(entrees[1].medias, vec![media("c.jpg")]);
    }

    #[test]
    fn media_favori_marque_deja_favori() {
        let historique = vec![vec![PathBuf::from("a.jpg")]];
        let favoris = vec![PathBuf::from("a.jpg")];
        let entrees = etats_historique(&[0], &historique, &favoris, &[]);
        assert!(entrees[0].medias[0].deja_favori);
        assert!(!entrees[0].medias[0].deja_banni);
    }

    #[test]
    fn media_banni_marque_deja_banni() {
        let historique = vec![vec![PathBuf::from("a.jpg")]];
        let bannis = vec![PathBuf::from("a.jpg")];
        let entrees = etats_historique(&[0], &historique, &[], &bannis);
        assert!(!entrees[0].medias[0].deja_favori);
        assert!(entrees[0].medias[0].deja_banni);
    }

    #[test]
    fn media_ni_favori_ni_banni() {
        let historique = vec![vec![PathBuf::from("a.jpg")]];
        let entrees = etats_historique(&[0], &historique, &[], &[]);
        assert!(!entrees[0].medias[0].deja_favori);
        assert!(!entrees[0].medias[0].deja_banni);
    }

    #[test]
    fn etats_independants_par_media() {
        let historique = vec![vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")]];
        let favoris = vec![PathBuf::from("a.jpg")];
        let bannis = vec![PathBuf::from("b.jpg")];
        let entrees = etats_historique(&[0], &historique, &favoris, &bannis);
        assert!(entrees[0].medias[0].deja_favori);
        assert!(!entrees[0].medias[0].deja_banni);
        assert!(!entrees[0].medias[1].deja_favori);
        assert!(entrees[0].medias[1].deja_banni);
    }
}

#[cfg(test)]
mod etats_ban_ecrans_tests {
    use super::etats_ban_ecrans;
    use std::path::PathBuf;

    #[test]
    fn ecran_sans_fond() {
        let courants = vec![PathBuf::new()];
        let etats = etats_ban_ecrans(&[0], &courants, &[]);
        assert_eq!(etats.len(), 1);
        assert_eq!(etats[0].ecran, 0);
        assert_eq!(etats[0].nom, "");
        assert!(!etats[0].deja_banni);
    }

    #[test]
    fn ecran_hors_borne() {
        let courants: Vec<PathBuf> = vec![];
        let etats = etats_ban_ecrans(&[3], &courants, &[]);
        assert_eq!(etats.len(), 1);
        assert_eq!(etats[0].ecran, 3);
        assert_eq!(etats[0].nom, "");
        assert!(!etats[0].deja_banni);
    }

    #[test]
    fn fond_banni() {
        let path = PathBuf::from("C:/images/photo.jpg");
        let courants = vec![path.clone()];
        let bannis = vec![path.clone()];
        let etats = etats_ban_ecrans(&[0], &courants, &bannis);
        assert_eq!(etats[0].nom, "photo.jpg");
        assert!(etats[0].deja_banni);
    }

    #[test]
    fn fond_non_banni() {
        let path = PathBuf::from("C:/images/photo.jpg");
        let courants = vec![path];
        let etats = etats_ban_ecrans(&[0], &courants, &[]);
        assert_eq!(etats[0].nom, "photo.jpg");
        assert!(!etats[0].deja_banni);
    }

    #[test]
    fn ordre_preserve() {
        let courants = vec![
            PathBuf::from("C:/images/a.jpg"),
            PathBuf::from("C:/images/b.jpg"),
            PathBuf::from("C:/images/c.jpg"),
        ];
        let etats = etats_ban_ecrans(&[2, 0, 1], &courants, &[]);
        assert_eq!(
            etats.iter().map(|e| e.ecran).collect::<Vec<_>>(),
            vec![2, 0, 1]
        );
        assert_eq!(
            etats.iter().map(|e| e.nom.clone()).collect::<Vec<_>>(),
            vec!["c.jpg".to_owned(), "a.jpg".to_owned(), "b.jpg".to_owned()]
        );
    }
}

#[cfg(test)]
mod etats_favoris_ecrans_tests {
    use super::etats_favoris_ecrans;
    use std::path::PathBuf;

    #[test]
    fn aucun_ecran_actif() {
        let etats = etats_favoris_ecrans(&[], &[], &[]);
        assert!(etats.is_empty());
    }

    #[test]
    fn ecran_sans_fond() {
        let courants = vec![PathBuf::new()];
        let etats = etats_favoris_ecrans(&[0], &courants, &[]);
        assert_eq!(etats.len(), 1);
        assert_eq!(etats[0].ecran, 0);
        assert_eq!(etats[0].nom, "");
        assert!(!etats[0].deja_favori);
    }

    #[test]
    fn deux_ecrans_un_favori() {
        let path_a = PathBuf::from("C:/images/a.jpg");
        let path_b = PathBuf::from("C:/images/b.jpg");
        let courants = vec![path_a.clone(), path_b.clone()];
        let favoris = vec![path_a.clone()];
        let etats = etats_favoris_ecrans(&[0, 1], &courants, &favoris);
        assert_eq!(etats[0].nom, "a.jpg");
        assert!(etats[0].deja_favori);
        assert_eq!(etats[1].nom, "b.jpg");
        assert!(!etats[1].deja_favori);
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
    fn image_non_bannie_bannir_laisser() {
        let path = PathBuf::from("C:/images/photo.jpg");
        assert_eq!(
            decider_action_ban(Some(&path), false, false),
            ActionBan::Bannir(EffetBan::Laisser)
        );
    }
}
