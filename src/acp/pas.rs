//! Decision de `rotation.advance` / `rotation.previous` /
//! `rotation.advance_display` : pas d'I/O ACP.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionPas {
    Appliquer,
    RotationArretee,
}

pub(crate) fn decider_pas(running: bool, ecran_noir: bool) -> DecisionPas {
    if running && !ecran_noir {
        DecisionPas::Appliquer
    } else {
        DecisionPas::RotationArretee
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionPasEcran {
    /// Index interne (a partir de 0) de l'ecran a avancer.
    Appliquer {
        ecran: usize,
    },
    EcranInconnu,
    /// Rotation arretee, STOP, ecran indisponible ou rien a poser.
    Refuse,
}

/// `display` est le numero affiche par l'interface (M1, M2) : il part de 1.
pub(crate) fn decider_pas_ecran(actif: bool, displays: u32, display: u64) -> DecisionPasEcran {
    if display == 0 || display > u64::from(displays) {
        DecisionPasEcran::EcranInconnu
    } else if !actif {
        DecisionPasEcran::Refuse
    } else {
        DecisionPasEcran::Appliquer {
            ecran: (display - 1) as usize,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pas_ecran_suit_la_numerotation_affichee() {
        assert_eq!(
            decider_pas_ecran(true, 2, 1),
            DecisionPasEcran::Appliquer { ecran: 0 }
        );
        assert_eq!(
            decider_pas_ecran(true, 2, 2),
            DecisionPasEcran::Appliquer { ecran: 1 }
        );
    }

    #[test]
    fn pas_ecran_hors_bornes_est_inconnu() {
        for display in [0, 3, u64::MAX] {
            assert_eq!(
                decider_pas_ecran(true, 2, display),
                DecisionPasEcran::EcranInconnu
            );
        }
    }

    #[test]
    fn pas_ecran_refuse_si_inactif() {
        assert_eq!(decider_pas_ecran(false, 2, 1), DecisionPasEcran::Refuse);
    }

    #[test]
    fn arretee_si_pas_running() {
        assert_eq!(decider_pas(false, false), DecisionPas::RotationArretee);
    }

    #[test]
    fn appliquer_si_running() {
        assert_eq!(decider_pas(true, false), DecisionPas::Appliquer);
    }

    #[test]
    fn refuse_si_stop_arme() {
        assert_eq!(decider_pas(true, true), DecisionPas::RotationArretee);
        assert_eq!(decider_pas(false, true), DecisionPas::RotationArretee);
    }
}
