//! Amorce persistee : poser les premiers fonds sans attendre le scan.
//!
//! Calcule quels chemins persister comme amorce a chaque rotation, et comment
//! les reutiliser au demarrage suivant pour poser un fond avant meme que le
//! scan des dossiers ne soit termine. Voir
//! docs/archive/specs/2026-08-16-amorce-persistee-premiers-fonds.md pour la
//! conception complete. Ce module ne fait aucun cablage dans `App` : il ne
//! contient que du calcul pur, teste sans acces disque (comme `refresh` et
//! `rotation`). Le cablage (appel a chaque rotation depuis `App::persist_state`,
//! pose au demarrage depuis `App::executer_bascule`) vit dans `main.rs` et
//! `app_update.rs`.

use crate::scanner::{self, Playlist};
use std::path::{Path, PathBuf};

/// Calcule l'amorce a persister a partir de la playlist courante : au plus
/// `nb_ecrans` chemins, pris via `Playlist::apercu` (donc sans consommer le
/// curseur de la playlist reelle).
///
/// N'accepte que les images (jamais de video) : une video en amorce
/// declencherait le lancement de mpv au demarrage suivant, dont le cout est
/// exactement ce que l'amorce cherche a eviter (voir la spec, section
/// "Points a trancher a l'implementation").
///
/// Appelee par `App::persist_state` a chaque rotation (voir `doit_recalculer`
/// pour la condition qui protege l'amorce deja persistee quand aucune
/// playlist n'est chargee).
pub(crate) fn calculer(playlist: &Playlist, nb_ecrans: usize) -> Vec<PathBuf> {
    playlist.apercu(nb_ecrans, &|p| !scanner::is_video(p))
}

/// Associe les chemins d'une amorce persistee aux ecrans disponibles au
/// demarrage, en gardant les ecrans sans trou : un chemin inutilisable
/// (fichier disparu, ou video ecrite par une version anterieure de l'amorce)
/// est saute silencieusement et l'ecran recoit le chemin utilisable suivant.
///
/// `ecrans` est pris dans l'ordre donne par l'appelant : cette fonction ne
/// juge pas de la validite des indices d'ecran, seulement de celle des
/// chemins. Ni `ecrans` ni `amorce` n'ont besoin d'etre de la meme longueur
/// (le nombre d'ecrans varie entre deux sessions) : le lot s'arrete des que
/// l'un des deux est epuise.
///
/// Appelee par `App::executer_bascule` sur la branche "Demarrer" quand la
/// playlist est vide, pour poser un premier lot de fonds sans attendre le
/// scan (voir `demarrage_apres_scan` pour la suite de la decision).
pub(crate) fn lot_utilisable(
    amorce: &[PathBuf],
    ecrans: &[usize],
    fichier_existe: &dyn Fn(&Path) -> bool,
) -> Vec<(usize, PathBuf)> {
    let mut vus = std::collections::HashSet::new();
    amorce
        .iter()
        .filter(|p| fichier_existe(p) && !scanner::is_video(p) && vus.insert((*p).clone()))
        .cloned()
        .zip(ecrans.iter().copied())
        .map(|(chemin, ecran)| (ecran, chemin))
        .collect()
}

/// Decide si `App::persist_state` doit recalculer l'amorce a partir de la
/// playlist courante.
///
/// Vrai seulement quand une playlist est chargee. `persist_state` est aussi
/// appelee alors qu'aucune playlist n'est chargee (au demarrage, et par la
/// pose de l'amorce elle-meme au demarrage suivant) : recalculer dans ce cas
/// remplacerait l'amorce persistee -- celle dont on a justement besoin pour
/// poser un fond avant le prochain scan -- par une liste vide. Quand la
/// playlist est absente, `state::State::amorce` doit donc rester tel quel.
pub(crate) fn doit_recalculer(playlist_chargee: bool) -> bool {
    playlist_chargee
}

/// Decide si `App::executer_bascule` doit encore attendre le resultat du
/// scan avant de poser un fond (`demarrage_apres_refresh`), une fois la
/// decision de pose d'amorce prise.
///
/// Vrai (il faut encore attendre le scan) seulement quand AUCUNE amorce n'a
/// ete posee. Poser l'amorce consomme le premier tick de rotation : sans
/// desarmer `demarrage_apres_refresh` dans ce cas, la reception du scan
/// quelques secondes plus tard declencherait quand meme `apply_next` et
/// remplacerait immediatement les fonds qui viennent d'apparaitre, ce qui se
/// verrait comme un clignotement.
pub(crate) fn demarrage_apres_scan(amorce_posee: bool) -> bool {
    !amorce_posee
}

#[cfg(test)]
mod doit_recalculer_tests {
    use super::*;

    #[test]
    fn playlist_chargee_doit_recalculer() {
        assert!(doit_recalculer(true));
    }

    #[test]
    fn playlist_absente_ne_recalcule_pas() {
        assert!(!doit_recalculer(false));
    }
}

#[cfg(test)]
mod demarrage_apres_scan_tests {
    use super::*;

    #[test]
    fn amorce_posee_ne_demande_plus_d_attendre_le_scan() {
        assert!(!demarrage_apres_scan(true));
    }

    #[test]
    fn aucune_amorce_posee_attend_encore_le_scan() {
        assert!(demarrage_apres_scan(false));
    }
}

#[cfg(test)]
mod calculer_tests {
    use super::*;
    use crate::scanner::Playlist;
    use std::path::PathBuf;

    #[test]
    fn calculer_renvoie_au_plus_nb_ecrans_chemins() {
        let pl = Playlist::new_ordonnee(vec![
            PathBuf::from("a.jpg"),
            PathBuf::from("b.jpg"),
            PathBuf::from("c.jpg"),
        ]);
        let amorce = calculer(&pl, 2);
        assert_eq!(amorce, vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")]);
    }

    #[test]
    fn calculer_nb_ecrans_zero_renvoie_vide() {
        let pl = Playlist::new_ordonnee(vec![PathBuf::from("a.jpg")]);
        let amorce = calculer(&pl, 0);
        assert!(amorce.is_empty());
    }

    #[test]
    fn calculer_exclut_les_videos() {
        let pl = Playlist::new_ordonnee(vec![
            PathBuf::from("v1.mp4"),
            PathBuf::from("a.jpg"),
            PathBuf::from("v2.mp4"),
            PathBuf::from("b.jpg"),
        ]);
        let amorce = calculer(&pl, 2);
        assert_eq!(amorce, vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")]);
    }
}

#[cfg(test)]
mod lot_utilisable_tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn associe_chaque_chemin_a_l_ecran_correspondant() {
        let amorce = vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")];
        let ecrans = [0, 1];
        let lot = lot_utilisable(&amorce, &ecrans, &|_| true);
        assert_eq!(
            lot,
            vec![(0, PathBuf::from("a.jpg")), (1, PathBuf::from("b.jpg"))]
        );
    }

    #[test]
    fn chemin_disparu_saute_sans_trou_l_ecran_recoit_le_suivant() {
        let amorce = vec![
            PathBuf::from("a.jpg"),
            PathBuf::from("disparu.jpg"),
            PathBuf::from("b.jpg"),
        ];
        let ecrans = [0, 1];
        let existe = |p: &Path| p != Path::new("disparu.jpg");
        let lot = lot_utilisable(&amorce, &ecrans, &existe);
        assert_eq!(
            lot,
            vec![(0, PathBuf::from("a.jpg")), (1, PathBuf::from("b.jpg"))]
        );
    }

    #[test]
    fn video_en_amorce_est_ecartee_comme_un_chemin_disparu() {
        let amorce = vec![
            PathBuf::from("v.mp4"),
            PathBuf::from("a.jpg"),
            PathBuf::from("b.jpg"),
        ];
        let ecrans = [0, 1];
        let lot = lot_utilisable(&amorce, &ecrans, &|_| true);
        assert_eq!(
            lot,
            vec![(0, PathBuf::from("a.jpg")), (1, PathBuf::from("b.jpg"))]
        );
    }

    #[test]
    fn jamais_deux_fois_le_meme_chemin() {
        let amorce = vec![
            PathBuf::from("a.jpg"),
            PathBuf::from("a.jpg"),
            PathBuf::from("b.jpg"),
        ];
        let ecrans = [0, 1, 2];
        let lot = lot_utilisable(&amorce, &ecrans, &|_| true);
        assert_eq!(
            lot,
            vec![(0, PathBuf::from("a.jpg")), (1, PathBuf::from("b.jpg"))]
        );
    }

    #[test]
    fn amorce_plus_courte_que_ecrans_sert_les_premiers_et_s_arrete() {
        let amorce = vec![PathBuf::from("a.jpg")];
        let ecrans = [0, 1, 2];
        let lot = lot_utilisable(&amorce, &ecrans, &|_| true);
        assert_eq!(lot, vec![(0, PathBuf::from("a.jpg"))]);
    }

    #[test]
    fn amorce_plus_longue_que_ecrans_ignore_le_surplus() {
        let amorce = vec![
            PathBuf::from("a.jpg"),
            PathBuf::from("b.jpg"),
            PathBuf::from("c.jpg"),
        ];
        let ecrans = [0];
        let lot = lot_utilisable(&amorce, &ecrans, &|_| true);
        assert_eq!(lot, vec![(0, PathBuf::from("a.jpg"))]);
    }

    #[test]
    fn ecrans_vide_renvoie_vide() {
        let amorce = vec![PathBuf::from("a.jpg")];
        let lot = lot_utilisable(&amorce, &[], &|_| true);
        assert!(lot.is_empty());
    }

    #[test]
    fn amorce_vide_renvoie_vide() {
        let ecrans = [0, 1];
        let lot = lot_utilisable(&[], &ecrans, &|_| true);
        assert!(lot.is_empty());
    }
}
