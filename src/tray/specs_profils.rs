//! Type de cible et fonction pure de calcul du sous-menu tray "Profils"
//! (profils reels puis profil virtuel Favoris).

use crate::i18n::{tr, Lang, TrKey};
use crate::profil::Profil;

/// Cible d'un clic sur une entree du sous-menu tray "Profils" : soit un
/// profil REEL identifie par son nom BRUT, soit le profil VIRTUEL "Favoris"
/// (`Config::favoris_actif`).
///
/// Le profil virtuel n'a pas de nom, et un nom sentinelle (par exemple la
/// chaine "Favoris") serait AMBIGU : rien n'empeche l'utilisateur de nommer
/// un vrai profil "Favoris". Type dedie plutot qu'une convention de chaine :
/// le compilateur garantit l'exhaustivite du traitement des deux cibles
/// (voir le `match` sur `TrayAction::Profil` dans `app_update.rs`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum CibleProfil {
    /// Profil virtuel "Favoris" : rotation sur `State::favoris`, dossiers du
    /// profil reel inchanges.
    Favoris,
    /// Mode « Hors favoris » : scan du profil reel moins `State::favoris`.
    HorsFavoris,
    /// Profil reel, identifie par son nom BRUT (pas son libelle traduit,
    /// voir `crate::profil::libelle`).
    Reel(String),
}

/// Une entree calculee du sous-menu tray "Profils".
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct SpecProfil {
    pub libelle: String,
    pub coche: bool,
    pub cible: CibleProfil,
}

/// Calcule les entrees du sous-menu tray "Profils" : d'abord les profils
/// REELS dans l'ordre de `profils`, PUIS en dernier une entree unique pour
/// le profil VIRTUEL "Favoris" (lot 4c-c, chantier profils).
///
/// Fonction pure (testable) : le libelle d'un profil reel vient de
/// `crate::profil::libelle` (le profil de nom vide, profil par defaut
/// implicite, s'affiche traduit via `TrKey::ProfilDefaut`) ; le libelle de
/// l'entree Favoris est `tr(lang, TrKey::LibJouerFavoris)`.
///
/// Cochage EXCLUSIF entre les deux categories : l'entree Favoris est cochee
/// si et seulement si `favoris_actif` ; un profil reel est coche si et
/// seulement si son nom egale `actif` ET `favoris_actif` est faux. Le profil
/// reel reste actif "en arriere-plan" sous le mode favoris (ses dossiers
/// restent dans `config.folders`, voir `App::basculer_favoris`), mais cocher
/// les deux a la fois donnerait l'illusion de deux sources simultanees alors
/// qu'une seule alimente la rotation.
///
/// Liste de profils vide -> une seule entree (Favoris). Un `actif` qui ne
/// correspond a aucun profil ne coche aucun reel, sans repli implicite.
pub(crate) fn profil_specs(
    lang: Lang,
    profils: &[Profil],
    actif: &str,
    favoris_actif: bool,
    hors_favoris_actif: bool,
) -> Vec<SpecProfil> {
    let mut specs: Vec<SpecProfil> = profils
        .iter()
        .map(|p| SpecProfil {
            libelle: crate::profil::libelle(p, lang),
            coche: !favoris_actif && !hors_favoris_actif && p.nom == actif,
            cible: CibleProfil::Reel(p.nom.clone()),
        })
        .collect();
    specs.push(SpecProfil {
        libelle: tr(lang, TrKey::LibJouerFavoris).to_string(),
        coche: favoris_actif,
        cible: CibleProfil::Favoris,
    });
    specs.push(SpecProfil {
        libelle: tr(lang, TrKey::LibHorsFavoris).to_string(),
        coche: hors_favoris_actif,
        cible: CibleProfil::HorsFavoris,
    });
    specs
}

#[cfg(test)]
mod profil_specs_tests {
    use super::{profil_specs, CibleProfil};
    use crate::i18n::{tr, Lang, TrKey};
    use crate::profil::Profil;

    fn profil(nom: &str) -> Profil {
        Profil {
            nom: nom.to_owned(),
            folders: Vec::new(),
        }
    }

    #[test]
    fn liste_vide_donne_favoris_puis_hors_favoris() {
        let specs = profil_specs(Lang::Fr, &[], "", false, false);
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].cible, CibleProfil::Favoris);
        assert_eq!(specs[1].cible, CibleProfil::HorsFavoris);
        assert_eq!(specs[0].libelle, tr(Lang::Fr, TrKey::LibJouerFavoris));
        assert!(!specs[0].coche);
        assert!(!specs[1].coche);
    }

    #[test]
    fn ordre_reels_dabord_puis_favoris_en_dernier() {
        let profils = vec![profil("Travail"), profil("Detente"), profil("Voyage")];
        let specs = profil_specs(Lang::Fr, &profils, "Detente", false, false);
        assert_eq!(specs.len(), 5);
        assert_eq!(specs[0].cible, CibleProfil::Reel("Travail".to_owned()));
        assert_eq!(specs[1].cible, CibleProfil::Reel("Detente".to_owned()));
        assert_eq!(specs[2].cible, CibleProfil::Reel("Voyage".to_owned()));
        assert_eq!(specs[3].cible, CibleProfil::Favoris);
        assert_eq!(specs[4].cible, CibleProfil::HorsFavoris);
    }

    #[test]
    fn profil_nom_vide_affiche_le_libelle_traduit_fr() {
        let profils = vec![profil("")];
        let specs = profil_specs(Lang::Fr, &profils, "", false, false);
        assert_eq!(specs[0].libelle, "Profil par défaut");
        assert!(specs[0].coche);
    }

    #[test]
    fn profil_nom_vide_affiche_le_libelle_traduit_en() {
        let profils = vec![profil("")];
        let specs = profil_specs(Lang::En, &profils, "", false, false);
        assert_eq!(specs[0].libelle, "Default profile");
        assert!(specs[0].coche);
    }

    #[test]
    fn actif_sans_correspondance_aucun_reel_coche() {
        let profils = vec![profil("Travail"), profil("Detente")];
        let specs = profil_specs(Lang::Fr, &profils, "Inexistant", false, false);
        assert!(specs[..2].iter().all(|s| !s.coche));
        assert!(!specs[2].coche);
        assert!(!specs[3].coche);
    }

    #[test]
    fn mode_favoris_actif_aucun_reel_coche_et_favoris_coche() {
        let profils = vec![profil("Travail"), profil("Detente")];
        let specs = profil_specs(Lang::Fr, &profils, "Travail", true, false);
        assert!(specs[..2].iter().all(|s| !s.coche));
        assert!(specs[2].coche);
        assert!(!specs[3].coche);
    }

    #[test]
    fn mode_favoris_inactif_le_reel_actif_est_coche_et_favoris_ne_lest_pas() {
        let profils = vec![profil("Travail"), profil("Detente")];
        let specs = profil_specs(Lang::Fr, &profils, "Detente", false, false);
        assert!(!specs[0].coche);
        assert!(specs[1].coche);
        assert!(!specs[2].coche);
        assert!(!specs[3].coche);
    }

    #[test]
    fn mode_hors_favoris_coche_uniquement_hors() {
        let profils = vec![profil("Travail")];
        let specs = profil_specs(Lang::Fr, &profils, "Travail", false, true);
        assert!(!specs[0].coche);
        assert!(!specs[1].coche);
        assert!(specs[2].coche);
        assert_eq!(specs[2].cible, CibleProfil::HorsFavoris);
    }
}
