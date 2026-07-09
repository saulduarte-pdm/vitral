use crate::config::FolderSort;
use std::path::PathBuf;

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
    let mut keyed: Vec<(usize, String)> = banned
        .iter()
        .enumerate()
        .map(|(i, p)| (i, p.to_string_lossy().to_lowercase()))
        .collect();
    keyed.sort_by(|(_, a), (_, b)| a.cmp(b));
    keyed.into_iter().map(|(i, _)| i).collect()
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
