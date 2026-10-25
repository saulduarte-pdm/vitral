//! Persistance de l'historique des images deja affichees.
//!
//! Fichier distinct de la configuration : il change a chaque fond applique,
//! alors que `config.json` n'est ecrit que sur action utilisateur. L'isoler
//! garde la config propre et l'etat robuste au crash.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Etat persiste : ensemble des images deja affichees au moins une fois.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Chemins des images deja affichees (vues), serialises en liste.
    #[serde(default)]
    pub seen: Vec<PathBuf>,
    /// Chemins des images que le shell n'a pas su appliquer (formats illisibles,
    /// fichiers corrompus, videos renommees). Exclues du compteur et de la
    /// rotation jusqu'a "Tout reinitialiser le cycle". Detectees a l'echec
    /// d'application, pas au scan (l'extension seule ne suffit pas a les reperer).
    #[serde(default)]
    pub unreadable: Vec<PathBuf>,
    /// Amorce : les prochains medias que la rotation allait poser au moment
    /// de la derniere ecriture, un par ecran actif a cet instant. Permet au
    /// demarrage suivant de poser un fond immediatement, sans attendre le
    /// scan des dossiers (docs/archive/specs/2026-08-16-amorce-persistee-premiers-fonds.md).
    ///
    /// Ecrite a CHAQUE rotation (pas seulement a la fermeture) : une fermeture
    /// brutale (plantage, extinction Windows, kill) saute toute logique de
    /// fermeture propre, et c'est justement le cas ou l'amorce doit avoir ete
    /// deja persistee pour servir au prochain lancement.
    #[serde(default)]
    pub amorce: Vec<PathBuf>,
    /// Favoris : chemins marques comme favoris par l'utilisateur, quel que
    /// soit le profil actif au moment du marquage. Liste GLOBALE (pas par
    /// profil), comme `seen` et `unreadable` -- coherent avec le fait que le
    /// profil virtuel Favoris (voir `Config::favoris_actif`) n'est pas une
    /// entree de `config.profils` et n'a donc pas de portee propre.
    #[serde(default)]
    pub favoris: Vec<PathBuf>,
    /// Historique par source active (profil reel ou profil virtuel Favoris),
    /// persiste. Voir `src/historique.rs` pour le noyau pur qui lit et ecrit
    /// cette liste, et `App::historique` (`src/main.rs`) pour la forme en
    /// memoire (par ecran) que le lot suivant en tirera.
    #[serde(default)]
    pub historiques: Vec<crate::historique::HistoriqueProfil>,
    /// Heure de dernière pose et nombre de passages (HEURE / ×N).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub poses: Vec<crate::historique::PoseMeta>,
}

impl State {
    /// Charge l'etat depuis `path`, ou renvoie un etat vide si le fichier est
    /// absent ou invalide.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Ecrit l'etat sur disque. Appelee apres chaque fond applique et apres
    /// une reinitialisation.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, &json)?;
        std::fs::rename(&tmp, path)
    }
}

#[cfg(test)]
mod tests_persistance_0_15_1 {
    //! Filet de compatibilite persistee (phase 1 du chantier de remise en
    //! ordre).
    //!
    //! Pendant du module homonyme de `src/config.rs`, pour `state.json`. Plus
    //! simple : `State::load` n'applique ni clamp ni normalisation, seulement
    //! les defauts serde des champs absents. Un `state.json` ancien recharge
    //! puis reecrit ressort donc deja stable.

    use super::*;
    use crate::historique::{CleHistorique, HistoriqueProfil};
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Racine des fixtures, resolue a la compilation depuis la racine du crate.
    const RACINE_FIXTURES: &str =
        concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/persistance-0.15.1");

    /// Chemin d'une fixture par son nom de fichier.
    fn fixture(nom: &str) -> PathBuf {
        Path::new(RACINE_FIXTURES).join(nom)
    }

    /// Genere un chemin de fichier temporaire unique (meme motif que le module
    /// `tests` voisin, duplique parce qu'un module frere n'est pas visible).
    fn temp_path(tag: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "wr_persist_st_{tag}_{}_{n}.json",
            std::process::id()
        ))
    }

    /// Valeur `State` attendue pour `state-complet.json`.
    fn state_complet_attendu() -> State {
        State {
            seen: vec![
                PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds\aurore.jpg"),
                PathBuf::from(r"D:\Art\Reference\etude-mains.png"),
                PathBuf::from(r"D:\Art\Paysages\falaise.webp"),
            ],
            unreadable: vec![PathBuf::from(r"D:\Art\Reference\croquis-corrompu.jpg")],
            amorce: vec![
                PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds\aurore.jpg"),
                PathBuf::from(r"D:\Art\Paysages\falaise.webp"),
            ],
            favoris: vec![
                PathBuf::from(r"D:\Art\Paysages\falaise.webp"),
                PathBuf::from(r"E:\Photos\Vacances\port.jpg"),
            ],
            historiques: vec![
                HistoriqueProfil {
                    cle: CleHistorique::Favoris,
                    ecrans: vec![vec![
                        PathBuf::from(r"D:\Art\Paysages\falaise.webp"),
                        PathBuf::from(r"E:\Photos\Vacances\port.jpg"),
                    ]],
                },
                HistoriqueProfil {
                    cle: CleHistorique::Profil("Travail".to_string()),
                    ecrans: vec![
                        vec![
                            PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds\aurore.jpg"),
                            PathBuf::from(r"D:\Art\Reference\etude-mains.png"),
                        ],
                        vec![],
                    ],
                },
            ],
            poses: Vec::new(),
        }
    }

    // (a) Chaque fixture existe et se charge sans erreur ni panique.

    #[test]
    fn les_trois_fixtures_existent_et_se_chargent() {
        for nom in [
            "state-complet.json",
            "state-ancien-sans-historiques-ni-favoris.json",
            "state-tres-ancien-seen-seulement.json",
        ] {
            let path = fixture(nom);
            assert!(path.is_file(), "fixture manquante : {}", path.display());
            let brut = std::fs::read_to_string(&path).unwrap();
            // `State::load` avale silencieusement un fichier illisible en
            // rendant `State::default()` : sans ce controle, une fixture
            // corrompue passerait pour un chargement reussi.
            serde_json::from_str::<serde_json::Value>(&brut)
                .unwrap_or_else(|e| panic!("fixture {nom} n'est pas du JSON valide : {e}"));
            let loaded = State::load(&path);
            assert!(
                !loaded.seen.is_empty(),
                "fixture {nom} : `seen` ne doit pas retomber sur le defaut vide"
            );
        }
    }

    // (b) Assertions semantiques champ par champ sur la fixture complete.

    #[test]
    fn state_complet_charge_chaque_champ_verbatim() {
        let loaded = State::load(&fixture("state-complet.json"));
        let attendu = state_complet_attendu();

        assert_eq!(loaded.seen, attendu.seen);
        assert_eq!(loaded.unreadable, attendu.unreadable);
        assert_eq!(loaded.amorce, attendu.amorce);
        assert_eq!(loaded.favoris, attendu.favoris);
        assert_eq!(loaded.historiques.len(), 2);
        // Les deux variantes de `CleHistorique` sont couvertes : la variante
        // unitaire `Favoris` (chaine JSON "Favoris") et la variante a charge
        // utile `Profil(s)` (objet JSON {"Profil": s}).
        assert_eq!(loaded.historiques[0].cle, CleHistorique::Favoris);
        assert_eq!(loaded.historiques[0].ecrans, attendu.historiques[0].ecrans);
        assert_eq!(
            loaded.historiques[1].cle,
            CleHistorique::Profil("Travail".to_string())
        );
        assert_eq!(loaded.historiques[1].ecrans, attendu.historiques[1].ecrans);
        // Un ecran sans historique reste une sous-liste VIDE, pas une absence.
        assert_eq!(loaded.historiques[1].ecrans.len(), 2);
        assert!(loaded.historiques[1].ecrans[1].is_empty());

        assert_eq!(loaded, attendu);
    }

    // (c) Migration non destructive d'un etat ancien.

    #[test]
    fn state_ancien_preserve_ses_champs_et_migre_le_reste_vers_les_defauts() {
        let loaded = State::load(&fixture("state-ancien-sans-historiques-ni-favoris.json"));

        // Aucun champ present en entree n'est perdu ni altere.
        assert_eq!(
            loaded.seen,
            vec![
                PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds\aurore.jpg"),
                PathBuf::from(r"D:\Art\Reference\etude-mains.png"),
            ]
        );
        assert_eq!(
            loaded.unreadable,
            vec![PathBuf::from(r"D:\Art\Reference\croquis-corrompu.jpg")]
        );
        assert_eq!(
            loaded.amorce,
            vec![PathBuf::from(
                r"C:\Users\Utilisateur\Pictures\Fonds\aurore.jpg"
            )]
        );

        // Les champs ajoutes depuis portent leur defaut : la liste vide. A la
        // difference de `Config`, aucun champ de `State` n'a de defaut non
        // trivial -- tous sont des `Vec` et tous valent vide quand ils sont
        // absents du JSON.
        assert!(loaded.favoris.is_empty());
        assert!(loaded.historiques.is_empty());
    }

    // (d) Generation la plus ancienne : `seen` seul.

    #[test]
    fn state_tres_ancien_preserve_seen_et_complete_tous_les_autres_champs() {
        let loaded = State::load(&fixture("state-tres-ancien-seen-seulement.json"));

        assert_eq!(
            loaded.seen,
            vec![
                PathBuf::from(r"C:\Users\Utilisateur\Pictures\Fonds\aurore.jpg"),
                PathBuf::from(r"D:\Art\Paysages\falaise.webp"),
            ]
        );
        // Cas distinct de (c) : ici meme `unreadable` est absent.
        assert!(loaded.unreadable.is_empty());
        assert!(loaded.amorce.is_empty());
        assert!(loaded.favoris.is_empty());
        assert!(loaded.historiques.is_empty());
    }

    // (e) Cycle sauvegarde -> rechargement, par fixture.

    #[test]
    fn cycle_save_reload_est_stable_pour_chaque_fixture() {
        // Egalite semantique normalisee (pas octet pour octet) : la fixture est
        // en pretty pour rester lisible en depot, alors que `State::save` ecrit
        // du compact. Le format d'ecriture n'affecte pas la semantique.
        for nom in [
            "state-complet.json",
            "state-ancien-sans-historiques-ni-favoris.json",
            "state-tres-ancien-seen-seulement.json",
        ] {
            let premier = State::load(&fixture(nom));
            let temp = temp_path("cycle");
            premier.save(&temp).unwrap();
            let recharge = State::load(&temp);
            assert_eq!(premier, recharge, "cycle instable pour {nom}");
            let _ = std::fs::remove_file(&temp);
        }
    }

    // (f) Canari sur les noms de champs persistes.

    #[test]
    fn les_cles_json_de_state_sont_exactement_celles_attendues() {
        // Ce test doit echouer si un champ est renomme/supprime/deplace. Si le
        // renommage est intentionnel, mets a jour cette liste ET ajoute un test
        // de migration pour l'ancien nom.
        let valeur = serde_json::to_value(state_complet_attendu()).unwrap();
        let objet = valeur
            .as_object()
            .expect("State doit serialiser en objet JSON");
        let mut cles: Vec<&str> = objet.keys().map(String::as_str).collect();
        cles.sort_unstable();

        let mut attendues = vec!["seen", "unreadable", "amorce", "favoris", "historiques"];
        attendues.sort_unstable();
        assert_eq!(
            cles, attendues,
            "l'ensemble des champs persistes de State a change"
        );

        // Canari de FORME : un regroupement en bloc de domaine ne doit pas
        // introduire d'imbrication dans la serialisation.
        assert!(objet["seen"].is_array());
        assert!(objet["unreadable"].is_array());
        assert!(objet["amorce"].is_array());
        assert!(objet["favoris"].is_array());
        assert!(objet["historiques"].is_array());

        // `HistoriqueProfil` garde ses deux champs, et `CleHistorique` ses deux
        // formes serialisees : chaine nue pour `Favoris`, objet a une cle pour
        // `Profil(s)` (enum a tag externe, defaut serde).
        let entree = objet["historiques"][0].as_object().unwrap();
        let mut cles_entree: Vec<&str> = entree.keys().map(String::as_str).collect();
        cles_entree.sort_unstable();
        assert_eq!(cles_entree, vec!["cle", "ecrans"]);
        assert_eq!(objet["historiques"][0]["cle"], serde_json::json!("Favoris"));
        assert_eq!(
            objet["historiques"][1]["cle"],
            serde_json::json!({ "Profil": "Travail" })
        );
        assert!(objet["historiques"][1]["ecrans"].is_array());
        assert!(objet["historiques"][1]["ecrans"][0].is_array());
    }

    // (g) Comparaison structurelle sur la fixture au format courant.

    #[test]
    fn state_complet_se_reecrit_a_l_identique_structurellement() {
        // Choix : comparaison STRUCTURELLE (`serde_json::Value`) et non octet
        // pour octet. Motif : `State::save` ecrit du JSON COMPACT
        // (`serde_json::to_string`), alors que la fixture versionnee est en
        // pretty pour rester relisible en revue. Une comparaison d'octets ne
        // testerait donc que la mise en forme, pas le format persiste.
        // L'egalite de `serde_json::Value` compare bien les noms de cles, les
        // formes imbriquees et les valeurs, ordre des elements de tableau
        // compris -- c'est ce qui est verrouille ici.
        let chemin_fixture = fixture("state-complet.json");
        let loaded = State::load(&chemin_fixture);
        let temp = temp_path("structurel");
        loaded.save(&temp).unwrap();

        let attendu: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&chemin_fixture).unwrap()).unwrap();
        let obtenu: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&temp).unwrap()).unwrap();
        assert_eq!(
            obtenu, attendu,
            "la reecriture de state-complet.json doit etre structurellement identique a la fixture"
        );
        let _ = std::fs::remove_file(&temp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Genere un chemin de fichier temporaire unique (sans dependance externe).
    fn temp_path(tag: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("wr_state_{tag}_{}_{n}.json", std::process::id()))
    }

    #[test]
    fn round_trip_preserve_les_donnees() {
        let path = temp_path("roundtrip");
        let state = State {
            seen: vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("D:/b/y.png")],
            unreadable: vec![PathBuf::from("C:/a/casse.webp")],
            amorce: vec![PathBuf::from("C:/a/prochaine.jpg")],
            favoris: vec![PathBuf::from("C:/a/favori.jpg")],
            historiques: Vec::new(),
            poses: Vec::new(),
        };
        state.save(&path).unwrap();
        let loaded = State::load(&path);
        assert_eq!(state, loaded);
        assert_eq!(loaded.amorce, vec![PathBuf::from("C:/a/prochaine.jpg")]);
        assert_eq!(loaded.favoris, vec![PathBuf::from("C:/a/favori.jpg")]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_historiques_migre_vers_vide_sans_perdre_les_autres_champs() {
        // Ancien etat (anterieur au chantier historique par profil) : champ
        // absent -> vide, sans perdre seen, unreadable, amorce ni favoris.
        let path = temp_path("migr_historiques");
        std::fs::write(
            &path,
            r#"{"seen":["C:/a/x.jpg"],"unreadable":["C:/a/y.webp"],"amorce":["C:/a/z.jpg"],"favoris":["C:/a/f.jpg"]}"#,
        )
        .unwrap();
        let loaded = State::load(&path);
        assert_eq!(loaded.seen, vec![PathBuf::from("C:/a/x.jpg")]);
        assert_eq!(loaded.unreadable, vec![PathBuf::from("C:/a/y.webp")]);
        assert_eq!(loaded.amorce, vec![PathBuf::from("C:/a/z.jpg")]);
        assert_eq!(loaded.favoris, vec![PathBuf::from("C:/a/f.jpg")]);
        assert!(loaded.historiques.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn round_trip_preserve_les_historiques_avec_les_deux_variantes_de_cle() {
        use crate::historique::{CleHistorique, HistoriqueProfil};
        let path = temp_path("roundtrip_historiques");
        let state = State {
            historiques: vec![
                HistoriqueProfil {
                    cle: CleHistorique::Favoris,
                    ecrans: vec![vec![PathBuf::from("C:/a/f.jpg")]],
                },
                HistoriqueProfil {
                    cle: CleHistorique::Profil("Travail".to_string()),
                    ecrans: vec![vec![PathBuf::from("C:/a/t.jpg")], vec![]],
                },
            ],
            ..State::default()
        };
        state.save(&path).unwrap();
        let loaded = State::load(&path);
        assert_eq!(state, loaded);
        assert_eq!(loaded.historiques.len(), 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_favoris_migre_vers_vide_sans_perdre_les_autres_champs() {
        // Ancien etat (anterieur au chantier favoris) : champ absent -> vide,
        // sans perdre seen, unreadable ni amorce.
        let path = temp_path("migr_favoris");
        std::fs::write(
            &path,
            r#"{"seen":["C:/a/x.jpg"],"unreadable":["C:/a/y.webp"],"amorce":["C:/a/z.jpg"]}"#,
        )
        .unwrap();
        let loaded = State::load(&path);
        assert_eq!(loaded.seen, vec![PathBuf::from("C:/a/x.jpg")]);
        assert_eq!(loaded.unreadable, vec![PathBuf::from("C:/a/y.webp")]);
        assert_eq!(loaded.amorce, vec![PathBuf::from("C:/a/z.jpg")]);
        assert!(loaded.favoris.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_amorce_migre_vers_vide_sans_perdre_seen_ni_unreadable() {
        // Ancien etat (anterieur a l'amorce persistee) : champ absent -> vide,
        // sans perdre seen ni unreadable.
        let path = temp_path("migr_amorce");
        std::fs::write(
            &path,
            r#"{"seen":["C:/a/x.jpg"],"unreadable":["C:/a/y.webp"]}"#,
        )
        .unwrap();
        let loaded = State::load(&path);
        assert_eq!(loaded.seen, vec![PathBuf::from("C:/a/x.jpg")]);
        assert_eq!(loaded.unreadable, vec![PathBuf::from("C:/a/y.webp")]);
        assert!(loaded.amorce.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_unreadable_migre_vers_vide() {
        // Ancien etat (anterieur au suivi des illisibles) : champ absent -> vide,
        // sans perdre les images deja vues.
        let path = temp_path("migr_unreadable");
        std::fs::write(&path, r#"{"seen":["C:/a/x.jpg"]}"#).unwrap();
        let loaded = State::load(&path);
        assert_eq!(loaded.seen, vec![PathBuf::from("C:/a/x.jpg")]);
        assert!(loaded.unreadable.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fichier_absent_renvoie_vide() {
        let path = temp_path("absent");
        let _ = std::fs::remove_file(&path); // garantit l'absence
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        assert_eq!(loaded, State::default());
    }

    #[test]
    fn fichier_invalide_renvoie_vide() {
        let path = temp_path("invalide");
        std::fs::write(&path, "ceci n'est pas du json").unwrap();
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn json_sans_champ_seen_migre_vers_vide() {
        let path = temp_path("migr");
        std::fs::write(&path, "{}").unwrap();
        let loaded = State::load(&path);
        assert!(loaded.seen.is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn save_ecrit_json_compact() {
        let path = temp_path("compact");
        let original = State {
            seen: vec![PathBuf::from("C:/a/x.jpg"), PathBuf::from("D:/b/y.png")],
            unreadable: vec![PathBuf::from("C:/a/casse.webp")],
            amorce: vec![PathBuf::from("C:/a/prochaine.jpg")],
            favoris: vec![PathBuf::from("C:/a/favori.jpg")],
            historiques: Vec::new(),
            poses: Vec::new(),
        };
        original.save(&path).unwrap();
        let json = std::fs::read_to_string(&path).unwrap();
        // Le JSON compact ne contient aucun saut de ligne.
        assert!(
            !json.contains('\n'),
            "save() doit ecrire du JSON compact (sans saut de ligne)"
        );
        // La deserialisation doit reproduire l'original.
        let reloaded = State::load(&path);
        assert_eq!(original, reloaded, "round-trip doit preserver les donnees");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn canari_poses_non_vide() {
        let mut state = State::default();
        state.poses.push(crate::historique::PoseMeta {
            path: PathBuf::from("test.jpg"),
            n: 1,
            at: 1234567890,
        });
        let json = serde_json::to_string(&state).unwrap();
        assert!(json.contains("\"poses\""));
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(parsed["poses"].is_array());
        assert_eq!(parsed["poses"].as_array().unwrap().len(), 1);
    }
}
