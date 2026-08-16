//! Calcul pur du (re)scan des dossiers et des purges des listes persistantes.
//!
//! Separe du reste de `App::refresh()` (docs/specs/2026-08-15-latence-demarrage-thread-ui.md,
//! lot 1) pour permettre au lot 2 d'executer ce calcul hors du thread UI :
//! aucun acces au disque n'est fait en dur ici, tout est injecte, comme
//! `folders::chemins_a_purger`. Aucun thread n'est cree dans ce module.

use crate::diag;
use crate::folders;
use crate::scanner::scan_folders;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Donnees d'entree du calcul de refresh, extraites de `App` par valeur.
/// Ne contient que des types `Send` (PathBuf/HashSet/bool) : le lot 2 les
/// enverra a travers un canal vers le thread de calcul.
pub(crate) struct EntreesRefresh {
    pub(crate) folders: Vec<PathBuf>,
    pub(crate) recursive: bool,
    pub(crate) banned: Vec<PathBuf>,
    pub(crate) seen: HashSet<PathBuf>,
    pub(crate) unreadable: HashSet<PathBuf>,
}

/// Resultat du calcul de refresh, a appliquer telle quelle sur `App`.
pub(crate) struct ResultatRefresh {
    pub(crate) folder_images: Vec<Vec<PathBuf>>,
    pub(crate) banned_purge: Vec<PathBuf>,
    pub(crate) seen_purge: Vec<PathBuf>,
    pub(crate) unreadable_purge: Vec<PathBuf>,
    pub(crate) unseen: Vec<PathBuf>,
    pub(crate) total: usize,
}

/// (Re)scanne les dossiers et calcule les purges, acces disque injecte.
///
/// Fonction pure (au sens de `folders::chemins_a_purger`) : `scan`,
/// `racine_existe` et `fichier_existe` sont les seuls points d'acces au
/// disque, ce qui la rend testable sans toucher au systeme de fichiers.
pub(crate) fn calculer_avec(
    entrees: &EntreesRefresh,
    scan: &dyn Fn(&Path, bool) -> Vec<PathBuf>,
    racine_existe: &dyn Fn(&Path) -> bool,
    fichier_existe: &dyn Fn(&Path) -> bool,
) -> ResultatRefresh {
    // Instrumentation phase 1 du chantier
    // docs/specs/2026-08-15-latence-demarrage-thread-ui.md : la campagne de
    // mesure a impute 96 pour cent du gel de mise en route a refresh(), sans
    // dire lequel de ses deux travaux lourds coute -- le scan des dossiers,
    // ou les purges qui font un exists() par chemin persiste. Les correctifs
    // possibles etant opposes, on decoupe avant de choisir.
    diag::mesure_reinit();
    let t_refresh = std::time::Instant::now();

    // Scan par dossier : conserve la correspondance pour le compteur UI.
    // On ecarte les bannies et les illisibles : elles ne comptent ni dans le
    // total affiche, ni dans la rotation. Un dossier dont il ne reste que des
    // illisibles atteint donc bien "epuise" au lieu de rester bloque.
    let mut all: Vec<PathBuf> = Vec::new();
    let t = std::time::Instant::now();
    let folder_images: Vec<Vec<PathBuf>> = entrees
        .folders
        .iter()
        .map(|folder| {
            let imgs: Vec<PathBuf> = scan(folder, entrees.recursive)
                .into_iter()
                .filter(|p| !entrees.banned.contains(p) && !entrees.unreadable.contains(p))
                .collect();
            all.extend(imgs.iter().cloned());
            imgs
        })
        .collect();
    diag::compter("scan_dossiers", t);

    // Purge des chemins disparus dans les trois listes persistantes (bannies,
    // vues, illisibles). Garde-fou disque debranche : une entree n'est retiree
    // que si sa racine configuree est encore presente sur le disque ; une
    // racine momentanement absente (disque externe debranche) laisse ses
    // entrees intactes, voir folders::chemins_a_purger.
    let racines = &entrees.folders;

    let t = std::time::Instant::now();
    let banned_purge =
        folders::chemins_a_purger(&entrees.banned, racines, racine_existe, fichier_existe);
    diag::compter("purge_banned", t);

    let t = std::time::Instant::now();
    let seen_vec: Vec<PathBuf> = entrees.seen.iter().cloned().collect();
    let seen_purge = folders::chemins_a_purger(&seen_vec, racines, racine_existe, fichier_existe);
    diag::compter("purge_seen", t);

    let t = std::time::Instant::now();
    let unreadable_vec: Vec<PathBuf> = entrees.unreadable.iter().cloned().collect();
    let unreadable_purge =
        folders::chemins_a_purger(&unreadable_vec, racines, racine_existe, fichier_existe);
    diag::compter("purge_unreadable", t);

    let nb_banned = banned_purge.len();
    let nb_seen = seen_purge.len();
    let nb_unreadable = unreadable_purge.len();
    if nb_banned + nb_seen + nb_unreadable > 0 {
        diag::log(&format!(
            "purge refresh: {nb_banned} bannies, {nb_seen} vues, {nb_unreadable} illisibles"
        ));
    }

    // Images encore a voir = scannees, non vues. Calcule a partir de
    // entrees.seen AVANT les purges : equivalent au calcul apres purge, car
    // toute entree purgee designe un fichier absent du disque, elle ne peut
    // donc pas figurer dans le resultat du scan (qui ne contient que des
    // fichiers presents).
    let t = std::time::Instant::now();
    let unseen: Vec<PathBuf> = all
        .iter()
        .filter(|p| !entrees.seen.contains(*p))
        .cloned()
        .collect();
    let total = all.len();
    let remaining = unseen.len();
    diag::compter("playlist", t);
    diag::log(&format!("refresh: {total} medias, {remaining} non vus"));

    diag::log_mesures("refresh", t_refresh.elapsed().as_micros());

    ResultatRefresh {
        folder_images,
        banned_purge,
        seen_purge,
        unreadable_purge,
        unseen,
        total,
    }
}

/// Enveloppe de `calculer_avec` avec le vrai disque.
pub(crate) fn calculer(entrees: &EntreesRefresh) -> ResultatRefresh {
    calculer_avec(
        entrees,
        &|dossier, rec| scan_folders(&[dossier.to_path_buf()], rec),
        &|p| p.is_dir(),
        &|p| p.exists(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entrees(
        folders: Vec<&str>,
        recursive: bool,
        banned: Vec<&str>,
        seen: Vec<&str>,
        unreadable: Vec<&str>,
    ) -> EntreesRefresh {
        EntreesRefresh {
            folders: folders.into_iter().map(PathBuf::from).collect(),
            recursive,
            banned: banned.into_iter().map(PathBuf::from).collect(),
            seen: seen.into_iter().map(PathBuf::from).collect(),
            unreadable: unreadable.into_iter().map(PathBuf::from).collect(),
        }
    }

    #[test]
    fn folder_images_exclut_bannies_et_illisibles_parallele_aux_dossiers() {
        let e = entrees(
            vec!["C:/a", "C:/b"],
            false,
            vec!["C:/a/banni.jpg"],
            vec![],
            vec!["C:/b/illisible.jpg"],
        );
        let scan = |dossier: &Path, _rec: bool| -> Vec<PathBuf> {
            if dossier == Path::new("C:/a") {
                vec![
                    PathBuf::from("C:/a/banni.jpg"),
                    PathBuf::from("C:/a/bon.jpg"),
                ]
            } else {
                vec![
                    PathBuf::from("C:/b/illisible.jpg"),
                    PathBuf::from("C:/b/bon2.jpg"),
                ]
            }
        };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(r.folder_images.len(), 2);
        assert_eq!(r.folder_images[0], vec![PathBuf::from("C:/a/bon.jpg")]);
        assert_eq!(r.folder_images[1], vec![PathBuf::from("C:/b/bon2.jpg")]);
    }

    #[test]
    fn total_et_unseen_excluent_les_vues() {
        let e = entrees(vec!["C:/a"], false, vec![], vec!["C:/a/vue.jpg"], vec![]);
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> {
            vec![
                PathBuf::from("C:/a/vue.jpg"),
                PathBuf::from("C:/a/nonvue.jpg"),
            ]
        };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(r.total, 2);
        assert_eq!(r.unseen, vec![PathBuf::from("C:/a/nonvue.jpg")]);
    }

    #[test]
    fn entree_morte_sous_racine_existante_proposee_dans_les_trois_purges() {
        let e = entrees(
            vec!["C:/a"],
            false,
            vec!["C:/a/morte.jpg"],
            vec!["C:/a/morte.jpg"],
            vec!["C:/a/morte.jpg"],
        );
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> { vec![] };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| false);
        assert_eq!(r.banned_purge, vec![PathBuf::from("C:/a/morte.jpg")]);
        assert_eq!(r.seen_purge, vec![PathBuf::from("C:/a/morte.jpg")]);
        assert_eq!(r.unreadable_purge, vec![PathBuf::from("C:/a/morte.jpg")]);
    }

    #[test]
    fn racine_absente_aucune_purge_meme_si_fichier_absent() {
        let e = entrees(
            vec!["D:/externe"],
            false,
            vec!["D:/externe/x.jpg"],
            vec!["D:/externe/x.jpg"],
            vec!["D:/externe/x.jpg"],
        );
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> { vec![] };
        let r = calculer_avec(&e, &scan, &|_| false, &|_| false);
        assert!(r.banned_purge.is_empty());
        assert!(r.seen_purge.is_empty());
        assert!(r.unreadable_purge.is_empty());
    }

    #[test]
    fn resultat_identique_que_l_entree_purgee_soit_vue_ou_non() {
        // Une vue morte purgee ne doit pas se retrouver dans unseen : elle
        // n'a de toute facon jamais pu apparaitre dans le scan (fichier absent).
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> { vec![PathBuf::from("C:/a/vivante.jpg")] };

        let e_vue = entrees(vec!["C:/a"], false, vec![], vec!["C:/a/morte.jpg"], vec![]);
        let r_vue = calculer_avec(&e_vue, &scan, &|_| true, &|p| {
            p != Path::new("C:/a/morte.jpg")
        });

        let e_non_vue = entrees(vec!["C:/a"], false, vec![], vec![], vec![]);
        let r_non_vue = calculer_avec(&e_non_vue, &scan, &|_| true, &|p| {
            p != Path::new("C:/a/morte.jpg")
        });

        assert_eq!(r_vue.unseen, r_non_vue.unseen);
        assert_eq!(r_vue.unseen, vec![PathBuf::from("C:/a/vivante.jpg")]);
    }

    #[test]
    fn listes_vides_resultat_vide_sans_panique() {
        let e = entrees(vec![], false, vec![], vec![], vec![]);
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> { vec![] };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert!(r.folder_images.is_empty());
        assert!(r.banned_purge.is_empty());
        assert!(r.seen_purge.is_empty());
        assert!(r.unreadable_purge.is_empty());
        assert!(r.unseen.is_empty());
        assert_eq!(r.total, 0);
    }
}
