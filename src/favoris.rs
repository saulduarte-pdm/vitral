//! Noyau pur des favoris : marquer/demarquer le fond courant d'un ecran.
//!
//! Liste GLOBALE (voir `State::favoris` dans `src/state.rs`), pas d'acces
//! disque ici -- la persistance est geree par l'appelant (`App::persist_state`
//! dans `src/main.rs`). Meme motif que le bannissement (`src/app_media.rs`,
//! `decider_action_ban`), en plus simple : pas d'effet de bord sur l'affichage
//! (voir `ActionFavori`).

use std::path::{Path, PathBuf};

/// Vrai si `chemin` figure dans `favoris`.
pub(crate) fn est_favori(favoris: &[PathBuf], chemin: &Path) -> bool {
    favoris.iter().any(|p| p == chemin)
}

/// Action a executer sur la liste des favoris pour le clic sur l'item de menu
/// tray "Ajouter aux favoris / Retirer des favoris" d'un ecran.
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

/// Rend les favoris retenus pour la rotation du profil virtuel "Favoris",
/// dans l'ordre de `favoris`, en ecartant les bannis, les illisibles et les
/// fichiers absents du disque.
///
/// Le mode favoris ignore volontairement `seen` (voir `src/state.rs`,
/// commentaire du champ `favoris`) : un favori est presque toujours deja vu,
/// en tenir compte donnerait une playlist vide d'emblee.
///
/// Fonction pure (meme motif que `refresh::calculer_avec`) : l'acces disque
/// est injecte via `fichier_existe`, jamais un appel direct a `Path::exists`.
pub(crate) fn source_playlist(
    favoris: &[PathBuf],
    banned: &[PathBuf],
    unreadable: &std::collections::HashSet<PathBuf>,
    fichier_existe: &dyn Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    favoris
        .iter()
        .filter(|p| !banned.contains(p))
        .filter(|p| !unreadable.contains(*p))
        .filter(|p| fichier_existe(p))
        .cloned()
        .collect()
}

/// Repartit les favoris retenus (`source_playlist`) dans les dossiers
/// configures, pour que les compteurs par dossier de l'interface restent
/// parlants.
///
/// Rend une liste PARALLELE a `folders` (meme longueur, meme ordre : c'est
/// l'invariant du cache `folder_images`, indexe de la meme facon que
/// `config.folders`, voir `refresh::calculer_avec`).
///
/// Regle de rattachement identique a `rotation::collection_name` : chaque
/// favori va dans le dossier configure le plus SPECIFIQUE (le plus grand
/// nombre de composantes de chemin) dont il est un descendant, et dans
/// celui-la seulement -- jamais dans deux sous-listes a la fois, meme si les
/// dossiers configures sont imbriques. Contrairement a `collection_name`,
/// aucun repli sur le dossier parent immediat : un favori qui n'est sous
/// aucun dossier configure n'est compte nulle part. C'est voulu, cette
/// fonction alimente des compteurs indexes sur `folders`, pas un libelle
/// d'affichage qui doit toujours produire un nom.
pub(crate) fn attribuer_par_dossier(retenus: &[PathBuf], folders: &[PathBuf]) -> Vec<Vec<PathBuf>> {
    let mut result: Vec<Vec<PathBuf>> = vec![Vec::new(); folders.len()];
    for chemin in retenus {
        let meilleur = folders
            .iter()
            .enumerate()
            .filter(|(_, dossier)| chemin.starts_with(dossier))
            .max_by_key(|(_, dossier)| dossier.components().count());
        if let Some((indice, _)) = meilleur {
            result[indice].push(chemin.clone());
        }
    }
    result
}

/// Decide si la playlist doit etre rechargee depuis la liste des favoris.
///
/// En mode favoris, une playlist epuisee doit etre RECHARGEE (le diaporama de
/// favoris boucle indefiniment sur la meme liste globale) au lieu d'arreter
/// la rotation comme le fait le mode normal (playlist epuisee = rotation en
/// attente d'un nouveau scan). Vrai seulement si les deux conditions sont
/// vraies : le mode favoris est actif ET la playlist est epuisee.
pub(crate) fn doit_recharger(favoris_actif: bool, playlist_epuisee: bool) -> bool {
    favoris_actif && playlist_epuisee
}

/// Decide si un media pose sur un ecran doit etre inscrit dans `seen`.
///
/// En mode favoris, poser un favori ne doit PAS consommer la progression du
/// profil reel (voir commentaire du champ `favoris` dans `src/state.rs`) :
/// jouer ses favoris ne doit rien retirer de `unseen` au prochain retour au
/// profil normal. Vrai seulement en mode normal.
pub(crate) fn doit_marquer_vu(favoris_actif: bool) -> bool {
    !favoris_actif
}

/// Compteur bande statut `vues/total`.
///
/// Profil réel : somme de `folder_infos` (vues = `seen`). Mode Favoris : curseur
/// / taille de la playlist du cycle — `seen` ne bouge pas (`doit_marquer_vu`).
pub(crate) fn compteur_vues_total(
    favoris_actif: bool,
    folder_infos: &[crate::folders::FolderInfo],
    playlist: Option<&crate::scanner::Playlist>,
) -> (usize, usize) {
    if favoris_actif {
        return match playlist {
            Some(pl) => (pl.vues_cycle(), pl.len()),
            None => (0, 0),
        };
    }
    let vues = folder_infos.iter().map(|f| f.vues).sum();
    let total = folder_infos.iter().map(|f| f.total).sum();
    (vues, total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn existe_toujours(_: &Path) -> bool {
        true
    }

    #[test]
    fn source_playlist_liste_vide_ne_panique_pas() {
        let favoris: Vec<PathBuf> = Vec::new();
        let banned: Vec<PathBuf> = Vec::new();
        let unreadable: HashSet<PathBuf> = HashSet::new();
        let retenus = source_playlist(&favoris, &banned, &unreadable, &existe_toujours);
        assert!(retenus.is_empty());
    }

    #[test]
    fn source_playlist_ecarte_les_bannis() {
        let favoris = vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("C:/a/y.jpg")];
        let banned = vec![PathBuf::from("C:/a/x.jpg")];
        let unreadable: HashSet<PathBuf> = HashSet::new();
        let retenus = source_playlist(&favoris, &banned, &unreadable, &existe_toujours);
        assert_eq!(retenus, vec![PathBuf::from("C:/a/y.jpg")]);
    }

    #[test]
    fn source_playlist_ecarte_les_illisibles() {
        let favoris = vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("C:/a/y.jpg")];
        let banned: Vec<PathBuf> = Vec::new();
        let mut unreadable: HashSet<PathBuf> = HashSet::new();
        unreadable.insert(PathBuf::from("C:/a/x.jpg"));
        let retenus = source_playlist(&favoris, &banned, &unreadable, &existe_toujours);
        assert_eq!(retenus, vec![PathBuf::from("C:/a/y.jpg")]);
    }

    #[test]
    fn source_playlist_ecarte_les_absents() {
        let favoris = vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("C:/a/y.jpg")];
        let banned: Vec<PathBuf> = Vec::new();
        let unreadable: HashSet<PathBuf> = HashSet::new();
        let existe = |p: &Path| p != Path::new("C:/a/x.jpg");
        let retenus = source_playlist(&favoris, &banned, &unreadable, &existe);
        assert_eq!(retenus, vec![PathBuf::from("C:/a/y.jpg")]);
    }

    #[test]
    fn source_playlist_preserve_ordre_de_la_liste_dorigine() {
        let favoris = vec![
            PathBuf::from("C:/a/c.jpg"),
            PathBuf::from("C:/a/a.jpg"),
            PathBuf::from("C:/a/b.jpg"),
        ];
        let banned: Vec<PathBuf> = Vec::new();
        let unreadable: HashSet<PathBuf> = HashSet::new();
        let retenus = source_playlist(&favoris, &banned, &unreadable, &existe_toujours);
        assert_eq!(retenus, favoris);
    }

    #[test]
    fn source_playlist_favori_banni_et_absent_ne_casse_rien() {
        let favoris = vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("C:/a/y.jpg")];
        let banned = vec![PathBuf::from("C:/a/x.jpg")];
        let unreadable: HashSet<PathBuf> = HashSet::new();
        let existe = |p: &Path| p != Path::new("C:/a/x.jpg");
        let retenus = source_playlist(&favoris, &banned, &unreadable, &existe);
        assert_eq!(retenus, vec![PathBuf::from("C:/a/y.jpg")]);
    }

    #[test]
    fn attribuer_par_dossier_folders_vide_rend_vec_vide() {
        let retenus = vec![PathBuf::from("C:/a/x.jpg")];
        let folders: Vec<PathBuf> = Vec::new();
        let result = attribuer_par_dossier(&retenus, &folders);
        assert!(result.is_empty());
    }

    #[test]
    fn attribuer_par_dossier_favori_sous_le_seul_dossier() {
        let retenus = vec![PathBuf::from("C:/a/x.jpg")];
        let folders = vec![PathBuf::from("C:/a")];
        let result = attribuer_par_dossier(&retenus, &folders);
        assert_eq!(result, vec![vec![PathBuf::from("C:/a/x.jpg")]]);
    }

    #[test]
    fn attribuer_par_dossier_favori_hors_de_tout_dossier_napparait_nulle_part() {
        let retenus = vec![PathBuf::from("C:/hors/x.jpg")];
        let folders = vec![PathBuf::from("C:/a"), PathBuf::from("C:/b")];
        let result = attribuer_par_dossier(&retenus, &folders);
        assert_eq!(result, vec![Vec::<PathBuf>::new(), Vec::<PathBuf>::new()]);
    }

    #[test]
    fn attribuer_par_dossier_dossiers_imbriques_va_dans_le_plus_specifique() {
        // Meme regle que rotation::collection_name : le dossier configure le
        // plus specifique (le plus de composantes) l'emporte, quel que soit
        // son rang dans `folders`.
        let retenus = vec![PathBuf::from("C:/a/b/x.jpg")];
        let folders = vec![PathBuf::from("C:/a"), PathBuf::from("C:/a/b")];
        let result = attribuer_par_dossier(&retenus, &folders);
        assert_eq!(
            result,
            vec![Vec::new(), vec![PathBuf::from("C:/a/b/x.jpg")]]
        );
    }

    #[test]
    fn attribuer_par_dossier_dossiers_imbriques_ordre_inverse_meme_resultat() {
        // Le resultat ne depend pas de l'ordre de `folders` : toujours le
        // dossier le plus specifique, pas le premier de la liste.
        let retenus = vec![PathBuf::from("C:/a/b/x.jpg")];
        let folders = vec![PathBuf::from("C:/a/b"), PathBuf::from("C:/a")];
        let result = attribuer_par_dossier(&retenus, &folders);
        assert_eq!(
            result,
            vec![vec![PathBuf::from("C:/a/b/x.jpg")], Vec::new()]
        );
    }

    #[test]
    fn attribuer_par_dossier_longueur_toujours_egale_a_folders_meme_sans_favori() {
        let retenus: Vec<PathBuf> = Vec::new();
        let folders = vec![PathBuf::from("C:/a"), PathBuf::from("C:/b")];
        let result = attribuer_par_dossier(&retenus, &folders);
        assert_eq!(result.len(), folders.len());
        assert_eq!(result, vec![Vec::<PathBuf>::new(), Vec::new()]);
    }

    #[test]
    fn doit_recharger_mode_normal_playlist_non_epuisee() {
        assert!(!doit_recharger(false, false));
    }

    #[test]
    fn doit_recharger_mode_normal_playlist_epuisee() {
        assert!(!doit_recharger(false, true));
    }

    #[test]
    fn doit_recharger_mode_favoris_playlist_non_epuisee() {
        assert!(!doit_recharger(true, false));
    }

    #[test]
    fn doit_recharger_mode_favoris_playlist_epuisee() {
        assert!(doit_recharger(true, true));
    }

    #[test]
    fn doit_marquer_vu_mode_normal() {
        assert!(doit_marquer_vu(false));
    }

    #[test]
    fn doit_marquer_vu_mode_favoris() {
        assert!(!doit_marquer_vu(true));
    }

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

    fn infos_figees() -> Vec<crate::folders::FolderInfo> {
        vec![crate::folders::FolderInfo {
            chemin: "C:/a".into(),
            vues: 560,
            total: 569,
        }]
    }

    #[test]
    fn compteur_profil_reel_somme_folder_infos() {
        let (vues, total) = compteur_vues_total(false, &infos_figees(), None);
        assert_eq!((vues, total), (560, 569));
    }

    #[test]
    fn compteur_favoris_sans_playlist_zero() {
        let (vues, total) = compteur_vues_total(true, &infos_figees(), None);
        assert_eq!((vues, total), (0, 0));
    }

    #[test]
    fn compteur_favoris_avance_avec_le_curseur() {
        let mut pl = crate::scanner::Playlist::new_ordonnee(vec![
            PathBuf::from("C:/fav/a.jpg"),
            PathBuf::from("C:/fav/b.jpg"),
            PathBuf::from("C:/fav/c.jpg"),
        ]);
        assert_eq!(
            compteur_vues_total(true, &infos_figees(), Some(&pl)),
            (0, 3)
        );
        let _ = pl.next_matching(&|_| true);
        let _ = pl.next_matching(&|_| true);
        assert_eq!(
            compteur_vues_total(true, &infos_figees(), Some(&pl)),
            (2, 3)
        );
    }

    #[test]
    fn compteur_favoris_ignore_folder_infos_figes() {
        let pl = crate::scanner::Playlist::new_ordonnee(vec![PathBuf::from("C:/fav/a.jpg")]);
        assert_eq!(
            compteur_vues_total(true, &infos_figees(), Some(&pl)),
            (0, 1)
        );
    }

    #[test]
    fn compteur_favoris_cycle_epuise_affiche_total() {
        let mut pl = crate::scanner::Playlist::new_ordonnee(vec![
            PathBuf::from("C:/fav/a.jpg"),
            PathBuf::from("C:/fav/b.jpg"),
        ]);
        let _ = pl.next_matching(&|_| true);
        let _ = pl.next_matching(&|_| true);
        assert_eq!(
            compteur_vues_total(true, &infos_figees(), Some(&pl)),
            (2, 2)
        );
    }
}
