//! Calcul pur du (re)scan des dossiers et des purges des listes persistantes.
//!
//! Separe du reste de `App::refresh()` (docs/archive/specs/2026-08-15-latence-demarrage-thread-ui.md,
//! lot 1) pour permettre au lot 2 d'executer ce calcul hors du thread UI :
//! aucun acces au disque n'est fait en dur ici, tout est injecte, comme
//! `folders::chemins_a_purger`. Aucun thread n'est cree dans ce module.

use crate::diag;
use crate::favoris;
use crate::folders;
use crate::scanner::scan_folders;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

/// Donnees d'entree du calcul de refresh, extraites de `App` par valeur.
/// Ne contient que des types `Send` (PathBuf/HashSet/bool) : le lot 2 les
/// enverra a travers un canal vers le thread de calcul.
pub(crate) struct EntreesRefresh {
    pub(crate) folders: Vec<PathBuf>,
    pub(crate) recursive: bool,
    pub(crate) banned: Vec<PathBuf>,
    pub(crate) seen: HashSet<PathBuf>,
    pub(crate) unreadable: HashSet<PathBuf>,
    /// Liste globale des favoris (voir `State::favoris`), copiee par valeur
    /// pour traverser le canal vers le thread de calcul, comme les autres
    /// champs de cette structure.
    pub(crate) favoris: Vec<PathBuf>,
    /// Profil virtuel "Favoris" actif (voir `Config::favoris_actif`) : quand
    /// vrai, `calculer_avec` ignore le scan des dossiers et construit sa
    /// source depuis `favoris` au lieu de `folders`.
    pub(crate) favoris_actif: bool,
    /// Mode « hors favoris » : scan du profil réel, chemins de `favoris` exclus.
    /// Ignoré si `favoris_actif` (la branche Favoris gagne).
    pub(crate) hors_favoris_actif: bool,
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
    // docs/archive/specs/2026-08-15-latence-demarrage-thread-ui.md : la campagne de
    // mesure a impute 96 pour cent du gel de mise en route a refresh(), sans
    // dire lequel de ses deux travaux lourds coute -- le scan des dossiers,
    // ou les purges qui font un exists() par chemin persiste. Les correctifs
    // possibles etant opposes, on decoupe avant de choisir.
    diag::mesure_reinit();
    let t_refresh = std::time::Instant::now();

    // Mode favoris (Config::favoris_actif) : la source de la rotation est la
    // liste globale des favoris, pas le scan des dossiers -- aucun appel a
    // `scan` dans cette branche, c'est le gain principal du mode (voir
    // favoris::source_playlist). `entrees.seen` est ignore volontairement
    // (regle documentee dans src/favoris.rs) : un favori deja vu doit quand
    // meme etre repropose.
    let (folder_images, unseen, total): (Vec<Vec<PathBuf>>, Vec<PathBuf>, usize) =
        if entrees.favoris_actif {
            let t = std::time::Instant::now();
            let source = favoris::source_playlist(
                &entrees.favoris,
                &entrees.banned,
                &entrees.unreadable,
                fichier_existe,
            );
            diag::compter("source_favoris", t);
            let folder_images = favoris::attribuer_par_dossier(&source, &entrees.folders);
            let total = source.len();
            (folder_images, source, total)
        } else {
            // Scan par dossier : conserve la correspondance pour le compteur
            // UI. On ecarte les bannies et les illisibles : elles ne comptent
            // ni dans le total affiche, ni dans la rotation. Un dossier dont
            // il ne reste que des illisibles atteint donc bien "epuise" au
            // lieu de rester bloque.
            let mut all: Vec<PathBuf> = Vec::new();
            let t = std::time::Instant::now();
            // Ensembles et non listes : un `Vec::contains` par media coutait
            // medias x favoris comparaisons (61 500 x 5 400, un coeur occupe
            // plus de 20 s a chaque scan).
            let banned: HashSet<&PathBuf> = entrees.banned.iter().collect();
            let favoris: HashSet<&PathBuf> = if entrees.hors_favoris_actif {
                entrees.favoris.iter().collect()
            } else {
                HashSet::new()
            };
            let folder_images: Vec<Vec<PathBuf>> = entrees
                .folders
                .iter()
                .map(|folder| {
                    let imgs: Vec<PathBuf> = scan(folder, entrees.recursive)
                        .into_iter()
                        .filter(|p| !banned.contains(p) && !entrees.unreadable.contains(p))
                        .filter(|p| !favoris.contains(p))
                        .collect();
                    all.extend(imgs.iter().cloned());
                    imgs
                })
                .collect();
            diag::compter("scan_dossiers", t);

            // Images encore a voir = scannees, non vues.
            let t = std::time::Instant::now();
            let unseen: Vec<PathBuf> = all
                .iter()
                .filter(|p| !entrees.seen.contains(*p))
                .cloned()
                .collect();
            let total = all.len();
            diag::compter("playlist", t);
            (folder_images, unseen, total)
        };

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

    // Note purges : calculees sur entrees.seen/entrees.folders AVANT tout
    // filtrage, dans les deux modes -- une entree purgee designe un fichier
    // absent du disque, elle ne peut donc pas figurer dans le resultat du
    // scan (qui ne contient que des fichiers presents) ni dans la source
    // favoris (filtree par fichier_existe).
    let remaining = unseen.len();
    if entrees.favoris_actif {
        diag::log(&format!(
            "refresh (mode favoris): {total} favoris retenus pour la rotation"
        ));
    } else {
        diag::log(&format!("refresh: {total} medias, {remaining} non vus"));
    }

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

/// Lance `calculer` dans un thread de travail nomme "refresh" et renvoie le
/// canal de reception du resultat, etiquete par le numero de generation fourni
/// (lot 2, docs/archive/specs/2026-08-15-latence-demarrage-thread-ui.md) : `refresh()`
/// ne bloque plus le thread UI, elle arme ce thread et retourne aussitot.
///
/// `generation` permet a l'appelant de reconnaitre un resultat perime : une
/// nouvelle demande de scan pendant qu'un scan est deja en cours remplace
/// simplement le `Receiver` courant, le resultat de l'ancien scan arrivera
/// quand meme sur son propre canal mais sera ignore (voir `resultat_utilisable`).
pub(crate) fn lancer(entrees: EntreesRefresh, generation: u64) -> Receiver<(u64, ResultatRefresh)> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("refresh".to_owned())
        .spawn(move || {
            let resultat = calculer(&entrees);
            // Un send qui echoue signifie que le recepteur a ete abandonne
            // (App a lance un scan plus recent et a remplace son Receiver, ou
            // s'est fermee) : c'est le cas normal d'une demande superseedee,
            // rien a signaler.
            let _ = tx.send((generation, resultat));
        })
        .expect("echec de creation du thread refresh");
    rx
}

/// Vrai seulement si le resultat recu porte la generation attendue.
///
/// Une demande de scan pendant qu'un scan est deja en cours remplace le
/// `Receiver` courant sans annuler le thread deja lance : son resultat, quand
/// il arrive, doit etre reconnu comme perime plutot qu'applique sur un etat
/// qui a change entre-temps.
pub(crate) fn resultat_utilisable(generation_resultat: u64, generation_courante: u64) -> bool {
    generation_resultat == generation_courante
}

/// Ce qu'une bascule "Demarrer" doit faire du scan, selon l'etat courant.
pub(crate) enum DemarrageBascule {
    /// Playlist deja chargee : rien a attendre, on pose les fonds tout de suite.
    Immediat,
    /// Playlist vide mais un scan est deja en vol (pre-chauffage du lancement,
    /// ou clic pendant un scan) : il faut attendre SON resultat, surtout pas en
    /// relancer un second qui doublerait l'attente.
    AttendreScanEnCours,
    /// Playlist vide et aucun scan en vol : il faut en armer un.
    LancerScan,
}

/// Decide ce qu'une bascule "Demarrer" doit faire du scan.
///
/// Le cas `AttendreScanEnCours` est la raison d'etre du pre-chauffage au
/// lancement de l'application : sans lui, un clic arrivant avant la fin du scan
/// pre-chauffe en declencherait un deuxieme depuis zero et l'utilisateur
/// attendrait deux scans au lieu d'un.
pub(crate) fn decider_demarrage(playlist_chargee: bool, scan_en_vol: bool) -> DemarrageBascule {
    if playlist_chargee {
        DemarrageBascule::Immediat
    } else if scan_en_vol {
        DemarrageBascule::AttendreScanEnCours
    } else {
        DemarrageBascule::LancerScan
    }
}

/// Retire de `unseen` les chemins presents dans `seen`.
///
/// Le calcul travaille sur un clone de `seen` pris au lancement du scan
/// (thread de fond) ; une image vue par l'utilisateur PENDANT le scan (via
/// Fond suivant, par exemple) entre alors dans `App::seen` sans que le
/// resultat en tienne compte. Sans ce filtrage applique a la reception, cette
/// image reviendrait dans la playlist alors qu'elle vient d'etre vue.
pub(crate) fn filtrer_unseen(unseen: Vec<PathBuf>, seen: &HashSet<PathBuf>) -> Vec<PathBuf> {
    unseen.into_iter().filter(|p| !seen.contains(p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fabrique pour le mode normal : favoris vides, mode favoris inactif.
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
            favoris: Vec::new(),
            favoris_actif: false,
            hors_favoris_actif: false,
        }
    }

    /// Fabrique pour le mode favoris : memes listes que `entrees`, plus la
    /// liste globale des favoris et le mode actif.
    fn entrees_favoris(
        folders: Vec<&str>,
        banned: Vec<&str>,
        seen: Vec<&str>,
        unreadable: Vec<&str>,
        favoris: Vec<&str>,
    ) -> EntreesRefresh {
        EntreesRefresh {
            favoris: favoris.into_iter().map(PathBuf::from).collect(),
            favoris_actif: true,
            ..entrees(folders, false, banned, seen, unreadable)
        }
    }

    fn entrees_hors_favoris(
        folders: Vec<&str>,
        banned: Vec<&str>,
        seen: Vec<&str>,
        unreadable: Vec<&str>,
        favoris: Vec<&str>,
    ) -> EntreesRefresh {
        EntreesRefresh {
            favoris: favoris.into_iter().map(PathBuf::from).collect(),
            hors_favoris_actif: true,
            ..entrees(folders, false, banned, seen, unreadable)
        }
    }

    #[test]
    fn mode_hors_favoris_ecarte_les_chemins_deja_favoris() {
        let e = entrees_hors_favoris(vec!["C:/a"], vec![], vec![], vec![], vec!["C:/a/fav.jpg"]);
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> {
            vec![
                PathBuf::from("C:/a/fav.jpg"),
                PathBuf::from("C:/a/libre.jpg"),
            ]
        };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(r.total, 1);
        assert_eq!(r.unseen, vec![PathBuf::from("C:/a/libre.jpg")]);
        assert_eq!(r.folder_images, vec![vec![PathBuf::from("C:/a/libre.jpg")]]);
    }

    #[test]
    fn mode_hors_favoris_respecte_seen() {
        let e = entrees_hors_favoris(vec!["C:/a"], vec![], vec!["C:/a/vue.jpg"], vec![], vec![]);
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
    fn mode_favoris_gagne_si_les_deux_flags() {
        let mut e = entrees_favoris(vec!["C:/a"], vec![], vec![], vec![], vec!["C:/fav/x.jpg"]);
        e.hors_favoris_actif = true;
        let appels = std::cell::Cell::new(0usize);
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> {
            appels.set(appels.get() + 1);
            vec![PathBuf::from("C:/a/sentinelle.jpg")]
        };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(appels.get(), 0);
        assert_eq!(r.unseen, vec![PathBuf::from("C:/fav/x.jpg")]);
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

    // --- resultat_utilisable ---

    #[test]
    fn resultat_utilisable_vrai_si_generations_egales() {
        assert!(resultat_utilisable(3, 3));
    }

    #[test]
    fn resultat_utilisable_faux_si_generations_differentes() {
        assert!(!resultat_utilisable(2, 3));
    }

    // --- decider_demarrage ---

    #[test]
    fn demarrage_playlist_chargee_est_immediat() {
        assert!(matches!(
            decider_demarrage(true, false),
            DemarrageBascule::Immediat
        ));
    }

    #[test]
    fn demarrage_playlist_vide_sans_scan_lance_un_scan() {
        assert!(matches!(
            decider_demarrage(false, false),
            DemarrageBascule::LancerScan
        ));
    }

    #[test]
    fn demarrage_playlist_vide_avec_scan_en_vol_attend_au_lieu_de_relancer() {
        // Cas du pre-chauffage : relancer ici ferait attendre deux scans.
        assert!(matches!(
            decider_demarrage(false, true),
            DemarrageBascule::AttendreScanEnCours
        ));
    }

    #[test]
    fn demarrage_playlist_chargee_pendant_un_scan_reste_immediat() {
        // Rafraichir clique alors qu'une playlist est deja en place : la
        // bascule ne doit pas attendre ce scan pour poser un fond.
        assert!(matches!(
            decider_demarrage(true, true),
            DemarrageBascule::Immediat
        ));
    }

    // --- filtrer_unseen ---

    #[test]
    fn filtrer_unseen_retire_une_entree_vue_garde_les_autres() {
        let unseen = vec![
            PathBuf::from("C:/a/vue.jpg"),
            PathBuf::from("C:/a/nonvue.jpg"),
        ];
        let mut seen = HashSet::new();
        seen.insert(PathBuf::from("C:/a/vue.jpg"));
        let r = filtrer_unseen(unseen, &seen);
        assert_eq!(r, vec![PathBuf::from("C:/a/nonvue.jpg")]);
    }

    #[test]
    fn filtrer_unseen_liste_vide_sans_panique() {
        let seen = HashSet::new();
        let r = filtrer_unseen(vec![], &seen);
        assert!(r.is_empty());
    }

    // --- mode favoris (calculer_avec) ---

    #[test]
    fn mode_favoris_scan_jamais_appele() {
        let e = entrees_favoris(vec!["C:/a"], vec![], vec![], vec![], vec!["C:/fav/x.jpg"]);
        let appels = std::cell::Cell::new(0usize);
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> {
            appels.set(appels.get() + 1);
            vec![PathBuf::from("C:/scan/sentinelle.jpg")]
        };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(appels.get(), 0);
        assert!(!r.unseen.contains(&PathBuf::from("C:/scan/sentinelle.jpg")));
    }

    #[test]
    fn mode_favoris_favori_deja_vu_reste_dans_unseen() {
        // Difference de fond avec le mode normal : en mode favoris, seen est
        // ignore, sinon un favori (presque toujours deja vu) rendrait la
        // playlist vide d'emblee.
        let e = entrees_favoris(
            vec!["C:/a"],
            vec![],
            vec!["C:/fav/x.jpg"],
            vec![],
            vec!["C:/fav/x.jpg"],
        );
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> { vec![] };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(r.unseen, vec![PathBuf::from("C:/fav/x.jpg")]);
        assert_eq!(r.total, 1);
    }

    #[test]
    fn mode_favoris_ecarte_banni_illisible_et_absent() {
        let e = entrees_favoris(
            vec!["C:/a"],
            vec!["C:/fav/banni.jpg"],
            vec![],
            vec!["C:/fav/illisible.jpg"],
            vec![
                "C:/fav/banni.jpg",
                "C:/fav/illisible.jpg",
                "C:/fav/absent.jpg",
                "C:/fav/bon.jpg",
            ],
        );
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> { vec![] };
        let existe = |p: &Path| p != Path::new("C:/fav/absent.jpg");
        let r = calculer_avec(&e, &scan, &|_| true, &existe);
        assert_eq!(r.unseen, vec![PathBuf::from("C:/fav/bon.jpg")]);
        assert_eq!(r.total, 1);
    }

    #[test]
    fn mode_favoris_folder_images_parallele_a_folders_et_rattache_le_bon_dossier() {
        let e = entrees_favoris(
            vec!["C:/a", "C:/b"],
            vec![],
            vec![],
            vec![],
            vec!["C:/b/x.jpg"],
        );
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> { vec![] };
        let r = calculer_avec(&e, &scan, &|_| true, &|_| true);
        assert_eq!(r.folder_images.len(), 2);
        assert_eq!(r.folder_images[0], Vec::<PathBuf>::new());
        assert_eq!(r.folder_images[1], vec![PathBuf::from("C:/b/x.jpg")]);
    }

    #[test]
    fn mode_favoris_purges_identiques_au_mode_normal_sur_memes_donnees() {
        let e_favoris = entrees_favoris(
            vec!["C:/a"],
            vec!["C:/a/morte.jpg"],
            vec!["C:/a/morte.jpg"],
            vec!["C:/a/morte.jpg"],
            vec![],
        );
        let e_normal = entrees(
            vec!["C:/a"],
            false,
            vec!["C:/a/morte.jpg"],
            vec!["C:/a/morte.jpg"],
            vec!["C:/a/morte.jpg"],
        );
        let scan = |_: &Path, _: bool| -> Vec<PathBuf> { vec![] };
        let r_favoris = calculer_avec(&e_favoris, &scan, &|_| true, &|_| false);
        let r_normal = calculer_avec(&e_normal, &scan, &|_| true, &|_| false);
        assert_eq!(r_favoris.banned_purge, r_normal.banned_purge);
        assert_eq!(r_favoris.seen_purge, r_normal.seen_purge);
        assert_eq!(r_favoris.unreadable_purge, r_normal.unreadable_purge);
        assert_eq!(
            r_favoris.banned_purge,
            vec![PathBuf::from("C:/a/morte.jpg")]
        );
    }

    #[test]
    fn mode_normal_favoris_non_vides_sans_effet() {
        // Non-regression : favoris_actif faux, une liste de favoris non vide
        // n'a aucun effet sur le resultat.
        let mut e = entrees(vec!["C:/a"], false, vec![], vec!["C:/a/vue.jpg"], vec![]);
        e.favoris = vec![PathBuf::from("C:/fav/x.jpg")];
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

    // --- lancer ---

    #[test]
    fn lancer_dossiers_vides_recoit_generation_et_total_zero() {
        let e = entrees(vec![], false, vec![], vec![], vec![]);
        let rx = lancer(e, 42);
        let (generation, resultat) = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("le thread refresh doit envoyer un resultat");
        assert_eq!(generation, 42);
        assert_eq!(resultat.total, 0);
    }
}
