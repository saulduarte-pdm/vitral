//! Fonctions pures de calcul du contenu des futurs sous-menus tray par ecran
//! actif (lot 1 : uniquement des specs, aucun cablage muda/tray-icon -- voir
//! `src/tray/mod.rs` pour le sens de "spec" dans ce module).
//!
//! Chaque ecran actif aura, a terme (lot 2), un sous-menu contenant :
//! Bannir/Debannir le fond courant, Ajouter/Retirer des favoris, les quatre
//! items de seek video (uniquement si le fond courant est une video), puis
//! Corbeille et Ouvrir. Ce module ne fait que calculer ce contenu ; le cablage natif
//! (Submenu, MenuItem, handler) est un lot separe.

use crate::i18n::{tr, Lang, TrKey};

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

/// Retire en tete de `s` l'espace et la ponctuation de SEPARATION (deux-points
/// ASCII ou pleine largeur CJK, plages Unicode U+3000-U+303F et
/// U+FF00-U+FFEF), puis l'espace qui la suit. Les suffixes de traduction
/// (`TrayBanSuffixe` et consorts) sont concus pour etre colles derriere un
/// numero d'ecran ("Écran 1 : bannir ") ; ici le sous-menu porte deja le nom
/// de l'ecran dans son titre, la ponctuation de tete du suffixe est donc
/// superflue.
///
/// Ne retire qu'UN SEUL caractere de ponctuation (pas une boucle sur tous les
/// caracteres de ponctuation) : les suffixes de seek commencent par un signe
/// ("-10 min", "+1 min") qui est aussi de la ponctuation ASCII et doit rester
/// intact -- seul le separateur en tout debut de chaine (espace(s) puis un
/// deux-points) est vise.
fn nettoyer_suffixe(s: &str) -> &str {
    let est_deux_points = |c: char| {
        c == ':' || ('\u{3000}'..='\u{303F}').contains(&c) || ('\u{FF00}'..='\u{FFEF}').contains(&c)
    };
    let sans_espace_de_tete = s.trim_start_matches(char::is_whitespace);
    let sans_separateur = match sans_espace_de_tete.chars().next() {
        Some(c) if est_deux_points(c) => &sans_espace_de_tete[c.len_utf8()..],
        _ => sans_espace_de_tete,
    };
    sans_separateur.trim_start_matches(char::is_whitespace)
}

/// Met en majuscule le premier caractere Unicode de `s`, laisse le reste
/// inchange. Sur une chaine dont le premier caractere n'a pas de forme
/// majuscule (par exemple "-10 min", qui commence par un signe), la chaine
/// est renvoyee inchangee -- c'est le comportement attendu.
fn capitaliser(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(premiere) => premiere.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Etat du fond courant d'un ecran actif, utilise pour composer le contenu de
/// son sous-menu tray.
///
/// `nom` est le nom de fichier seul (pas le chemin), chaine vide si l'ecran
/// n'affiche rien actuellement. `est_video` indique si le fond courant est
/// une video (conditionne l'apparition des items de seek). `plus10_possible`
/// omet **+10 min** quand `seek_possible(..., 600, ...)` est faux (le tray
/// n'a pas de bouton grise). Les autres sauts restent hors fiche. Un bool
/// plutot que pos/duree : le cache `tray_ecrans_envoye` ne doit pas
/// reconstruire le menu natif a chaque tick.
///
/// Derive `PartialEq` : le lot 2 comparera un `Vec<EtatEcran>` a un cache pour
/// ne toucher au menu natif que sur un vrai changement (meme motif que
/// `EtatBanEcran`/`EtatFavoriEcran` dans l'ancienne implementation en menu
/// plat).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct EtatEcran {
    pub ecran: usize,
    pub nom: String,
    pub deja_banni: bool,
    pub deja_favori: bool,
    pub est_video: bool,
    pub plus10_possible: bool,
}

/// Action associee a un item du sous-menu tray d'un ecran.
///
/// Derive `Eq` (en plus de `PartialEq`) : `TrayAction` derive `Eq` et va
/// porter une variante `Ecran` contenant `ActionEcran` (lot 2), le derive de
/// `TrayAction` ne compilerait pas sinon.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum ActionEcran {
    Bannir,
    Favori,
    /// Saut video, en secondes signees (negatif = en arriere).
    Seek(i64),
    /// Envoie le fond courant a la Corbeille.
    Corbeille,
    Ouvrir,
}

/// Un item calcule d'un sous-menu tray par ecran.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct SpecItemEcran {
    pub libelle: String,
    pub action: ActionEcran,
}

/// Le sous-menu tray calcule pour un ecran actif.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct SpecSousMenuEcran {
    pub ecran: usize,
    pub titre: String,
    pub items: Vec<SpecItemEcran>,
}

/// Calcule le contenu des sous-menus tray par ecran actif, dans l'ordre de
/// `etats`.
///
/// Fonction pure (testable). Le titre du sous-menu est compose par SEGMENTS
/// traduits (prefixe + numero d'ecran 1-based), jamais par template a trous
/// (voir docs/archive/superpowers/specs/2026-07-18-i18n-design.md).
///
/// Si le fond courant de l'ecran est un favori (`deja_favori`) et qu'il n'est
/// pas un ecran noir (`nom` non vide), le titre est prefixe de l'etoile
/// Unicode U+2605. Glyphe systeme : le menu Win32 n'embarque pas Lucide ;
/// une `IconMenuItem` fuirait des GDI a chaque rotation (voir `set_ecrans`).
///
/// Items produits, dans cet ordre : Bannir/Debannir, Favori/Retirer favori,
/// puis -- uniquement si `est_video` -- les items de seek (-10, -1, +1, et
/// +10 minutes seulement si `seek_possible` pour +600 s), puis Corbeille,
/// puis Ouvrir. Un
/// `EtatEcran` de `nom` vide produit quand meme son sous-menu, avec des
/// libelles sans nom de fichier (`trim_end` evite tout espace parasite en
/// fin de libelle). Le tray n'a pas de bouton grise : +10 absent = saut
/// impossible. +1 et reculs restent toujours listes (hors fiche).
pub(crate) fn specs_sous_menus_ecrans(lang: Lang, etats: &[EtatEcran]) -> Vec<SpecSousMenuEcran> {
    let prefixe = tr(lang, TrKey::TraySeekEcranPrefixe);
    etats
        .iter()
        .map(|etat| {
            let titre = {
                let base = format!("{prefixe} {}", etat.ecran + 1);
                if etat.deja_favori && !etat.nom.is_empty() {
                    format!("\u{2605} {base}")
                } else {
                    base
                }
            };
            let nom_tronque = tronquer_nom(&etat.nom, 24);

            let suffixe_ban = if etat.deja_banni {
                tr(lang, TrKey::TrayDebanSuffixe)
            } else {
                tr(lang, TrKey::TrayBanSuffixe)
            };
            // Les suffixes traduits portent deja leur espace de separation en
            // fin de chaine (ils etaient concus pour etre colles directement
            // devant le nom de fichier dans l'ancien menu plat), d'ou la
            // concatenation directe sans espace ajoute.
            let libelle_ban = capitaliser(nettoyer_suffixe(suffixe_ban));
            let libelle_ban = format!("{libelle_ban}{nom_tronque}").trim_end().to_owned();

            let suffixe_favori = if etat.deja_favori {
                tr(lang, TrKey::TrayRetirerFavoriSuffixe)
            } else {
                tr(lang, TrKey::TrayFavoriSuffixe)
            };
            let libelle_favori = capitaliser(nettoyer_suffixe(suffixe_favori));
            let libelle_favori = format!("{libelle_favori}{nom_tronque}")
                .trim_end()
                .to_owned();

            let mut items = vec![
                SpecItemEcran {
                    libelle: libelle_ban,
                    action: ActionEcran::Bannir,
                },
                SpecItemEcran {
                    libelle: libelle_favori,
                    action: ActionEcran::Favori,
                },
            ];

            if etat.est_video {
                let seeks: [(TrKey, i64); 4] = [
                    (TrKey::TraySeekMoins10Suffixe, -600),
                    (TrKey::TraySeekMoins1Suffixe, -60),
                    (TrKey::TraySeekPlus1Suffixe, 60),
                    (TrKey::TraySeekPlus10Suffixe, 600),
                ];
                for (cle, secondes) in seeks {
                    if secondes == 600 && !etat.plus10_possible {
                        continue;
                    }
                    items.push(SpecItemEcran {
                        libelle: capitaliser(nettoyer_suffixe(tr(lang, cle))),
                        action: ActionEcran::Seek(secondes),
                    });
                }
            }

            let libelle_corbeille = if nom_tronque.is_empty() {
                tr(lang, TrKey::BtnCorbeille).to_owned()
            } else {
                format!("{} {nom_tronque}", tr(lang, TrKey::BtnCorbeille))
            };
            items.push(SpecItemEcran {
                libelle: libelle_corbeille,
                action: ActionEcran::Corbeille,
            });

            items.push(SpecItemEcran {
                libelle: tr(lang, TrKey::BtnOuvrir).to_owned(),
                action: ActionEcran::Ouvrir,
            });

            SpecSousMenuEcran {
                ecran: etat.ecran,
                titre,
                items,
            }
        })
        .collect()
}

#[cfg(test)]
mod tronquer_nom_tests {
    use super::tronquer_nom;

    #[test]
    fn nom_court_inchange() {
        assert_eq!(tronquer_nom("photo.jpg", 24), "photo.jpg");
    }

    #[test]
    fn nom_long_ajoute_points() {
        let nom = "x".repeat(30);
        let resultat = tronquer_nom(&nom, 24);
        assert_eq!(resultat, format!("{}...", "x".repeat(24)));
    }

    #[test]
    fn compte_les_caracteres_pas_les_octets() {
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
mod specs_sous_menus_ecrans_tests {
    use super::{specs_sous_menus_ecrans, ActionEcran, EtatEcran};
    use crate::i18n::Lang;

    fn etat_image(ecran: usize, nom: &str) -> EtatEcran {
        EtatEcran {
            ecran,
            nom: nom.to_owned(),
            deja_banni: false,
            deja_favori: false,
            est_video: false,
            plus10_possible: true,
        }
    }

    #[test]
    fn liste_vide_donne_vec_vide() {
        assert!(specs_sous_menus_ecrans(Lang::Fr, &[]).is_empty());
    }

    #[test]
    fn ecran_image_fr_quatre_items() {
        let etats = vec![etat_image(0, "photo.jpg")];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        assert_eq!(menus.len(), 1);
        let menu = &menus[0];
        assert_eq!(menu.ecran, 0);
        assert_eq!(menu.titre, "Écran 1");
        assert_eq!(menu.items.len(), 4);
        assert_eq!(menu.items[0].libelle, "Bannir photo.jpg");
        assert_eq!(menu.items[0].action, ActionEcran::Bannir);
        assert_eq!(menu.items[1].libelle, "Ajouter aux favoris photo.jpg");
        assert_eq!(menu.items[1].action, ActionEcran::Favori);
        assert_eq!(menu.items[2].libelle, "Corbeille photo.jpg");
        assert_eq!(menu.items[2].action, ActionEcran::Corbeille);
        assert_eq!(menu.items[3].libelle, "Ouvrir");
        assert_eq!(menu.items[3].action, ActionEcran::Ouvrir);
    }

    #[test]
    fn ecran_image_fr_corbeille_juste_avant_ouvrir() {
        let etats = vec![etat_image(0, "photo.jpg")];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        let items = &menus[0].items;
        let corbeille = items
            .iter()
            .position(|i| i.action == ActionEcran::Corbeille)
            .expect("corbeille");
        let ouvrir = items
            .iter()
            .position(|i| i.action == ActionEcran::Ouvrir)
            .expect("ouvrir");
        assert_eq!(corbeille + 1, ouvrir);
        assert_eq!(items[corbeille].libelle, "Corbeille photo.jpg");
    }

    #[test]
    fn ecran_video_fr_huit_items_ordre_des_seeks() {
        let etats = vec![EtatEcran {
            ecran: 0,
            nom: "clip.mp4".to_owned(),
            deja_banni: false,
            deja_favori: false,
            est_video: true,
            plus10_possible: true,
        }];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        let menu = &menus[0];
        assert_eq!(menu.items.len(), 8);
        assert_eq!(menu.items[2].action, ActionEcran::Seek(-600));
        assert_eq!(menu.items[2].libelle, "-10 min");
        assert_eq!(menu.items[3].action, ActionEcran::Seek(-60));
        assert_eq!(menu.items[3].libelle, "-1 min");
        assert_eq!(menu.items[4].action, ActionEcran::Seek(60));
        assert_eq!(menu.items[4].libelle, "+1 min");
        assert_eq!(menu.items[5].action, ActionEcran::Seek(600));
        assert_eq!(menu.items[5].libelle, "+10 min");
        assert_eq!(menu.items[6].action, ActionEcran::Corbeille);
        assert_eq!(menu.items[6].libelle, "Corbeille clip.mp4");
        assert_eq!(menu.items[7].action, ActionEcran::Ouvrir);
    }

    #[test]
    fn ecran_video_courte_omette_plus10() {
        let etats = vec![EtatEcran {
            ecran: 0,
            nom: "court.mp4".to_owned(),
            deja_banni: false,
            deja_favori: false,
            est_video: true,
            plus10_possible: false,
        }];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        let actions: Vec<_> = menus[0].items.iter().map(|i| i.action.clone()).collect();
        assert!(!actions.contains(&ActionEcran::Seek(600)));
        assert!(actions.contains(&ActionEcran::Seek(60)));
        assert_eq!(
            menus[0].items.last().map(|i| &i.action),
            Some(&ActionEcran::Ouvrir)
        );
    }

    #[test]
    fn ecran_video_assez_longue_garde_plus10() {
        let etats = vec![EtatEcran {
            ecran: 0,
            nom: "long.mp4".to_owned(),
            deja_banni: false,
            deja_favori: false,
            est_video: true,
            plus10_possible: true,
        }];
        let actions: Vec<_> = specs_sous_menus_ecrans(Lang::Fr, &etats)[0]
            .items
            .iter()
            .map(|i| i.action.clone())
            .collect();
        assert!(actions.contains(&ActionEcran::Seek(600)));
    }

    #[test]
    fn ecran_deja_banni_et_deja_favori_fr() {
        let etats = vec![EtatEcran {
            ecran: 0,
            nom: "photo.jpg".to_owned(),
            deja_banni: true,
            deja_favori: true,
            est_video: false,
            plus10_possible: true,
        }];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        let menu = &menus[0];
        assert_eq!(menu.items[0].libelle, "Débannir photo.jpg");
        assert_eq!(menu.items[1].libelle, "Retirer des favoris photo.jpg");
    }

    #[test]
    fn nom_vide_aucun_libelle_ne_finit_par_une_espace() {
        let etats = vec![etat_image(0, "")];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        for item in &menus[0].items {
            assert!(!item.libelle.ends_with(' '), "{:?}", item.libelle);
        }
        assert_eq!(menus[0].items[0].libelle, "Bannir");
        assert_eq!(menus[0].items[1].libelle, "Ajouter aux favoris");
    }

    #[test]
    fn ecran_image_en_titre_et_libelles_anglais() {
        let etats = vec![etat_image(0, "photo.jpg")];
        let menus = specs_sous_menus_ecrans(Lang::En, &etats);
        let menu = &menus[0];
        assert_eq!(menu.titre, "Screen 1");
        assert_eq!(menu.items[0].libelle, "Ban photo.jpg");
        assert_eq!(menu.items[1].libelle, "Add to favourites photo.jpg");
        assert_eq!(menu.items[2].libelle, "Recycle bin photo.jpg");
        assert_eq!(menu.items[3].libelle, "Open");
    }

    #[test]
    fn indice_ecran_non_contigu_titre_en_base_un() {
        let etats = vec![etat_image(2, "photo.jpg")];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        assert_eq!(menus[0].ecran, 2);
        assert_eq!(menus[0].titre, "Écran 3");
    }

    #[test]
    fn deux_ecrans_etoile_seulement_sur_le_favori() {
        let etats = vec![
            EtatEcran {
                ecran: 0,
                nom: "fav.jpg".to_owned(),
                deja_banni: false,
                deja_favori: true,
                est_video: false,
                plus10_possible: true,
            },
            etat_image(1, "autre.jpg"),
        ];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        assert_eq!(menus[0].titre, "\u{2605} Écran 1");
        assert_eq!(menus[1].titre, "Écran 2");
    }

    #[test]
    fn ecran_noir_pas_detoile_meme_si_deja_favori() {
        let etats = vec![EtatEcran {
            ecran: 0,
            nom: String::new(),
            deja_banni: false,
            deja_favori: true,
            est_video: false,
            plus10_possible: true,
        }];
        let menus = specs_sous_menus_ecrans(Lang::Fr, &etats);
        assert_eq!(menus[0].titre, "Écran 1");
    }

    #[test]
    fn favori_anglais_etoile_devant_screen() {
        let etats = vec![EtatEcran {
            ecran: 0,
            nom: "photo.jpg".to_owned(),
            deja_banni: false,
            deja_favori: true,
            est_video: false,
            plus10_possible: true,
        }];
        let menus = specs_sous_menus_ecrans(Lang::En, &etats);
        assert_eq!(menus[0].titre, "\u{2605} Screen 1");
    }
}
