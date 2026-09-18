//! Decision de `profile.set_active` : cas d'usage unique, pas d'I/O ACP.

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DecisionProfil {
    Appliquer { name: String },
    DejaDansLEtat,
    Inconnu,
}

pub(crate) fn decider_set_active(
    profil_actif: &str,
    favoris_actif: bool,
    hors_favoris_actif: bool,
    name: &str,
    connu: bool,
) -> DecisionProfil {
    if !connu {
        return DecisionProfil::Inconnu;
    }
    if name == profil_actif && !favoris_actif && !hors_favoris_actif {
        DecisionProfil::DejaDansLEtat
    } else {
        DecisionProfil::Appliquer {
            name: name.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inconnu_si_pas_dans_la_liste() {
        assert_eq!(
            decider_set_active("Travail", false, false, "Inexistant", false),
            DecisionProfil::Inconnu
        );
        assert_eq!(
            decider_set_active("Travail", true, false, "Inexistant", false),
            DecisionProfil::Inconnu
        );
    }

    #[test]
    fn deja_si_meme_nom_hors_des_deux_modes() {
        assert_eq!(
            decider_set_active("Travail", false, false, "Travail", true),
            DecisionProfil::DejaDansLEtat
        );
    }

    #[test]
    fn appliquer_si_meme_nom_en_hors_favoris() {
        assert_eq!(
            decider_set_active("Travail", false, true, "Travail", true),
            DecisionProfil::Appliquer {
                name: "Travail".to_owned()
            }
        );
    }

    #[test]
    fn appliquer_si_meme_nom_en_favoris() {
        assert_eq!(
            decider_set_active("Travail", true, false, "Travail", true),
            DecisionProfil::Appliquer {
                name: "Travail".to_owned()
            }
        );
    }

    #[test]
    fn appliquer_si_autre_nom_connu() {
        assert_eq!(
            decider_set_active("Travail", false, false, "Detente", true),
            DecisionProfil::Appliquer {
                name: "Detente".to_owned()
            }
        );
        assert_eq!(
            decider_set_active("Travail", true, false, "Detente", true),
            DecisionProfil::Appliquer {
                name: "Detente".to_owned()
            }
        );
    }
}
