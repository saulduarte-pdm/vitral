//! Profils : ensembles nommes de dossiers sources, pour basculer d'une
//! ambiance a l'autre (Travail, Detente...) sans re-editer la liste des
//! dossiers a la main.
//!
//! `config.folders` reste la source de verite lue par tout le pipeline
//! existant (scan, playlist, interface) : changer de profil RECOPIE les
//! dossiers du profil dans `folders` (`basculer`), et editer `folders`
//! recopie vers le profil actif via `synchroniser_actif` (branchement laisse
//! aux lots suivants).
//!
//! Un profil est identifie par son NOM, pas par un indice (un indice se
//! decale a la suppression). Les noms sont donc uniques (`nom_unique`
//! garantit cette unicite a la creation et au renommage).
//!
//! Toutes les fonctions de ce module sont pures : aucune ne touche au
//! disque ni a l'interface, ce qui les rend testables sans application.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::config::Config;
use crate::i18n::{tr, Lang, TrKey};

/// Un profil : nom et liste de dossiers sources associee.
///
/// Convention du nom vide : un profil dont `nom` est la chaine VIDE est le
/// profil par defaut implicite. `normaliser` en cree un automatiquement pour
/// toute configuration anterieure au chantier profils, a partir des dossiers
/// deja configures. Il est affiche avec un libelle traduit (voir `libelle`)
/// tant qu'il porte ce nom vide. Il reste renommable comme n'importe quel
/// autre profil : des qu'on lui donne un vrai nom, il cesse d'etre traite
/// comme le profil par defaut et s'affiche tel quel.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Profil {
    /// Nom du profil. Chaine vide = profil par defaut implicite.
    pub nom: String,
    /// Dossiers sources associes a ce profil.
    pub folders: Vec<PathBuf>,
}

/// Erreurs des operations sur les profils.
///
/// Lot 1 (chantier profils) : ce type et les fonctions pures ci-dessous ne
/// sont pas encore branches dans l'application (page Parametres, menu tray :
/// lots suivants). `#[allow(dead_code)]` le temps que ce branchement arrive,
/// a l'image de `TrKey::ALL` plus haut dans le projet.
#[allow(dead_code)]
#[derive(Debug, PartialEq, Eq)]
pub enum ErreurProfil {
    /// Aucun profil ne porte ce nom.
    Inconnu,
    /// Operation refusee car elle supprimerait le dernier profil restant :
    /// il doit toujours en exister au moins un.
    DernierProfil,
}

impl std::fmt::Display for ErreurProfil {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErreurProfil::Inconnu => write!(f, "profil inconnu"),
            ErreurProfil::DernierProfil => {
                write!(f, "impossible de supprimer le dernier profil")
            }
        }
    }
}

/// Ramene une configuration a un etat coherent vis-a-vis des profils :
/// - si `profils` est vide (configuration anterieure au chantier, ou
///   invariant casse), cree un unique profil de nom vide portant les
///   `folders` courants et fait pointer `profil_actif` dessus ;
/// - si `profil_actif` ne designe aucun profil existant, le ramene sur le
///   premier profil de la liste.
///
/// Idempotente : appeler `normaliser` deux fois de suite ne change rien de
/// plus au deuxieme appel.
#[allow(dead_code)] // pas encore branche : lot suivant du chantier profils
pub fn normaliser(config: &mut Config) {
    if config.profils.is_empty() {
        config.profils.push(Profil {
            nom: String::new(),
            folders: config.folders.clone(),
        });
        config.profil_actif = String::new();
        return;
    }
    if !config.profils.iter().any(|p| p.nom == config.profil_actif) {
        config.profil_actif = config.profils[0].nom.clone();
    }
}

/// Rend un nom disponible parmi `noms_existants` : `souhaite` lui-meme s'il
/// est libre, sinon `souhaite (2)`, `souhaite (3)`, etc. jusqu'au premier
/// libre.
///
/// La comparaison ignore les espaces de bord (`trim`) des deux cotes, et le
/// nom retenu est lui-meme trim (un nom de profil garde en tete ou en queue
/// des espaces ne serait qu'une source de doublons invisibles). Decision :
/// la comparaison est INSENSIBLE A LA CASSE (`to_lowercase`). Vitral est une
/// application Windows ; deux profils "Travail" et "travail" preteraient a
/// confusion dans le sous-menu tray sans apporter de valeur, exactement
/// comme les noms de fichiers Windows ne se distinguent pas par la casse.
#[allow(dead_code)] // pas encore branche : lot suivant du chantier profils
pub fn nom_unique(noms_existants: &[String], souhaite: &str) -> String {
    let souhaite = souhaite.trim();
    let normalise = |s: &str| s.trim().to_lowercase();
    let occupe = |candidat: &str| {
        let candidat_normalise = normalise(candidat);
        noms_existants
            .iter()
            .any(|n| normalise(n) == candidat_normalise)
    };
    if !occupe(souhaite) {
        return souhaite.to_string();
    }
    let mut n: u32 = 2;
    loop {
        // Le nom vide est celui du profil par defaut implicite : le suffixer
        // donnerait " (2)" avec une espace de tete. Le nom retenu doit rester
        // distinct du nom vide, sans quoi deux profils porteraient le meme
        // nom et l'identification par nom deviendrait ambigue.
        let candidat = if souhaite.is_empty() {
            format!("({n})")
        } else {
            format!("{souhaite} ({n})")
        };
        if !occupe(&candidat) {
            return candidat;
        }
        n += 1;
    }
}

/// Ajoute un profil de nom unique (voir `nom_unique`) portant `folders`, et
/// rend le nom retenu. Ne change PAS le profil actif.
#[allow(dead_code)] // pas encore branche : lot suivant du chantier profils
pub fn creer(config: &mut Config, nom_souhaite: &str, folders: Vec<PathBuf>) -> String {
    let noms: Vec<String> = config.profils.iter().map(|p| p.nom.clone()).collect();
    let nom = nom_unique(&noms, nom_souhaite);
    config.profils.push(Profil {
        nom: nom.clone(),
        folders,
    });
    nom
}

/// Renomme le profil `ancien` en `nouveau`, en garantissant l'unicite du
/// nouveau nom parmi les AUTRES profils. Si le profil renomme etait l'actif,
/// `profil_actif` suit le renommage. Rend le nom effectivement retenu.
#[allow(dead_code)] // pas encore branche : lot suivant du chantier profils
pub fn renommer(config: &mut Config, ancien: &str, nouveau: &str) -> Result<String, ErreurProfil> {
    if !config.profils.iter().any(|p| p.nom == ancien) {
        return Err(ErreurProfil::Inconnu);
    }
    let noms_autres: Vec<String> = config
        .profils
        .iter()
        .filter(|p| p.nom != ancien)
        .map(|p| p.nom.clone())
        .collect();
    let nom_retenu = nom_unique(&noms_autres, nouveau);
    let etait_actif = config.profil_actif == ancien;
    if let Some(p) = config.profils.iter_mut().find(|p| p.nom == ancien) {
        p.nom = nom_retenu.clone();
    }
    if etait_actif {
        config.profil_actif = nom_retenu.clone();
    }
    Ok(nom_retenu)
}

/// Supprime le profil `nom`. Refuse si c'est le DERNIER profil restant (il
/// doit toujours en exister au moins un). Si le profil supprime etait
/// l'actif, bascule l'actif sur un profil restant (le premier de la liste
/// une fois la suppression faite) ET recopie ses dossiers dans
/// `config.folders`.
#[allow(dead_code)] // pas encore branche : lot suivant du chantier profils
pub fn supprimer(config: &mut Config, nom: &str) -> Result<(), ErreurProfil> {
    let idx = match config.profils.iter().position(|p| p.nom == nom) {
        Some(i) => i,
        None => return Err(ErreurProfil::Inconnu),
    };
    if config.profils.len() <= 1 {
        return Err(ErreurProfil::DernierProfil);
    }
    let etait_actif = config.profil_actif == nom;
    config.profils.remove(idx);
    if etait_actif {
        let repli = config.profils[0].clone();
        config.profil_actif = repli.nom;
        config.folders = repli.folders;
    }
    Ok(())
}

/// Bascule le profil actif sur `nom` et recopie ses `folders` dans
/// `config.folders`. En cas d'erreur (profil inconnu), `config.folders`
/// n'est PAS modifie.
#[allow(dead_code)] // pas encore branche : lot suivant du chantier profils
pub fn basculer(config: &mut Config, nom: &str) -> Result<(), ErreurProfil> {
    let profil = config.profils.iter().find(|p| p.nom == nom);
    match profil {
        Some(p) => {
            let folders = p.folders.clone();
            let nom_retenu = p.nom.clone();
            config.profil_actif = nom_retenu;
            config.folders = folders;
            Ok(())
        }
        None => Err(ErreurProfil::Inconnu),
    }
}

/// Recopie `config.folders` dans le profil actif. C'est l'inverse de
/// `basculer` : a appeler apres chaque edition de la liste de dossiers pour
/// que le profil actif reste a jour (branchement laisse aux lots suivants).
/// Sans effet si `profil_actif` ne designe aucun profil existant.
#[allow(dead_code)] // pas encore branche : lot suivant du chantier profils
pub fn synchroniser_actif(config: &mut Config) {
    let folders = config.folders.clone();
    let actif = config.profil_actif.clone();
    if let Some(p) = config.profils.iter_mut().find(|p| p.nom == actif) {
        p.folders = folders;
    }
}

/// Libelle affiche d'un profil : traduit si le nom est vide (profil par
/// defaut implicite), le nom tel quel sinon.
#[allow(dead_code)] // pas encore branche : lot suivant du chantier profils
pub fn libelle(profil: &Profil, lang: Lang) -> String {
    if profil.nom.is_empty() {
        tr(lang, TrKey::ProfilDefaut).to_string()
    } else {
        profil.nom.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profil(nom: &str, folders: &[&str]) -> Profil {
        Profil {
            nom: nom.to_string(),
            folders: folders.iter().map(PathBuf::from).collect(),
        }
    }

    // --- normaliser ---

    #[test]
    fn normaliser_config_vierge_cree_profil_defaut() {
        let mut config = Config::default();
        normaliser(&mut config);
        assert_eq!(config.profils.len(), 1);
        assert_eq!(config.profils[0].nom, "");
        assert!(config.profils[0].folders.is_empty());
        assert_eq!(config.profil_actif, "");
    }

    #[test]
    fn normaliser_config_avec_dossiers_deja_presents_les_recupere() {
        let mut config = Config {
            folders: vec![PathBuf::from("C:/photos")],
            ..Config::default()
        };
        normaliser(&mut config);
        assert_eq!(config.profils.len(), 1);
        assert_eq!(config.profils[0].nom, "");
        assert_eq!(config.profils[0].folders, vec![PathBuf::from("C:/photos")]);
        assert_eq!(config.profil_actif, "");
    }

    #[test]
    fn normaliser_profil_actif_dans_le_vide_le_ramene_au_premier() {
        let mut config = Config {
            profils: vec![profil("Travail", &["C:/travail"])],
            profil_actif: "Inexistant".to_string(),
            ..Config::default()
        };
        normaliser(&mut config);
        assert_eq!(config.profil_actif, "Travail");
    }

    #[test]
    fn normaliser_est_idempotente() {
        let mut config = Config::default();
        normaliser(&mut config);
        let apres_premier_appel = config.clone();
        normaliser(&mut config);
        assert_eq!(config, apres_premier_appel);
    }

    #[test]
    fn normaliser_ne_touche_pas_un_etat_deja_coherent() {
        let mut config = Config {
            profils: vec![profil("Travail", &["C:/travail"]), profil("Detente", &[])],
            profil_actif: "Detente".to_string(),
            ..Config::default()
        };
        normaliser(&mut config);
        assert_eq!(config.profils.len(), 2);
        assert_eq!(config.profil_actif, "Detente");
    }

    // --- nom_unique ---

    #[test]
    fn nom_unique_rend_le_nom_souhaite_si_libre() {
        let existants = vec!["Travail".to_string()];
        assert_eq!(nom_unique(&existants, "Detente"), "Detente");
    }

    #[test]
    fn nom_unique_ajoute_un_suffixe_si_nom_pris() {
        let existants = vec!["Travail".to_string()];
        assert_eq!(nom_unique(&existants, "Travail"), "Travail (2)");
    }

    #[test]
    fn nom_unique_incremente_sur_collisions_successives() {
        let existants = vec![
            "Travail".to_string(),
            "Travail (2)".to_string(),
            "Travail (3)".to_string(),
        ];
        assert_eq!(nom_unique(&existants, "Travail"), "Travail (4)");
    }

    #[test]
    fn nom_unique_ignore_les_espaces_de_bord() {
        let existants = vec!["Travail".to_string()];
        assert_eq!(nom_unique(&existants, "  Travail  "), "Travail (2)");
    }

    #[test]
    fn nom_unique_insensible_a_la_casse() {
        let existants = vec!["Travail".to_string()];
        assert_eq!(nom_unique(&existants, "travail"), "travail (2)");
    }

    #[test]
    fn nom_unique_ne_prefixe_pas_d_espace_quand_le_nom_vide_est_pris() {
        // Le nom vide est celui du profil par defaut : un suffixe naif
        // donnerait " (2)". Le resultat doit rester distinct du nom vide,
        // sinon deux profils porteraient le meme nom.
        let existants = vec![String::new()];
        let retenu = nom_unique(&existants, "");
        assert_eq!(retenu, "(2)");
        assert!(!retenu.is_empty());
    }

    // --- creer ---

    #[test]
    fn creer_ajoute_le_profil_et_rend_le_nom_retenu() {
        let mut config = Config::default();
        let nom = creer(&mut config, "Travail", vec![PathBuf::from("C:/travail")]);
        assert_eq!(nom, "Travail");
        assert_eq!(config.profils.len(), 1);
        assert_eq!(config.profils[0].nom, "Travail");
    }

    #[test]
    fn creer_ne_change_pas_le_profil_actif() {
        let mut config = Config {
            profils: vec![profil("Travail", &[])],
            profil_actif: "Travail".to_string(),
            ..Config::default()
        };
        creer(&mut config, "Detente", vec![]);
        assert_eq!(config.profil_actif, "Travail");
    }

    #[test]
    fn creer_desambiguise_un_nom_deja_pris() {
        let mut config = Config {
            profils: vec![profil("Travail", &[])],
            ..Config::default()
        };
        let nom = creer(&mut config, "Travail", vec![]);
        assert_eq!(nom, "Travail (2)");
    }

    // --- renommer ---

    #[test]
    fn renommer_le_profil_actif_met_a_jour_profil_actif() {
        let mut config = Config {
            profils: vec![profil("Travail", &["C:/t"])],
            profil_actif: "Travail".to_string(),
            ..Config::default()
        };
        let nom = renommer(&mut config, "Travail", "Boulot").unwrap();
        assert_eq!(nom, "Boulot");
        assert_eq!(config.profil_actif, "Boulot");
        assert_eq!(config.profils[0].nom, "Boulot");
    }

    #[test]
    fn renommer_un_profil_non_actif_ne_touche_pas_profil_actif() {
        let mut config = Config {
            profils: vec![profil("Travail", &[]), profil("Detente", &[])],
            profil_actif: "Travail".to_string(),
            ..Config::default()
        };
        renommer(&mut config, "Detente", "Repos").unwrap();
        assert_eq!(config.profil_actif, "Travail");
    }

    #[test]
    fn renommer_vers_un_nom_deja_pris_le_desambiguise() {
        let mut config = Config {
            profils: vec![profil("Travail", &[]), profil("Detente", &[])],
            profil_actif: "Detente".to_string(),
            ..Config::default()
        };
        let nom = renommer(&mut config, "Detente", "Travail").unwrap();
        assert_eq!(nom, "Travail (2)");
        assert_eq!(config.profil_actif, "Travail (2)");
    }

    #[test]
    fn renommer_un_profil_inconnu_echoue() {
        let mut config = Config {
            profils: vec![profil("Travail", &[])],
            ..Config::default()
        };
        assert_eq!(
            renommer(&mut config, "Inexistant", "X"),
            Err(ErreurProfil::Inconnu)
        );
    }

    // --- supprimer ---

    #[test]
    fn supprimer_le_dernier_profil_est_refuse() {
        let mut config = Config {
            profils: vec![profil("Travail", &[])],
            profil_actif: "Travail".to_string(),
            ..Config::default()
        };
        assert_eq!(
            supprimer(&mut config, "Travail"),
            Err(ErreurProfil::DernierProfil)
        );
        assert_eq!(config.profils.len(), 1);
    }

    #[test]
    fn supprimer_un_profil_inconnu_echoue() {
        let mut config = Config {
            profils: vec![profil("Travail", &[]), profil("Detente", &[])],
            ..Config::default()
        };
        assert_eq!(
            supprimer(&mut config, "Inexistant"),
            Err(ErreurProfil::Inconnu)
        );
    }

    #[test]
    fn supprimer_le_profil_actif_bascule_sur_le_repli_et_recopie_ses_dossiers() {
        let mut config = Config {
            profils: vec![
                profil("Travail", &["C:/travail"]),
                profil("Detente", &["C:/detente"]),
            ],
            profil_actif: "Travail".to_string(),
            folders: vec![PathBuf::from("C:/travail")],
            ..Config::default()
        };
        supprimer(&mut config, "Travail").unwrap();
        assert_eq!(config.profil_actif, "Detente");
        assert_eq!(config.folders, vec![PathBuf::from("C:/detente")]);
        assert_eq!(config.profils.len(), 1);
    }

    #[test]
    fn supprimer_un_profil_non_actif_ne_touche_pas_folders() {
        let mut config = Config {
            profils: vec![
                profil("Travail", &["C:/travail"]),
                profil("Detente", &["C:/detente"]),
            ],
            profil_actif: "Travail".to_string(),
            folders: vec![PathBuf::from("C:/travail")],
            ..Config::default()
        };
        supprimer(&mut config, "Detente").unwrap();
        assert_eq!(config.profil_actif, "Travail");
        assert_eq!(config.folders, vec![PathBuf::from("C:/travail")]);
    }

    // --- basculer ---

    #[test]
    fn basculer_vers_un_profil_inconnu_echoue_et_laisse_folders_inchange() {
        let mut config = Config {
            profils: vec![profil("Travail", &["C:/travail"])],
            profil_actif: "Travail".to_string(),
            folders: vec![PathBuf::from("C:/travail")],
            ..Config::default()
        };
        assert_eq!(
            basculer(&mut config, "Inexistant"),
            Err(ErreurProfil::Inconnu)
        );
        assert_eq!(config.folders, vec![PathBuf::from("C:/travail")]);
        assert_eq!(config.profil_actif, "Travail");
    }

    #[test]
    fn basculer_vers_un_profil_valide_recopie_ses_dossiers() {
        let mut config = Config {
            profils: vec![
                profil("Travail", &["C:/travail"]),
                profil("Detente", &["C:/detente", "D:/videos"]),
            ],
            profil_actif: "Travail".to_string(),
            folders: vec![PathBuf::from("C:/travail")],
            ..Config::default()
        };
        basculer(&mut config, "Detente").unwrap();
        assert_eq!(config.profil_actif, "Detente");
        assert_eq!(
            config.folders,
            vec![PathBuf::from("C:/detente"), PathBuf::from("D:/videos")]
        );
    }

    // --- synchroniser_actif ---

    #[test]
    fn synchroniser_actif_aller_retour_avec_basculer() {
        let mut config = Config {
            profils: vec![profil("Travail", &["C:/travail"]), profil("Detente", &[])],
            profil_actif: "Travail".to_string(),
            folders: vec![PathBuf::from("C:/travail")],
            ..Config::default()
        };
        // L'utilisateur ajoute un dossier au profil actif (Travail).
        config.folders.push(PathBuf::from("D:/extra"));
        synchroniser_actif(&mut config);
        assert_eq!(
            config.profils[0].folders,
            vec![PathBuf::from("C:/travail"), PathBuf::from("D:/extra")]
        );
        // Bascule vers Detente : folders suit Detente (vide), pas Travail.
        basculer(&mut config, "Detente").unwrap();
        assert!(config.folders.is_empty());
        // Retour sur Travail : les dossiers synchronises sont toujours la.
        basculer(&mut config, "Travail").unwrap();
        assert_eq!(
            config.folders,
            vec![PathBuf::from("C:/travail"), PathBuf::from("D:/extra")]
        );
    }

    // --- libelle ---

    #[test]
    fn libelle_nom_vide_traduit_en_francais() {
        let p = profil("", &[]);
        assert_eq!(libelle(&p, Lang::Fr), "Profil par défaut");
    }

    #[test]
    fn libelle_nom_vide_traduit_en_anglais() {
        let p = profil("", &[]);
        assert_eq!(libelle(&p, Lang::En), "Default profile");
    }

    #[test]
    fn libelle_nom_renseigne_rend_le_nom_tel_quel() {
        let p = profil("Travail", &[]);
        assert_eq!(libelle(&p, Lang::Fr), "Travail");
        assert_eq!(libelle(&p, Lang::En), "Travail");
    }
}
