use crate::config::FolderSort;
use std::path::{Path, PathBuf};

pub struct FolderInfo {
    pub chemin: String,
    pub vues: usize,
    pub total: usize,
}

pub fn ordre_dossiers(infos: &[FolderInfo], tri: FolderSort, filtre: &str) -> Vec<usize> {
    let filtre_lower = filtre.to_lowercase();
    let mut indices: Vec<usize> = (0..infos.len())
        .filter(|&i| {
            filtre_lower.is_empty() || infos[i].chemin.to_lowercase().contains(&filtre_lower)
        })
        .collect();
    match tri {
        FolderSort::Ajout => {}
        FolderSort::Nom => {
            let mut keyed: Vec<(usize, String)> = indices
                .iter()
                .map(|&i| (i, infos[i].chemin.to_lowercase()))
                .collect();
            keyed.sort_by(|(_, a), (_, b)| a.cmp(b));
            indices = keyed.into_iter().map(|(i, _)| i).collect();
        }
        FolderSort::Avancement => {
            indices.sort_by(|&a, &b| {
                let ratio = |info: &FolderInfo| -> (bool, std::cmp::Reverse<u64>) {
                    if info.total == 0 {
                        return (true, std::cmp::Reverse(0));
                    }
                    let r = info.vues as u64 * 1_000_000 / info.total as u64;
                    (false, std::cmp::Reverse(r))
                };
                ratio(&infos[a]).cmp(&ratio(&infos[b]))
            });
        }
    }
    indices
}

/// Retourne les indices de `banned` dans l'ordre alphabetique insensible
/// a la casse du chemin complet. L'ordre d'insertion dans `banned` est preserve
/// pour les egalites. Les actions UI doivent utiliser ces indices pour cibler
/// le bon element dans le Vec original.
pub fn ordre_bans(banned: &[PathBuf]) -> Vec<usize> {
    let mut keyed: Vec<(usize, Vec<u16>)> = banned
        .iter()
        .enumerate()
        .map(|(i, p)| (i, crate::paths::cle_comparaison(p)))
        .collect();
    keyed.sort_by(|(_, a), (_, b)| a.cmp(b));
    keyed.into_iter().map(|(i, _)| i).collect()
}

/// Determine les entrees a retirer d'une liste persistante (bannies, vues,
/// illisibles) parce que leur fichier a disparu du disque.
///
/// Garde-fou disque debranche : une entree n'est proposee a la purge que si
/// elle se trouve sous au moins une racine de `racines` dont `racine_existe`
/// est vrai. Une racine (disque externe, dossier reseau) momentanement
/// absente ne doit jamais vider l'historique associe : les entrees qui en
/// dependent sont alors conservees telles quelles, meme si `fichier_existe`
/// est faux pour elles. Une entree hors de toute racine configuree est de
/// meme toujours conservee.
///
/// Fonction pure : l'acces disque est injecte via `racine_existe` et
/// `fichier_existe`.
pub(crate) fn chemins_a_purger(
    entrees: &[PathBuf],
    racines: &[PathBuf],
    racine_existe: &dyn Fn(&Path) -> bool,
    fichier_existe: &dyn Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    // `racine_existe` est un acces disque : on l'evalue une fois par racine,
    // hors de la boucle des entrees. Evalue a l'interieur, il coutait
    // entrees x racines appels (36 000 x 78 au premier demarrage reel).
    let racines_vivantes: Vec<&PathBuf> = racines
        .iter()
        .filter(|racine| racine_existe(racine))
        .collect();

    entrees
        .iter()
        .filter(|entree| {
            let sous_racine_vivante = racines_vivantes
                .iter()
                .any(|racine| entree.starts_with(racine));
            sous_racine_vivante && !fichier_existe(entree)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod chemins_a_purger_tests {
    use super::chemins_a_purger;
    use std::path::PathBuf;

    #[test]
    fn entree_morte_sous_racine_existante_purgee() {
        let entrees = vec![PathBuf::from("C:/fonds/nature/morte.jpg")];
        let racines = vec![PathBuf::from("C:/fonds/nature")];
        let racine_existe = |_: &std::path::Path| true;
        let fichier_existe = |_: &std::path::Path| false;
        let res = chemins_a_purger(&entrees, &racines, &racine_existe, &fichier_existe);
        assert_eq!(res, vec![PathBuf::from("C:/fonds/nature/morte.jpg")]);
    }

    #[test]
    fn entree_vivante_sous_racine_existante_conservee() {
        let entrees = vec![PathBuf::from("C:/fonds/nature/vivante.jpg")];
        let racines = vec![PathBuf::from("C:/fonds/nature")];
        let racine_existe = |_: &std::path::Path| true;
        let fichier_existe = |_: &std::path::Path| true;
        let res = chemins_a_purger(&entrees, &racines, &racine_existe, &fichier_existe);
        assert!(res.is_empty());
    }

    #[test]
    fn entree_morte_sous_racine_absente_conservee_garde_fou() {
        let entrees = vec![PathBuf::from("D:/fonds/externe/morte.jpg")];
        let racines = vec![PathBuf::from("D:/fonds/externe")];
        let racine_existe = |_: &std::path::Path| false;
        let fichier_existe = |_: &std::path::Path| false;
        let res = chemins_a_purger(&entrees, &racines, &racine_existe, &fichier_existe);
        assert!(res.is_empty());
    }

    #[test]
    fn entree_hors_de_toute_racine_conservee_meme_morte() {
        let entrees = vec![PathBuf::from("C:/ailleurs/morte.jpg")];
        let racines = vec![PathBuf::from("C:/fonds/nature")];
        let racine_existe = |_: &std::path::Path| true;
        let fichier_existe = |_: &std::path::Path| false;
        let res = chemins_a_purger(&entrees, &racines, &racine_existe, &fichier_existe);
        assert!(res.is_empty());
    }

    #[test]
    fn racine_existe_evaluee_une_fois_par_racine() {
        // Garde-fou de cout : l'existence d'une racine est un appel disque
        // (is_dir) et ne doit pas etre reevaluee pour chaque entree. Avec
        // 36 000 entrees vues et 78 dossiers configures, l'evaluation dans la
        // boucle faisait jusqu'a 2,8 millions d'appels et pesait 1,6 s au
        // premier demarrage (voir docs/specs/2026-08-15-latence-demarrage-thread-ui.md).
        let entrees: Vec<PathBuf> = (0..500)
            .map(|i| PathBuf::from(format!("C:/fonds/nature/img{i}.jpg")))
            .collect();
        let racines = vec![
            PathBuf::from("C:/fonds/nature"),
            PathBuf::from("D:/fonds/externe"),
        ];
        let appels = std::cell::Cell::new(0usize);
        let racine_existe = |_: &std::path::Path| {
            appels.set(appels.get() + 1);
            true
        };
        let fichier_existe = |_: &std::path::Path| true;
        let res = chemins_a_purger(&entrees, &racines, &racine_existe, &fichier_existe);
        assert!(res.is_empty());
        assert_eq!(appels.get(), racines.len());
    }

    #[test]
    fn listes_vides_renvoie_vide() {
        let entrees: Vec<PathBuf> = Vec::new();
        let racines: Vec<PathBuf> = Vec::new();
        let racine_existe = |_: &std::path::Path| true;
        let fichier_existe = |_: &std::path::Path| true;
        let res = chemins_a_purger(&entrees, &racines, &racine_existe, &fichier_existe);
        assert!(res.is_empty());
    }
}

/// Retire le dossier d'indice `i` de la liste des dossiers et son entree du
/// cache d'images, puis marque `folder_infos` a reconstruire.
///
/// Le drapeau n'est pas un detail : la liste des dossiers est parcourue par
/// des indices issus de `folder_infos` (voir `ordre_dossiers`) mais lit
/// `config.folders`. Tant que le cache n'est pas reconstruit, il porte une
/// entree de plus que la liste reelle et le dernier indice sort des bornes.
/// `refresh()` est asynchrone et leve ce drapeau bien trop tard.
///
/// Indice hors bornes : sans effet, y compris sur le drapeau. Cache d'images
/// plus court que la liste (avant le premier scan) : tolere, seul ce qui
/// existe est retire.
pub(crate) fn retirer_dossier(
    folders: &mut Vec<PathBuf>,
    folder_images: &mut Vec<Vec<PathBuf>>,
    folder_infos_dirty: &mut bool,
    i: usize,
) {
    if i >= folders.len() {
        return;
    }
    folders.remove(i);
    if i < folder_images.len() {
        folder_images.remove(i);
    }
    *folder_infos_dirty = true;
}

#[cfg(test)]
mod tests {
    use super::{ordre_bans, ordre_dossiers, FolderInfo};
    use crate::config::FolderSort;
    use std::path::PathBuf;

    fn fi(chemin: &str, vues: usize, total: usize) -> FolderInfo {
        FolderInfo {
            chemin: chemin.into(),
            vues,
            total,
        }
    }

    #[test]
    fn ordre_dossiers_ajout_preserve_ordre() {
        let infos = vec![fi("alpha", 0, 1), fi("beta", 0, 1), fi("gamma", 0, 1)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "");
        assert_eq!(res, vec![0, 1, 2]);
    }

    #[test]
    fn ordre_dossiers_nom_tri_insensible() {
        let infos = vec![fi("Zebra", 0, 0), fi("apple", 0, 0), fi("Mango", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Nom, "");
        assert_eq!(res, vec![1, 2, 0]);
    }

    #[test]
    fn ordre_dossiers_avancement_decroissant() {
        let infos = vec![fi("a", 2, 4), fi("b", 3, 3), fi("c", 0, 5), fi("d", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Avancement, "");
        assert_eq!(res, vec![1, 0, 2, 3]);
    }

    #[test]
    fn ordre_dossiers_filtre_sous_chaine() {
        let infos = vec![fi("Artist", 0, 0), fi("zebra", 0, 0), fi("Martial", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "art");
        assert_eq!(res, vec![0, 2]);
    }

    #[test]
    fn ordre_dossiers_filtre_vide_tout_passe() {
        let infos = vec![fi("a", 0, 0), fi("b", 0, 0), fi("c", 0, 0)];
        let res = ordre_dossiers(&infos, FolderSort::Ajout, "");
        assert_eq!(res.len(), 3);
    }

    #[test]
    fn ordre_dossiers_indices_originaux_preservation() {
        let infos = vec![fi("Zebra", 0, 0), fi("Apple", 0, 0), fi("Mango", 0, 0)];
        let reference = ["Zebra", "Apple", "Mango"];
        let ordre = ordre_dossiers(&infos, FolderSort::Nom, "");
        let premier_idx = ordre[0];
        assert_eq!(reference[premier_idx], "Apple");
    }

    // --- ordre_bans ---

    #[test]
    fn ordre_bans_liste_vide() {
        let banned: Vec<PathBuf> = vec![];
        assert_eq!(ordre_bans(&banned), Vec::<usize>::new());
    }

    #[test]
    fn ordre_bans_tri_alphabetique_insensible_casse() {
        let banned = vec![
            PathBuf::from("C:/images/Zebra.jpg"),
            PathBuf::from("C:/images/apple.jpg"),
            PathBuf::from("C:/images/Mango.jpg"),
        ];
        // attendu : apple < mango < zebra (insensible a la casse)
        assert_eq!(ordre_bans(&banned), vec![1, 2, 0]);
    }

    #[test]
    fn ordre_bans_indices_pointent_vers_elements_originaux() {
        let banned = vec![
            PathBuf::from("C:/z/zz.jpg"),
            PathBuf::from("C:/a/aa.jpg"),
            PathBuf::from("C:/m/mm.jpg"),
        ];
        let reference = ["C:/z/zz.jpg", "C:/a/aa.jpg", "C:/m/mm.jpg"];
        let ordre = ordre_bans(&banned);
        // premier element trie doit pointer vers "C:/a/aa.jpg"
        assert_eq!(reference[ordre[0]], "C:/a/aa.jpg");
        // dernier element trie doit pointer vers "C:/z/zz.jpg"
        assert_eq!(reference[ordre[2]], "C:/z/zz.jpg");
    }

    #[test]
    fn ordre_bans_element_unique() {
        let banned = vec![PathBuf::from("C:/images/seul.jpg")];
        assert_eq!(ordre_bans(&banned), vec![0]);
    }

    #[test]
    fn ordre_bans_preserve_tous_les_indices() {
        let banned = vec![
            PathBuf::from("C:/c.jpg"),
            PathBuf::from("C:/b.jpg"),
            PathBuf::from("C:/a.jpg"),
        ];
        let ordre = ordre_bans(&banned);
        // tous les indices 0, 1, 2 doivent etre presents exactement une fois
        let mut tri = ordre.clone();
        tri.sort();
        assert_eq!(tri, vec![0, 1, 2]);
    }
}

#[cfg(test)]
mod tests_retirer_dossier {
    use super::retirer_dossier;
    use std::path::PathBuf;

    fn fixture() -> (Vec<PathBuf>, Vec<Vec<PathBuf>>) {
        let folders = vec![
            PathBuf::from("C:/a"),
            PathBuf::from("C:/b"),
            PathBuf::from("C:/c"),
        ];
        let folder_images = vec![
            vec![PathBuf::from("C:/a/1.jpg")],
            vec![PathBuf::from("C:/b/1.jpg")],
            vec![PathBuf::from("C:/c/1.jpg")],
        ];
        (folders, folder_images)
    }

    #[test]
    fn retirer_signale_le_cache_folder_infos_a_reconstruire() {
        // Coeur de la regression : sans ce drapeau, folder_infos garde une
        // entree de trop, `ordre_dossiers` rend un indice hors bornes et la
        // liste des dossiers panique a la frame suivante.
        let (mut folders, mut folder_images) = fixture();
        let mut dirty = false;
        retirer_dossier(&mut folders, &mut folder_images, &mut dirty, 1);
        assert!(dirty);
    }

    #[test]
    fn retirer_garde_le_cache_images_aligne_sur_les_dossiers() {
        let (mut folders, mut folder_images) = fixture();
        let mut dirty = false;
        retirer_dossier(&mut folders, &mut folder_images, &mut dirty, 1);
        assert_eq!(folders, vec![PathBuf::from("C:/a"), PathBuf::from("C:/c")]);
        assert_eq!(folder_images.len(), folders.len());
        assert_eq!(folder_images[1], vec![PathBuf::from("C:/c/1.jpg")]);
    }

    #[test]
    fn retirer_un_indice_hors_bornes_ne_touche_a_rien() {
        let (mut folders, mut folder_images) = fixture();
        let mut dirty = false;
        retirer_dossier(&mut folders, &mut folder_images, &mut dirty, 7);
        assert_eq!(folders.len(), 3);
        assert_eq!(folder_images.len(), 3);
        assert!(!dirty);
    }

    #[test]
    fn retirer_tolere_un_cache_images_plus_court_que_les_dossiers() {
        // Avant le premier scan, folder_images est vide : retirer un dossier
        // ne doit pas paniquer pour autant.
        let (mut folders, _) = fixture();
        let mut folder_images: Vec<Vec<PathBuf>> = Vec::new();
        let mut dirty = false;
        retirer_dossier(&mut folders, &mut folder_images, &mut dirty, 2);
        assert_eq!(folders.len(), 2);
        assert!(folder_images.is_empty());
        assert!(dirty);
    }
}
