//! Fonctions et types purs de calcul du sous-menu tray "Fond precedent"
//! etendu (historique par ecran) et de son sous-menu d'actions par entree
//! (Afficher, Favori, Ban, Ouvrir l'emplacement).

use std::path::PathBuf;

use super::specs_ecrans::tronquer_nom;
use crate::i18n::{tr, Lang, TrKey};
use tray_icon::menu::MenuId;

/// Un media de l'historique d'un ecran, avec son etat de favori et de
/// bannissement -- necessaires pour que le sous-menu d'actions d'une entree
/// (voir `actions_historique_specs`) choisisse entre "Ajouter aux favoris" /
/// "Retirer des favoris" et entre "Bannir" / "Debannir" sans nouvel appel au
/// menu natif.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct MediaHistorique {
    pub chemin: PathBuf,
    pub deja_favori: bool,
    pub deja_banni: bool,
}

/// Historique d'un ecran, utilise pour composer le sous-menu tray "Fond
/// precedent" etendu (lot 4).
///
/// `medias` va du plus recent au plus ancien. Derive `Clone, PartialEq,
/// Debug` : meme motif que `EtatBanEcran`, compare par valeur le cache
/// `App::tray_hist_envoye` (via `app_media::etats_historique`) pour eviter
/// tout appel au menu natif quand rien n'a change (voir `src/app_update.rs`).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct EntreeHistorique {
    pub ecran: usize,
    pub medias: Vec<MediaHistorique>,
}

/// Sous-menu "Fond precedent" etendu calcule pour un ecran : indice d'ecran,
/// libelle du sous-menu, puis ses enfants (chemin, nom tronque, etat favori,
/// etat banni). Les deux etats sont transmis a `actions_historique_specs` par
/// l'appelant (`Tray::set_historique`/`Tray::rebuild_items_ecrans`) pour
/// construire le sous-menu d'actions de chaque entree. Alias pour eviter un
/// type de retour illisible sur `historique_specs`.
pub(crate) type SpecsHistorique = Vec<(usize, String, Vec<(PathBuf, String, bool, bool)>)>;

/// Calcule les sous-menus "Fond precedent" etendus attendus pour les ecrans
/// actifs donnes.
///
/// Fonction pure (testable), meme composition par segments que `seek_specs`
/// et `ban_specs` : le libelle du sous-menu est le prefixe traduit
/// (`TraySeekEcranPrefixe`, reutilise), le numero d'ecran, puis le suffixe
/// traduit `TrayHistoriqueSuffixe`. Chaque enfant du sous-menu est le tuple
/// (chemin, nom de fichier tronque a 24 caracteres via `tronquer_nom`, etat
/// favori, etat banni) ; un chemin sans nom de fichier retombe sur son
/// affichage complet tronque, comme le fait deja `apply_previous` pour ses
/// messages d'erreur.
///
/// Ne filtre rien : un ecran a l'historique vide produit une entree avec une
/// liste d'enfants vide -- c'est `Tray::set_historique` qui grise le
/// sous-menu natif dans ce cas.
pub(crate) fn historique_specs(lang: Lang, entrees: &[EntreeHistorique]) -> SpecsHistorique {
    let prefixe = tr(lang, TrKey::TraySeekEcranPrefixe);
    let suffixe = tr(lang, TrKey::TrayHistoriqueSuffixe);
    let mut specs = Vec::with_capacity(entrees.len());
    for entree in entrees {
        let label = format!("{prefixe} {}{suffixe}", entree.ecran + 1);
        let enfants: Vec<(PathBuf, String, bool, bool)> = entree
            .medias
            .iter()
            .map(|media| {
                let nom = media
                    .chemin
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| media.chemin.display().to_string());
                (
                    media.chemin.clone(),
                    tronquer_nom(&nom, 24),
                    media.deja_favori,
                    media.deja_banni,
                )
            })
            .collect();
        specs.push((entree.ecran, label, enfants));
    }
    specs
}

/// Action portee par une entree du sous-menu d'actions d'une entree
/// d'historique (chantier actions rapides historique).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum ActionHistorique {
    Afficher,
    Favori,
    Ban,
    OuvrirEmplacement,
}

/// Identifiant d'un item d'action de sous-menu historique : (id du menu,
/// index ecran 0-based, chemin du media, action portee). Alias pour eviter
/// un type de retour/champ illisible (`hist_ids`,
/// `Tray::construire_entree_historique`).
pub(crate) type IdActionHistorique = (MenuId, usize, PathBuf, ActionHistorique);

/// Une entree calculee du sous-menu d'actions d'une entree d'historique.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct SpecActionHistorique {
    pub libelle: String,
    pub action: ActionHistorique,
}

/// Calcule les quatre entrees du sous-menu d'actions d'une entree
/// d'historique, dans l'ordre impose : Afficher, puis l'action favori, puis
/// l'action ban, puis Ouvrir l'emplacement.
///
/// Fonction pure (testable), meme modele que `profil_specs` : une structure
/// de spec nommee, une action TYPEE (`ActionHistorique`) plutot qu'une chaine
/// sentinelle.
///
/// Les deux entrees du milieu sont des BASCULES dont seul le LIBELLE depend
/// de l'etat courant : `deja_favori` choisit entre `TrayActionFavoriRetirer`
/// et `TrayActionFavoriAjouter`, `deja_banni` entre `TrayActionDebannir` et
/// `TrayActionBannir`. L'action PORTEE par l'entree reste `ActionHistorique::
/// Favori` / `ActionHistorique::Ban` dans les deux etats -- c'est au cablage
/// (lot suivant) de decider l'effet concret a l'instant du clic, exactement
/// comme le font deja les items par ecran existants (`ToggleBan`, `Favori`
/// dans `TrayAction`). Ce choix permet de rendre TOUJOURS quatre entrees,
/// quels que soient les etats : un sous-menu dont la taille changerait selon
/// l'etat obligerait le cablage a recreer ses enfants a chaque
/// rafraichissement au lieu de simplement les retexter en place (voir
/// `ban_specs` et `favoris_specs`, meme motif au niveau des items par ecran).
///
pub(crate) fn actions_historique_specs(
    lang: Lang,
    deja_favori: bool,
    deja_banni: bool,
) -> Vec<SpecActionHistorique> {
    let libelle_favori = if deja_favori {
        tr(lang, TrKey::TrayActionFavoriRetirer)
    } else {
        tr(lang, TrKey::TrayActionFavoriAjouter)
    };
    let libelle_ban = if deja_banni {
        tr(lang, TrKey::TrayActionDebannir)
    } else {
        tr(lang, TrKey::TrayActionBannir)
    };
    vec![
        SpecActionHistorique {
            libelle: tr(lang, TrKey::TrayActionAfficher).to_owned(),
            action: ActionHistorique::Afficher,
        },
        SpecActionHistorique {
            libelle: libelle_favori.to_owned(),
            action: ActionHistorique::Favori,
        },
        SpecActionHistorique {
            libelle: libelle_ban.to_owned(),
            action: ActionHistorique::Ban,
        },
        SpecActionHistorique {
            libelle: tr(lang, TrKey::TrayActionOuvrirEmplacement).to_owned(),
            action: ActionHistorique::OuvrirEmplacement,
        },
    ]
}

#[cfg(test)]
mod historique_specs_tests {
    use super::{historique_specs, tronquer_nom, EntreeHistorique, MediaHistorique};
    use crate::i18n::Lang;
    use std::path::PathBuf;

    fn media(chemin: &str) -> MediaHistorique {
        MediaHistorique {
            chemin: PathBuf::from(chemin),
            deja_favori: false,
            deja_banni: false,
        }
    }

    #[test]
    fn liste_vide_renvoie_vec_vide() {
        assert!(historique_specs(Lang::Fr, &[]).is_empty());
    }

    #[test]
    fn un_ecran_trois_medias_fr() {
        let entrees = vec![EntreeHistorique {
            ecran: 0,
            medias: vec![
                media("C:/images/a.jpg"),
                media("C:/images/b.jpg"),
                media("C:/images/c.jpg"),
            ],
        }];
        let specs = historique_specs(Lang::Fr, &entrees);
        assert_eq!(specs.len(), 1);
        let (ecran, label, enfants) = &specs[0];
        assert_eq!(*ecran, 0);
        assert_eq!(label, "Écran 1 : précédents");
        assert_eq!(
            enfants,
            &vec![
                (
                    PathBuf::from("C:/images/a.jpg"),
                    "a.jpg".to_owned(),
                    false,
                    false
                ),
                (
                    PathBuf::from("C:/images/b.jpg"),
                    "b.jpg".to_owned(),
                    false,
                    false
                ),
                (
                    PathBuf::from("C:/images/c.jpg"),
                    "c.jpg".to_owned(),
                    false,
                    false
                ),
            ]
        );
    }

    #[test]
    fn un_ecran_historique_vide_produit_une_entree_sans_enfant() {
        let entrees = vec![EntreeHistorique {
            ecran: 1,
            medias: vec![],
        }];
        let specs = historique_specs(Lang::Fr, &entrees);
        assert_eq!(specs.len(), 1);
        let (ecran, label, enfants) = &specs[0];
        assert_eq!(*ecran, 1);
        assert_eq!(label, "Écran 2 : précédents");
        assert!(enfants.is_empty());
    }

    #[test]
    fn nom_long_tronque() {
        let nom_long = format!("{}.jpg", "x".repeat(30));
        let chemin = PathBuf::from(format!("C:/images/{nom_long}"));
        let entrees = vec![EntreeHistorique {
            ecran: 0,
            medias: vec![MediaHistorique {
                chemin: chemin.clone(),
                deja_favori: false,
                deja_banni: false,
            }],
        }];
        let specs = historique_specs(Lang::Fr, &entrees);
        let (_, _, enfants) = &specs[0];
        assert_eq!(enfants.len(), 1);
        assert_eq!(enfants[0].0, chemin);
        assert_eq!(enfants[0].1, format!("{}...", "x".repeat(24)));
    }

    #[test]
    fn chemin_sans_nom_de_fichier_retombe_sur_affichage_complet() {
        // "C:/" n'a pas de composant file_name : file_name() renvoie None.
        let chemin = PathBuf::from("C:/");
        let entrees = vec![EntreeHistorique {
            ecran: 0,
            medias: vec![MediaHistorique {
                chemin: chemin.clone(),
                deja_favori: false,
                deja_banni: false,
            }],
        }];
        let specs = historique_specs(Lang::Fr, &entrees);
        let (_, _, enfants) = &specs[0];
        assert_eq!(enfants[0].0, chemin);
        assert_eq!(
            enfants[0].1,
            tronquer_nom(&chemin.display().to_string(), 24)
        );
    }

    #[test]
    fn plusieurs_ecrans_en() {
        let entrees = vec![
            EntreeHistorique {
                ecran: 0,
                medias: vec![media("a.jpg")],
            },
            EntreeHistorique {
                ecran: 2,
                medias: vec![media("c.jpg")],
            },
        ];
        let specs = historique_specs(Lang::En, &entrees);
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].0, 0);
        assert_eq!(specs[0].1, "Screen 1: previous");
        assert_eq!(specs[1].0, 2);
        assert_eq!(specs[1].1, "Screen 3: previous");
    }

    #[test]
    fn etat_favori_transmis_a_lenfant() {
        let entrees = vec![EntreeHistorique {
            ecran: 0,
            medias: vec![MediaHistorique {
                chemin: PathBuf::from("a.jpg"),
                deja_favori: true,
                deja_banni: false,
            }],
        }];
        let specs = historique_specs(Lang::Fr, &entrees);
        let (_, _, enfants) = &specs[0];
        assert!(enfants[0].2);
        assert!(!enfants[0].3);
    }

    #[test]
    fn etat_banni_transmis_a_lenfant() {
        let entrees = vec![EntreeHistorique {
            ecran: 0,
            medias: vec![MediaHistorique {
                chemin: PathBuf::from("a.jpg"),
                deja_favori: false,
                deja_banni: true,
            }],
        }];
        let specs = historique_specs(Lang::Fr, &entrees);
        let (_, _, enfants) = &specs[0];
        assert!(!enfants[0].2);
        assert!(enfants[0].3);
    }

    #[test]
    fn etats_independants_par_media() {
        let entrees = vec![EntreeHistorique {
            ecran: 0,
            medias: vec![
                MediaHistorique {
                    chemin: PathBuf::from("a.jpg"),
                    deja_favori: true,
                    deja_banni: true,
                },
                media("b.jpg"),
            ],
        }];
        let specs = historique_specs(Lang::Fr, &entrees);
        let (_, _, enfants) = &specs[0];
        assert!(enfants[0].2);
        assert!(enfants[0].3);
        assert!(!enfants[1].2);
        assert!(!enfants[1].3);
    }
}

#[cfg(test)]
mod actions_historique_specs_tests {
    use super::{actions_historique_specs, ActionHistorique};
    use crate::i18n::{tr, Lang, TrKey};

    #[test]
    fn quatre_entrees_dans_lordre() {
        let specs = actions_historique_specs(Lang::Fr, false, false);
        assert_eq!(specs.len(), 4);
        assert_eq!(specs[0].action, ActionHistorique::Afficher);
        assert_eq!(specs[1].action, ActionHistorique::Favori);
        assert_eq!(specs[2].action, ActionHistorique::Ban);
        assert_eq!(specs[3].action, ActionHistorique::OuvrirEmplacement);
    }

    #[test]
    fn libelle_afficher() {
        let specs = actions_historique_specs(Lang::Fr, false, false);
        assert_eq!(specs[0].libelle, tr(Lang::Fr, TrKey::TrayActionAfficher));
    }

    #[test]
    fn libelle_favori_pas_encore_favori() {
        let specs = actions_historique_specs(Lang::Fr, false, false);
        assert_eq!(
            specs[1].libelle,
            tr(Lang::Fr, TrKey::TrayActionFavoriAjouter)
        );
    }

    #[test]
    fn libelle_favori_deja_favori() {
        let specs = actions_historique_specs(Lang::Fr, true, false);
        assert_eq!(
            specs[1].libelle,
            tr(Lang::Fr, TrKey::TrayActionFavoriRetirer)
        );
    }

    #[test]
    fn libelle_ban_pas_encore_banni() {
        let specs = actions_historique_specs(Lang::Fr, false, false);
        assert_eq!(specs[2].libelle, tr(Lang::Fr, TrKey::TrayActionBannir));
    }

    #[test]
    fn libelle_ban_deja_banni() {
        let specs = actions_historique_specs(Lang::Fr, false, true);
        assert_eq!(specs[2].libelle, tr(Lang::Fr, TrKey::TrayActionDebannir));
    }

    #[test]
    fn libelle_ouvrir_emplacement() {
        let specs = actions_historique_specs(Lang::Fr, false, false);
        assert_eq!(
            specs[3].libelle,
            tr(Lang::Fr, TrKey::TrayActionOuvrirEmplacement)
        );
    }

    #[test]
    fn actions_portees_ne_changent_pas_avec_les_etats() {
        for deja_favori in [false, true] {
            for deja_banni in [false, true] {
                let specs = actions_historique_specs(Lang::Fr, deja_favori, deja_banni);
                assert_eq!(specs[0].action, ActionHistorique::Afficher);
                assert_eq!(specs[1].action, ActionHistorique::Favori);
                assert_eq!(specs[2].action, ActionHistorique::Ban);
                assert_eq!(specs[3].action, ActionHistorique::OuvrirEmplacement);
            }
        }
    }

    #[test]
    fn longueur_toujours_egale_a_quatre_quels_que_soient_les_etats() {
        for deja_favori in [false, true] {
            for deja_banni in [false, true] {
                let specs = actions_historique_specs(Lang::Fr, deja_favori, deja_banni);
                assert_eq!(specs.len(), 4);
            }
        }
    }

    #[test]
    fn libelles_non_vides_dans_toutes_les_langues() {
        for lang in Lang::TOUTES {
            for deja_favori in [false, true] {
                for deja_banni in [false, true] {
                    let specs = actions_historique_specs(*lang, deja_favori, deja_banni);
                    for spec in &specs {
                        assert!(
                            !spec.libelle.is_empty(),
                            "libelle vide pour {lang:?} favori={deja_favori} banni={deja_banni}"
                        );
                    }
                }
            }
        }
    }
}
