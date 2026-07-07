use crate::config::FolderSort;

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

#[cfg(test)]
mod tests {
    use super::{ordre_dossiers, FolderInfo};
    use crate::config::FolderSort;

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
}
