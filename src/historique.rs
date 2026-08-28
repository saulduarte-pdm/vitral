//! Historique par profil : quel media a ete pose recemment, par ecran, pour
//! chaque source active (profil reel ou profil virtuel Favoris).
//!
//! Avant ce module, `App::historique` (voir `src/main.rs`) vivait en memoire
//! seulement et etait partage entre tous les profils : voir l'historique du
//! profil "Detente" en etant sur "Travail" n'a aucun interet, et tout etait
//! perdu au redemarrage. Ce module fournit le noyau pur (aucun acces disque,
//! aucun branchement dans `App`) qui permet de garder un historique DISTINCT
//! par source active et de le PERSISTER (voir `State::historiques` dans
//! `src/state.rs`).
//!
//! Docs/specs/2026-07-25-historique-par-profil.md decrit l'intention
//! d'origine ; ce module l'adapte a deux notions apparues depuis et non
//! couvertes par la spec : le menu tray multi-ecran (l'historique reste par
//! ecran a l'interieur d'une cle) et le profil virtuel Favoris (qui a besoin
//! de sa propre cle, distincte de tout profil reel).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[path = "historique_session.rs"]
pub(crate) mod historique_session;
pub(crate) use historique_session::HistoriqueSession;

/// Cle identifiant la source active pour laquelle un historique est tenu.
///
/// Un type dedie plutot qu'une chaine avec valeur sentinelle : rien
/// n'interdit a l'utilisateur de nommer un vrai profil "Favoris"
/// (`profil::nom_unique` ne reserve aucun nom). Une chaine sentinelle
/// confondrait alors ce profil reel avec le profil virtuel. `CleHistorique`
/// distingue les deux au niveau du type, pas de la valeur : `Favoris` et
/// `Profil("Favoris".to_string())` sont deux cles differentes.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum CleHistorique {
    /// Profil virtuel Favoris (`Config::favoris_actif`).
    Favoris,
    /// Profil reel, identifie par son nom (voir `profil::Profil::nom`, la
    /// chaine vide designe le profil par defaut implicite).
    Profil(String),
}

/// Historique persiste pour une source active : la cle et l'historique par
/// ecran (indexe comme `App::historique`, plus recent en tete de chaque
/// sous-vecteur).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct HistoriqueProfil {
    pub cle: CleHistorique,
    pub ecrans: Vec<Vec<PathBuf>>,
}

/// Horodatage et nombre de poses d'un media (colonnes HEURE / VUE).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct PoseMeta {
    pub path: PathBuf,
    pub n: u32,
    pub at: i64,
}

pub fn maintenant_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Minutes west of UTC (`TIME_ZONE_INFORMATION.Bias`).
#[allow(dead_code)] // colonne HEURE : branchee en vue etendue (commit 5)
fn fuseau_bias_minutes() -> i32 {
    #[cfg(windows)]
    {
        use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
        let mut tz = TIME_ZONE_INFORMATION::default();
        unsafe {
            let _ = GetTimeZoneInformation(&mut tz);
        }
        tz.Bias
    }
    #[cfg(not(windows))]
    {
        0
    }
}

#[allow(dead_code)] // colonne HEURE : branchee en vue etendue (commit 5)
pub fn format_heure(at: i64) -> String {
    let local = at - (fuseau_bias_minutes() as i64) * 60;
    let s = local.rem_euclid(86_400);
    format!("{:02}:{:02}", s / 3600, (s % 3600) / 60)
}

#[allow(dead_code)] // colonne VUE : branchee en vue etendue (commit 5)
pub fn meta<'a>(poses: &'a [PoseMeta], path: &Path) -> Option<&'a PoseMeta> {
    poses.iter().find(|p| p.path == path)
}

pub fn noter_pose(poses: &mut Vec<PoseMeta>, path: &Path) {
    if path.as_os_str().is_empty() {
        return;
    }
    let at = maintenant_unix();
    if let Some(p) = poses.iter_mut().find(|p| p.path == path) {
        p.n = p.n.saturating_add(1);
        p.at = at;
    } else {
        poses.push(PoseMeta {
            path: path.to_path_buf(),
            n: 1,
            at,
        });
    }
}

/// Rend la cle d'historique de la source active courante : `Favoris` si le
/// profil virtuel est actif, sinon le profil reel `profil_actif`.
///
/// Fonction pure. Le profil de nom vide (profil par defaut implicite) rend
/// bien `Profil("")` : c'est une cle valide comme une autre, pas un cas
/// d'erreur.
pub fn cle_courante(profil_actif: &str, favoris_actif: bool) -> CleHistorique {
    if favoris_actif {
        CleHistorique::Favoris
    } else {
        CleHistorique::Profil(profil_actif.to_string())
    }
}

/// Rend l'historique de `cle` mis en forme pour `App::historique` :
/// exactement `nb_ecrans` sous-vecteurs (les manquants ajoutes vides, les
/// excedentaires coupes -- le nombre d'ecrans a pu changer entre deux
/// lancements), chacun tronque a `max` entrees en gardant les PLUS RECENTS
/// (la tete). Cle absente -> `nb_ecrans` sous-vecteurs vides.
///
/// Fonction pure.
pub fn lire(
    historiques: &[HistoriqueProfil],
    cle: &CleHistorique,
    nb_ecrans: usize,
    max: usize,
) -> Vec<Vec<PathBuf>> {
    let source = historiques
        .iter()
        .find(|h| &h.cle == cle)
        .map(|h| h.ecrans.as_slice())
        .unwrap_or(&[]);
    let mut result = Vec::with_capacity(nb_ecrans);
    for i in 0..nb_ecrans {
        let mut ecran = source.get(i).cloned().unwrap_or_default();
        ecran.truncate(max);
        result.push(ecran);
    }
    result
}

/// Remplace l'entree de `cle` dans `historiques` si elle existe, l'ajoute
/// sinon (jamais deux entrees pour la meme cle). N'affecte pas les entrees
/// des autres cles.
///
/// Fonction pure.
pub fn ecrire(
    historiques: &mut Vec<HistoriqueProfil>,
    cle: &CleHistorique,
    ecrans: &[Vec<PathBuf>],
) {
    if let Some(h) = historiques.iter_mut().find(|h| &h.cle == cle) {
        h.ecrans = ecrans.to_vec();
    } else {
        historiques.push(HistoriqueProfil {
            cle: cle.clone(),
            ecrans: ecrans.to_vec(),
        });
    }
}

/// Fait suivre l'historique du profil reel `ancien` vers le nom `nouveau`
/// (l'identification etant par nom, un renommage perdrait sinon tout
/// l'historique). Si une entree existe deja sous `nouveau`, elle est
/// ECRASEE par celle de `ancien` (le nom cible vient de `profil::nom_unique`,
/// il ne peut designer qu'un homonyme obsolete). Ne touche jamais a la cle
/// `Favoris`, qui n'est pas un profil nomme. Sans effet si `ancien` n'a pas
/// d'entree.
///
/// Fonction pure.
pub fn renommer(historiques: &mut Vec<HistoriqueProfil>, ancien: &str, nouveau: &str) {
    let cle_ancien = CleHistorique::Profil(ancien.to_string());
    let Some(pos) = historiques.iter().position(|h| h.cle == cle_ancien) else {
        return;
    };
    let ecrans = historiques.remove(pos).ecrans;
    let cle_nouveau = CleHistorique::Profil(nouveau.to_string());
    historiques.retain(|h| h.cle != cle_nouveau);
    historiques.push(HistoriqueProfil {
        cle: cle_nouveau,
        ecrans,
    });
}

/// Retire l'entree du profil reel `nom` de `historiques`. Ne touche jamais a
/// la cle `Favoris`, qui n'est pas un profil nomme. Sans effet si `nom` n'a
/// pas d'entree.
///
/// Fonction pure.
pub fn supprimer(historiques: &mut Vec<HistoriqueProfil>, nom: &str) {
    let cle = CleHistorique::Profil(nom.to_string());
    historiques.retain(|h| h.cle != cle);
}

/// Change de source active : range `ecrans_avant` (l'historique en memoire de
/// la source que l'on quitte) sous `cle_avant`, puis rend l'historique de
/// `cle_apres`, mis en forme pour `nb_ecrans` et `max`.
///
/// Fonction pure. Elle existe pour rendre TESTABLE l'ordre des deux
/// operations, qui a deja produit un defaut : ranger l'ancien historique sous
/// la cle de la NOUVELLE source (parce que la cle etait calculee apres la
/// mutation de la configuration) fait afficher a la nouvelle source
/// l'historique de l'ancienne, et l'ecrit sur disque. Le seul appelant est
/// `App::changer_source_historique`, dont la partie restante n'est que de
/// l'etat (voir `src/main.rs`).
///
/// Cas particulier volontaire : `cle_avant == cle_apres` (bascule vers la
/// source deja active) rend `ecrans_avant` remis en forme, jamais du vide.
pub fn rebasculer(
    historiques: &mut Vec<HistoriqueProfil>,
    cle_avant: &CleHistorique,
    ecrans_avant: &[Vec<PathBuf>],
    cle_apres: &CleHistorique,
    nb_ecrans: usize,
    max: usize,
) -> Vec<Vec<PathBuf>> {
    ecrire(historiques, cle_avant, ecrans_avant);
    lire(historiques, cle_apres, nb_ecrans, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pb(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    // --- rebasculer ---

    #[test]
    fn rebasculer_ne_remplace_pas_l_historique_de_la_nouvelle_source_par_l_ancien() {
        // Regression : le defaut trouve a la verification du lot 5b ecrivait
        // l'historique de la source quittee sous la cle de la nouvelle, qui
        // etait relue aussitot -- le nouveau profil affichait l'historique de
        // l'ancien.
        let mut historiques = vec![HistoriqueProfil {
            cle: CleHistorique::Profil("B".to_string()),
            ecrans: vec![vec![pb("C:/b/1.jpg")]],
        }];
        let avant = vec![vec![pb("C:/a/1.jpg")]];
        let charge = rebasculer(
            &mut historiques,
            &CleHistorique::Profil("A".to_string()),
            &avant,
            &CleHistorique::Profil("B".to_string()),
            1,
            5,
        );
        assert_eq!(charge, vec![vec![pb("C:/b/1.jpg")]]);
        // L'ancien a bien ete range sous SA cle, sans ecraser celui de B.
        assert_eq!(
            lire(&historiques, &CleHistorique::Profil("A".to_string()), 1, 5),
            vec![vec![pb("C:/a/1.jpg")]]
        );
        assert_eq!(
            lire(&historiques, &CleHistorique::Profil("B".to_string()), 1, 5),
            vec![vec![pb("C:/b/1.jpg")]]
        );
    }

    #[test]
    fn rebasculer_vers_une_source_sans_historique_rend_du_vide() {
        let mut historiques: Vec<HistoriqueProfil> = Vec::new();
        let avant = vec![vec![pb("C:/a/1.jpg")], vec![pb("C:/a/2.jpg")]];
        let charge = rebasculer(
            &mut historiques,
            &CleHistorique::Profil("A".to_string()),
            &avant,
            &CleHistorique::Favoris,
            2,
            5,
        );
        assert_eq!(charge, vec![Vec::<PathBuf>::new(), Vec::new()]);
        assert_eq!(historiques.len(), 1);
    }

    #[test]
    fn rebasculer_vers_la_meme_cle_conserve_l_historique() {
        let mut historiques: Vec<HistoriqueProfil> = Vec::new();
        let avant = vec![vec![pb("C:/a/1.jpg")]];
        let charge = rebasculer(
            &mut historiques,
            &CleHistorique::Favoris,
            &avant,
            &CleHistorique::Favoris,
            1,
            5,
        );
        assert_eq!(charge, vec![vec![pb("C:/a/1.jpg")]]);
    }

    // --- cle_courante ---

    #[test]
    fn cle_courante_favoris_actif_rend_favoris() {
        assert_eq!(cle_courante("Travail", true), CleHistorique::Favoris);
    }

    #[test]
    fn cle_courante_favoris_inactif_rend_profil() {
        assert_eq!(
            cle_courante("Travail", false),
            CleHistorique::Profil("Travail".to_string())
        );
    }

    #[test]
    fn cle_courante_profil_nom_vide_rend_profil_vide() {
        assert_eq!(
            cle_courante("", false),
            CleHistorique::Profil(String::new())
        );
    }

    // --- lire ---

    #[test]
    fn lire_cle_absente_rend_nb_ecrans_sous_vecteurs_vides() {
        let historiques: Vec<HistoriqueProfil> = Vec::new();
        let cle = CleHistorique::Profil("Travail".to_string());
        let result = lire(&historiques, &cle, 3, 5);
        assert_eq!(result, vec![Vec::<PathBuf>::new(), Vec::new(), Vec::new()]);
    }

    #[test]
    fn lire_cle_presente_meme_nombre_decrans() {
        let cle = CleHistorique::Profil("Travail".to_string());
        let historiques = vec![HistoriqueProfil {
            cle: cle.clone(),
            ecrans: vec![vec![pb("a.jpg")], vec![pb("b.jpg")]],
        }];
        let result = lire(&historiques, &cle, 2, 5);
        assert_eq!(result, vec![vec![pb("a.jpg")], vec![pb("b.jpg")]]);
    }

    #[test]
    fn lire_moins_decrans_quavant_tronque() {
        let cle = CleHistorique::Profil("Travail".to_string());
        let historiques = vec![HistoriqueProfil {
            cle: cle.clone(),
            ecrans: vec![vec![pb("a.jpg")], vec![pb("b.jpg")], vec![pb("c.jpg")]],
        }];
        let result = lire(&historiques, &cle, 1, 5);
        assert_eq!(result, vec![vec![pb("a.jpg")]]);
    }

    #[test]
    fn lire_plus_decrans_quavant_complete_par_du_vide() {
        let cle = CleHistorique::Profil("Travail".to_string());
        let historiques = vec![HistoriqueProfil {
            cle: cle.clone(),
            ecrans: vec![vec![pb("a.jpg")]],
        }];
        let result = lire(&historiques, &cle, 3, 5);
        assert_eq!(result, vec![vec![pb("a.jpg")], Vec::new(), Vec::new()]);
    }

    #[test]
    fn lire_sous_vecteur_plus_long_que_max_tronque_en_gardant_les_plus_recents() {
        let cle = CleHistorique::Profil("Travail".to_string());
        let historiques = vec![HistoriqueProfil {
            cle: cle.clone(),
            ecrans: vec![vec![pb("a.jpg"), pb("b.jpg"), pb("c.jpg")]],
        }];
        let result = lire(&historiques, &cle, 1, 2);
        assert_eq!(result, vec![vec![pb("a.jpg"), pb("b.jpg")]]);
    }

    #[test]
    fn lire_nb_ecrans_zero_rend_vecteur_vide() {
        let cle = CleHistorique::Profil("Travail".to_string());
        let historiques = vec![HistoriqueProfil {
            cle: cle.clone(),
            ecrans: vec![vec![pb("a.jpg")]],
        }];
        let result = lire(&historiques, &cle, 0, 5);
        assert!(result.is_empty());
    }

    // --- ecrire ---

    #[test]
    fn ecrire_ajout_sur_liste_vide() {
        let mut historiques: Vec<HistoriqueProfil> = Vec::new();
        let cle = CleHistorique::Profil("Travail".to_string());
        ecrire(&mut historiques, &cle, &[vec![pb("a.jpg")]]);
        assert_eq!(historiques.len(), 1);
        assert_eq!(historiques[0].cle, cle);
        assert_eq!(historiques[0].ecrans, vec![vec![pb("a.jpg")]]);
    }

    #[test]
    fn ecrire_remplace_en_place_sans_toucher_aux_autres() {
        let mut historiques = vec![
            HistoriqueProfil {
                cle: CleHistorique::Profil("Travail".to_string()),
                ecrans: vec![vec![pb("a.jpg")]],
            },
            HistoriqueProfil {
                cle: CleHistorique::Profil("Detente".to_string()),
                ecrans: vec![vec![pb("z.jpg")]],
            },
        ];
        ecrire(
            &mut historiques,
            &CleHistorique::Profil("Travail".to_string()),
            &[vec![pb("b.jpg")]],
        );
        assert_eq!(historiques.len(), 2);
        assert_eq!(historiques[0].ecrans, vec![vec![pb("b.jpg")]]);
        assert_eq!(
            historiques[1].cle,
            CleHistorique::Profil("Detente".to_string())
        );
        assert_eq!(historiques[1].ecrans, vec![vec![pb("z.jpg")]]);
    }

    #[test]
    fn ecrire_favoris_et_profil_favoris_cohabitent_sans_se_confondre() {
        let mut historiques: Vec<HistoriqueProfil> = Vec::new();
        ecrire(
            &mut historiques,
            &CleHistorique::Favoris,
            &[vec![pb("f.jpg")]],
        );
        ecrire(
            &mut historiques,
            &CleHistorique::Profil("Favoris".to_string()),
            &[vec![pb("p.jpg")]],
        );
        assert_eq!(historiques.len(), 2);
        let favoris = lire(&historiques, &CleHistorique::Favoris, 1, 5);
        let profil_favoris = lire(
            &historiques,
            &CleHistorique::Profil("Favoris".to_string()),
            1,
            5,
        );
        assert_eq!(favoris, vec![vec![pb("f.jpg")]]);
        assert_eq!(profil_favoris, vec![vec![pb("p.jpg")]]);
    }

    // --- renommer ---

    #[test]
    fn renommer_cle_presente_change_le_nom() {
        let mut historiques = vec![HistoriqueProfil {
            cle: CleHistorique::Profil("Travail".to_string()),
            ecrans: vec![vec![pb("a.jpg")]],
        }];
        renommer(&mut historiques, "Travail", "Boulot");
        assert_eq!(historiques.len(), 1);
        assert_eq!(
            historiques[0].cle,
            CleHistorique::Profil("Boulot".to_string())
        );
        assert_eq!(historiques[0].ecrans, vec![vec![pb("a.jpg")]]);
    }

    #[test]
    fn renommer_nom_absent_aucun_effet() {
        let mut historiques = vec![HistoriqueProfil {
            cle: CleHistorique::Profil("Travail".to_string()),
            ecrans: vec![vec![pb("a.jpg")]],
        }];
        let avant = historiques.clone();
        renommer(&mut historiques, "Inexistant", "Boulot");
        assert_eq!(historiques, avant);
    }

    #[test]
    fn renommer_ecrase_une_entree_homonyme_existante() {
        let mut historiques = vec![
            HistoriqueProfil {
                cle: CleHistorique::Profil("Travail".to_string()),
                ecrans: vec![vec![pb("a.jpg")]],
            },
            HistoriqueProfil {
                cle: CleHistorique::Profil("Boulot".to_string()),
                ecrans: vec![vec![pb("obsolete.jpg")]],
            },
        ];
        renommer(&mut historiques, "Travail", "Boulot");
        assert_eq!(historiques.len(), 1);
        assert_eq!(
            historiques[0].cle,
            CleHistorique::Profil("Boulot".to_string())
        );
        assert_eq!(historiques[0].ecrans, vec![vec![pb("a.jpg")]]);
    }

    #[test]
    fn renommer_laisse_favoris_intacte() {
        let mut historiques = vec![
            HistoriqueProfil {
                cle: CleHistorique::Favoris,
                ecrans: vec![vec![pb("f.jpg")]],
            },
            HistoriqueProfil {
                cle: CleHistorique::Profil("Travail".to_string()),
                ecrans: vec![vec![pb("a.jpg")]],
            },
        ];
        renommer(&mut historiques, "Travail", "Boulot");
        let favoris = lire(&historiques, &CleHistorique::Favoris, 1, 5);
        assert_eq!(favoris, vec![vec![pb("f.jpg")]]);
    }

    // --- supprimer ---

    #[test]
    fn supprimer_cle_presente_la_retire() {
        let mut historiques = vec![HistoriqueProfil {
            cle: CleHistorique::Profil("Travail".to_string()),
            ecrans: vec![vec![pb("a.jpg")]],
        }];
        supprimer(&mut historiques, "Travail");
        assert!(historiques.is_empty());
    }

    #[test]
    fn supprimer_nom_absent_aucun_effet() {
        let mut historiques = vec![HistoriqueProfil {
            cle: CleHistorique::Profil("Travail".to_string()),
            ecrans: vec![vec![pb("a.jpg")]],
        }];
        let avant = historiques.clone();
        supprimer(&mut historiques, "Inexistant");
        assert_eq!(historiques, avant);
    }

    #[test]
    fn supprimer_laisse_favoris_et_les_autres_profils_intacts() {
        let mut historiques = vec![
            HistoriqueProfil {
                cle: CleHistorique::Favoris,
                ecrans: vec![vec![pb("f.jpg")]],
            },
            HistoriqueProfil {
                cle: CleHistorique::Profil("Travail".to_string()),
                ecrans: vec![vec![pb("a.jpg")]],
            },
            HistoriqueProfil {
                cle: CleHistorique::Profil("Detente".to_string()),
                ecrans: vec![vec![pb("d.jpg")]],
            },
        ];
        supprimer(&mut historiques, "Travail");
        assert_eq!(historiques.len(), 2);
        assert_eq!(
            lire(&historiques, &CleHistorique::Favoris, 1, 5),
            vec![vec![pb("f.jpg")]]
        );
        assert_eq!(
            lire(
                &historiques,
                &CleHistorique::Profil("Detente".to_string()),
                1,
                5
            ),
            vec![vec![pb("d.jpg")]]
        );
    }

    #[test]
    fn noter_pose_incremente_et_ignore_vide() {
        let mut poses = Vec::new();
        noter_pose(&mut poses, Path::new(""));
        assert!(poses.is_empty());
        noter_pose(&mut poses, Path::new("a.jpg"));
        noter_pose(&mut poses, Path::new("a.jpg"));
        assert_eq!(poses.len(), 1);
        assert_eq!(poses[0].n, 2);
        assert!(meta(&poses, Path::new("a.jpg")).is_some());
    }

    #[test]
    fn format_heure_stable_sur_minuit_utc_ajuste() {
        let hhmm = format_heure(0);
        assert_eq!(hhmm.len(), 5);
        assert_eq!(hhmm.chars().nth(2), Some(':'));
    }
}
