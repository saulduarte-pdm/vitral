//! Verification non bloquante de l'integrite de mpv.exe.
//!
//! Le binaire mpv.exe est pose a cote de vitral.exe (voir `video::mpv_path`)
//! et lance sans aucune verification. Ce module calcule l'empreinte SHA256 du
//! fichier trouve et la compare a une empreinte de reference compilee dans le
//! binaire (`option_env!("VITRAL_MPV_SHA256")`), pour informer l'utilisateur
//! sans jamais bloquer le lancement de la video (voir
//! docs/archive/specs/2026-07-20-p4-confiance-mpv.md).
//!
//! Le cablage est fait (lot 2) : `App` porte un champ partage (voir
//! `main.rs`), le calcul est declenche en tache de fond au premier lancement
//! video (`app_media.rs`), et la page Parametres affiche le resultat
//! (`ui_parametres.rs`) sans jamais le recalculer.

use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Etat de la verification d'integrite de mpv.exe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatIntegriteMpv {
    /// Empreinte de reference presente et egale a l'empreinte calculee.
    Conforme,
    /// Empreinte de reference presente et differente de l'empreinte calculee :
    /// mpv.exe a ete remplace. La video se lance quand meme.
    NonConforme,
    /// Aucune empreinte de reference compilee (build depuis les sources) :
    /// seule l'empreinte calculee est affichee, sans jugement.
    Inconnu,
    /// Echec de lecture ou de hachage du fichier mpv.exe.
    Indisponible,
}

/// Compare l'empreinte attendue (compilee dans le binaire) a l'empreinte
/// calculee (lue sur le mpv.exe trouve a cote de l'executable) et renvoie
/// l'etat qui en resulte. Fonction pure, aucune IO.
///
/// `calcule` a `None` (echec de lecture ou de hachage) prime sur tout le
/// reste et renvoie toujours `Indisponible`. La comparaison est insensible
/// a la casse et ignore les espaces de bord : une empreinte peut arriver en
/// majuscules depuis PowerShell `Get-FileHash` et en minuscules depuis sha2.
/// Une chaine `attendu` vide ou uniquement composee d'espaces est traitee
/// comme `None` : c'est ce que produit une variable d'environnement definie
/// mais vide.
pub fn evaluer(attendu: Option<&str>, calcule: Option<&str>) -> EtatIntegriteMpv {
    let Some(calcule) = calcule else {
        return EtatIntegriteMpv::Indisponible;
    };
    let attendu = attendu.map(str::trim).filter(|s| !s.is_empty());
    let Some(attendu) = attendu else {
        return EtatIntegriteMpv::Inconnu;
    };
    if attendu.eq_ignore_ascii_case(calcule.trim()) {
        EtatIntegriteMpv::Conforme
    } else {
        EtatIntegriteMpv::NonConforme
    }
}

/// Calcule l'empreinte SHA256 du fichier a `chemin`, en hexadecimal minuscule.
///
/// Lecture en flux par tampon de 64 Kio : jamais de chargement integral en
/// memoire (le fichier mpv.exe fait environ 40 Mo, contrainte de sobriete
/// memoire du projet). Renvoie `None` en cas d'erreur d'ouverture ou de
/// lecture.
pub fn calculer_sha256(chemin: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};

    let mut fichier = std::fs::File::open(chemin).ok()?;
    let mut hasher = Sha256::new();
    let mut tampon = [0u8; 64 * 1024];
    loop {
        let n = fichier.read(&mut tampon).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&tampon[..n]);
    }
    let empreinte = hasher.finalize();
    Some(empreinte.iter().map(|x| format!("{x:02x}")).collect())
}

/// Empreinte de reference compilee dans le binaire, ou `None` pour un build
/// depuis les sources (aucune valeur fournie a VITRAL_MPV_SHA256 au moment
/// de la compilation).
pub fn empreinte_attendue() -> Option<&'static str> {
    option_env!("VITRAL_MPV_SHA256")
}

/// Resultat de la verification : l'etat obtenu et l'empreinte calculee (pour
/// affichage, y compris quand l'etat est `Inconnu`). Pose une seule fois par
/// le thread de fond ; `None` tant qu'aucune video n'a encore ete lancee.
pub type Resultat = (EtatIntegriteMpv, Option<String>);

/// Etat partage entre le thread de calcul et l'UI. `Arc<Mutex<..>>` : un seul
/// thread de calcul ecrit une seule fois par execution (voir
/// `app_media::apply_media_on`), l'UI (page Parametres) lit sans jamais
/// declencher de calcul.
pub type ResultatPartage = Arc<Mutex<Option<Resultat>>>;

/// Cree l'etat partage initial (vide : aucun calcul n'a encore eu lieu).
pub fn nouveau_resultat_partage() -> ResultatPartage {
    Arc::new(Mutex::new(None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Genere un chemin de fichier temporaire unique (sans dependance externe).
    fn temp_path(tag: &str) -> std::path::PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "vitral_mpvint_{tag}_{}_{n}.bin",
            std::process::id()
        ))
    }

    // --- evaluer : les quatre etats ---

    #[test]
    fn evaluer_conforme_quand_empreintes_egales() {
        assert_eq!(
            evaluer(Some("abcd1234"), Some("abcd1234")),
            EtatIntegriteMpv::Conforme
        );
    }

    #[test]
    fn evaluer_non_conforme_quand_empreintes_differentes() {
        assert_eq!(
            evaluer(Some("abcd1234"), Some("ffff0000")),
            EtatIntegriteMpv::NonConforme
        );
    }

    #[test]
    fn evaluer_inconnu_quand_aucune_empreinte_de_reference() {
        assert_eq!(evaluer(None, Some("abcd1234")), EtatIntegriteMpv::Inconnu);
    }

    #[test]
    fn evaluer_indisponible_quand_calcul_echoue() {
        // calcule = None prime sur tout le reste, y compris sur un attendu
        // valide : Indisponible, et non Inconnu ni NonConforme.
        assert_eq!(
            evaluer(Some("abcd1234"), None),
            EtatIntegriteMpv::Indisponible
        );
        assert_eq!(evaluer(None, None), EtatIntegriteMpv::Indisponible);
    }

    // --- evaluer : cas particuliers de comparaison ---

    #[test]
    fn evaluer_conforme_malgre_casse_mixte() {
        assert_eq!(
            evaluer(Some("ABCD1234"), Some("abcd1234")),
            EtatIntegriteMpv::Conforme
        );
    }

    #[test]
    fn evaluer_conforme_malgre_espaces_de_bord() {
        assert_eq!(
            evaluer(Some("  abcd1234  "), Some(" abcd1234 ")),
            EtatIntegriteMpv::Conforme
        );
    }

    #[test]
    fn evaluer_inconnu_quand_attendu_vide_ou_espaces() {
        assert_eq!(
            evaluer(Some(""), Some("abcd1234")),
            EtatIntegriteMpv::Inconnu
        );
        assert_eq!(
            evaluer(Some("   "), Some("abcd1234")),
            EtatIntegriteMpv::Inconnu
        );
    }

    // --- calculer_sha256 ---

    #[test]
    fn calculer_sha256_vecteur_de_test_abc() {
        let path = temp_path("abc");
        std::fs::write(&path, b"abc").unwrap();
        let empreinte = calculer_sha256(&path);
        assert_eq!(
            empreinte.as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn calculer_sha256_none_si_fichier_inexistant() {
        let path = temp_path("absent");
        let _ = std::fs::remove_file(&path);
        assert_eq!(calculer_sha256(&path), None);
    }
}
