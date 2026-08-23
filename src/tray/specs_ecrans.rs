//! Fonctions pures de calcul des libelles du menu tray par ecran actif :
//! items de seek, item "Bannir / Debannir" et item "Ajouter aux favoris /
//! Retirer des favoris". Regroupe aussi `tronquer_nom`, utilitaire partage
//! par ces trois familles de libelles (et par `specs_historique`).

use crate::i18n::{tr, Lang, TrKey};

/// Calcule les items de seek attendus pour les ecrans actifs donnes.
///
/// Fonction pure (testable) : pour chaque ecran actif i (indice 0-based, dans
/// l'ordre de `actifs`), produit trois entrees (ecran, secondes, libelle) :
/// -1 min (-60 s), +1 min (60 s) puis +10 min (600 s). Utilisee a la fois par
/// `Tray::new` et par `Tray::set_ecrans_actifs` pour ne jamais dupliquer la
/// regle de nommage.
/// Libelle compose par segments (prefixe traduit + numero + suffixe traduit),
/// jamais de template : voir docs/superpowers/specs/2026-07-18-i18n-design.md.
///
/// Le saut arriere passe par le meme chemin que les sauts avant : `secs` est
/// signe jusqu'a `video::seek_target`, qui ne borne que l'approche de la fin.
pub(crate) fn seek_specs(lang: Lang, actifs: &[usize]) -> Vec<(usize, i64, String)> {
    let mut specs = Vec::with_capacity(actifs.len() * 3);
    let prefixe = tr(lang, TrKey::TraySeekEcranPrefixe);
    for &i in actifs {
        specs.push((
            i,
            -60,
            format!(
                "{prefixe} {}{}",
                i + 1,
                tr(lang, TrKey::TraySeekMoins1Suffixe)
            ),
        ));
        specs.push((
            i,
            60,
            format!(
                "{prefixe} {}{}",
                i + 1,
                tr(lang, TrKey::TraySeekPlus1Suffixe)
            ),
        ));
        specs.push((
            i,
            600,
            format!(
                "{prefixe} {}{}",
                i + 1,
                tr(lang, TrKey::TraySeekPlus10Suffixe)
            ),
        ));
    }
    specs
}

/// Etat du fond courant d'un ecran actif, utilise pour composer le libelle
/// de l'item de menu tray "Bannir / Debannir".
///
/// `nom` est le nom de fichier seul (pas le chemin), chaine vide si l'ecran
/// n'affiche rien actuellement.
///
/// Derive `Clone, PartialEq, Debug` : compare par valeur le cache
/// `App::tray_ban_envoye` (via `app_media::etats_ban_ecrans`) pour eviter tout
/// appel au menu natif quand rien n'a change (voir `src/app_update.rs`).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct EtatBanEcran {
    pub ecran: usize,
    pub nom: String,
    pub deja_banni: bool,
}

/// Tronque `nom` a `max` CARACTERES (compte en `chars()`, pas en octets : les
/// noms de fichiers peuvent etre non ASCII). Renvoie `nom` inchange s'il fait
/// au plus `max` caracteres, sinon les `max` premiers caracteres suivis de
/// trois points ASCII.
pub(crate) fn tronquer_nom(nom: &str, max: usize) -> String {
    if nom.chars().count() <= max {
        return nom.to_owned();
    }
    let tronque: String = nom.chars().take(max).collect();
    format!("{tronque}...")
}

/// Calcule les items de menu "Bannir / Debannir le fond courant" attendus
/// pour les ecrans actifs donnes.
///
/// Fonction pure (testable), meme composition par segments que `seek_specs` :
/// prefixe traduit (`TraySeekEcranPrefixe`, reutilise), numero d'ecran,
/// suffixe traduit selon l'etat de bannissement (`TrayBanSuffixe` ou
/// `TrayDebanSuffixe`), puis le nom de fichier tronque a 24 caracteres. Si
/// `nom` est vide, le libelle est `trim_end` pour ne pas laisser d'espace
/// parasite en fin de chaine.
pub(crate) fn ban_specs(lang: Lang, etats: &[EtatBanEcran]) -> Vec<(usize, String)> {
    let prefixe = tr(lang, TrKey::TraySeekEcranPrefixe);
    let mut specs = Vec::with_capacity(etats.len());
    for etat in etats {
        let suffixe = if etat.deja_banni {
            tr(lang, TrKey::TrayDebanSuffixe)
        } else {
            tr(lang, TrKey::TrayBanSuffixe)
        };
        let nom_tronque = tronquer_nom(&etat.nom, 24);
        let label = format!("{prefixe} {}{suffixe}{nom_tronque}", etat.ecran + 1);
        specs.push((etat.ecran, label.trim_end().to_owned()));
    }
    specs
}

/// Etat du fond courant d'un ecran actif, utilise pour composer le libelle
/// de l'item de menu tray "Ajouter aux favoris / Retirer des favoris".
///
/// `nom` est le nom de fichier seul (pas le chemin), chaine vide si l'ecran
/// n'affiche rien actuellement.
///
/// Derive `Clone, PartialEq, Debug` : meme motif que `EtatBanEcran`, compare
/// par valeur un cache pour eviter tout appel au menu natif quand rien n'a
/// change (voir `src/app_update.rs`).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct EtatFavoriEcran {
    pub ecran: usize,
    pub nom: String,
    pub deja_favori: bool,
}

/// Calcule les items de menu "Ajouter aux favoris / Retirer des favoris"
/// attendus pour les ecrans actifs donnes.
///
/// Fonction pure (testable), STRICTEMENT calquee sur `ban_specs` : prefixe
/// traduit (`TraySeekEcranPrefixe`, reutilise), numero d'ecran, suffixe
/// traduit selon l'etat de favori (`TrayFavoriSuffixe` ou
/// `TrayRetirerFavoriSuffixe`), puis le nom de fichier tronque a 24
/// caracteres. Si `nom` est vide, le libelle est `trim_end` pour ne pas
/// laisser d'espace parasite en fin de chaine.
pub(crate) fn favoris_specs(lang: Lang, etats: &[EtatFavoriEcran]) -> Vec<(usize, String)> {
    let prefixe = tr(lang, TrKey::TraySeekEcranPrefixe);
    let mut specs = Vec::with_capacity(etats.len());
    for etat in etats {
        let suffixe = if etat.deja_favori {
            tr(lang, TrKey::TrayRetirerFavoriSuffixe)
        } else {
            tr(lang, TrKey::TrayFavoriSuffixe)
        };
        let nom_tronque = tronquer_nom(&etat.nom, 24);
        let label = format!("{prefixe} {}{suffixe}{nom_tronque}", etat.ecran + 1);
        specs.push((etat.ecran, label.trim_end().to_owned()));
    }
    specs
}

#[cfg(test)]
mod seek_specs_tests {
    use super::seek_specs;
    use crate::i18n::Lang;

    #[test]
    fn liste_vide_renvoie_vec_vide() {
        assert!(seek_specs(Lang::Fr, &[]).is_empty());
        assert!(seek_specs(Lang::En, &[]).is_empty());
    }

    #[test]
    fn deux_ecrans_contigus_fr() {
        let specs = seek_specs(Lang::Fr, &[0, 1]);
        assert_eq!(
            specs,
            vec![
                (0, -60, "Écran 1 : -1 min".to_owned()),
                (0, 60, "Écran 1 : +1 min".to_owned()),
                (0, 600, "Écran 1 : +10 min".to_owned()),
                (1, -60, "Écran 2 : -1 min".to_owned()),
                (1, 60, "Écran 2 : +1 min".to_owned()),
                (1, 600, "Écran 2 : +10 min".to_owned()),
            ]
        );
    }

    #[test]
    fn deux_ecrans_contigus_en() {
        let specs = seek_specs(Lang::En, &[0, 1]);
        assert_eq!(
            specs,
            vec![
                (0, -60, "Screen 1: -1 min".to_owned()),
                (0, 60, "Screen 1: +1 min".to_owned()),
                (0, 600, "Screen 1: +10 min".to_owned()),
                (1, -60, "Screen 2: -1 min".to_owned()),
                (1, 60, "Screen 2: +1 min".to_owned()),
                (1, 600, "Screen 2: +10 min".to_owned()),
            ]
        );
    }

    #[test]
    fn indices_non_contigus_fr() {
        let specs = seek_specs(Lang::Fr, &[2]);
        assert_eq!(
            specs,
            vec![
                (2, -60, "Écran 3 : -1 min".to_owned()),
                (2, 60, "Écran 3 : +1 min".to_owned()),
                (2, 600, "Écran 3 : +10 min".to_owned()),
            ]
        );
    }

    #[test]
    fn indices_non_contigus_en() {
        let specs = seek_specs(Lang::En, &[2]);
        assert_eq!(
            specs,
            vec![
                (2, -60, "Screen 3: -1 min".to_owned()),
                (2, 60, "Screen 3: +1 min".to_owned()),
                (2, 600, "Screen 3: +10 min".to_owned()),
            ]
        );
    }
}

#[cfg(test)]
mod ban_specs_tests {
    use super::{ban_specs, tronquer_nom, EtatBanEcran};
    use crate::i18n::Lang;

    #[test]
    fn liste_vide_renvoie_vec_vide() {
        assert!(ban_specs(Lang::Fr, &[]).is_empty());
        assert!(ban_specs(Lang::En, &[]).is_empty());
    }

    #[test]
    fn deux_ecrans_un_banni_fr() {
        let etats = vec![
            EtatBanEcran {
                ecran: 0,
                nom: "photo.jpg".to_owned(),
                deja_banni: false,
            },
            EtatBanEcran {
                ecran: 1,
                nom: "video.mp4".to_owned(),
                deja_banni: true,
            },
        ];
        let specs = ban_specs(Lang::Fr, &etats);
        assert_eq!(
            specs,
            vec![
                (0, "Écran 1 : bannir photo.jpg".to_owned()),
                (1, "Écran 2 : debannir video.mp4".to_owned()),
            ]
        );
    }

    #[test]
    fn deux_ecrans_un_banni_en() {
        let etats = vec![
            EtatBanEcran {
                ecran: 0,
                nom: "photo.jpg".to_owned(),
                deja_banni: false,
            },
            EtatBanEcran {
                ecran: 1,
                nom: "video.mp4".to_owned(),
                deja_banni: true,
            },
        ];
        let specs = ban_specs(Lang::En, &etats);
        assert_eq!(
            specs,
            vec![
                (0, "Screen 1: ban photo.jpg".to_owned()),
                (1, "Screen 2: unban video.mp4".to_owned()),
            ]
        );
    }

    #[test]
    fn nom_vide_sans_espace_final() {
        let etats = vec![EtatBanEcran {
            ecran: 0,
            nom: String::new(),
            deja_banni: false,
        }];
        let specs = ban_specs(Lang::Fr, &etats);
        assert_eq!(specs, vec![(0, "Écran 1 : bannir".to_owned())]);
        assert!(!specs[0].1.ends_with(' '));
    }

    #[test]
    fn tronquer_nom_court_inchange() {
        assert_eq!(tronquer_nom("photo.jpg", 24), "photo.jpg");
    }

    #[test]
    fn tronquer_nom_long_ajoute_points() {
        let nom = "x".repeat(30);
        let resultat = tronquer_nom(&nom, 24);
        assert_eq!(resultat, format!("{}...", "x".repeat(24)));
    }

    #[test]
    fn tronquer_nom_compte_les_caracteres_pas_les_octets() {
        // Chaque "e" accente est un seul caractere mais deux octets en UTF-8.
        let nom = "é".repeat(27);
        assert!(nom.len() > nom.chars().count()); // confirme le cas multi-octets
        let resultat = tronquer_nom(&nom, 24);
        let attendu = "é".repeat(24);
        assert_eq!(resultat, format!("{attendu}..."));
        assert_eq!(resultat.chars().count(), 27); // 24 + "..."
    }
}

#[cfg(test)]
mod favoris_specs_tests {
    use super::{favoris_specs, EtatFavoriEcran};
    use crate::i18n::Lang;

    #[test]
    fn liste_vide_renvoie_vec_vide() {
        assert!(favoris_specs(Lang::Fr, &[]).is_empty());
        assert!(favoris_specs(Lang::En, &[]).is_empty());
    }

    #[test]
    fn deux_ecrans_un_favori_fr() {
        let etats = vec![
            EtatFavoriEcran {
                ecran: 0,
                nom: "photo.jpg".to_owned(),
                deja_favori: false,
            },
            EtatFavoriEcran {
                ecran: 1,
                nom: "video.mp4".to_owned(),
                deja_favori: true,
            },
        ];
        let specs = favoris_specs(Lang::Fr, &etats);
        assert_eq!(
            specs,
            vec![
                (0, "Écran 1 : ajouter aux favoris photo.jpg".to_owned()),
                (1, "Écran 2 : retirer des favoris video.mp4".to_owned()),
            ]
        );
    }

    #[test]
    fn deux_ecrans_un_favori_en() {
        let etats = vec![
            EtatFavoriEcran {
                ecran: 0,
                nom: "photo.jpg".to_owned(),
                deja_favori: false,
            },
            EtatFavoriEcran {
                ecran: 1,
                nom: "video.mp4".to_owned(),
                deja_favori: true,
            },
        ];
        let specs = favoris_specs(Lang::En, &etats);
        assert_eq!(
            specs,
            vec![
                (0, "Screen 1: add to favourites photo.jpg".to_owned()),
                (1, "Screen 2: remove from favourites video.mp4".to_owned()),
            ]
        );
    }

    #[test]
    fn nom_vide_sans_espace_final() {
        let etats = vec![EtatFavoriEcran {
            ecran: 0,
            nom: String::new(),
            deja_favori: false,
        }];
        let specs = favoris_specs(Lang::Fr, &etats);
        assert_eq!(specs, vec![(0, "Écran 1 : ajouter aux favoris".to_owned())]);
        assert!(!specs[0].1.ends_with(' '));
    }
}
