//! Decision de `rotation.set_stop` : cas d'usage unique, pas d'I/O ACP.
//! Le bouton UI s'appelle STOP (ancien libelle NOIR).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionStop {
    Appliquer { enabled: bool },
    DejaDansLEtat,
    RotationArretee,
}

pub(crate) fn decider_set_stop(running: bool, ecran_noir: bool, enabled: bool) -> DecisionStop {
    if !running {
        return DecisionStop::RotationArretee;
    }
    if ecran_noir == enabled {
        DecisionStop::DejaDansLEtat
    } else {
        DecisionStop::Appliquer { enabled }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arretee_si_pas_running_true_ou_false() {
        assert_eq!(
            decider_set_stop(false, false, true),
            DecisionStop::RotationArretee
        );
        assert_eq!(
            decider_set_stop(false, false, false),
            DecisionStop::RotationArretee
        );
    }

    #[test]
    fn deja_si_meme_etat() {
        assert_eq!(
            decider_set_stop(true, true, true),
            DecisionStop::DejaDansLEtat
        );
        assert_eq!(
            decider_set_stop(true, false, false),
            DecisionStop::DejaDansLEtat
        );
    }

    #[test]
    fn appliquer_si_oppose() {
        assert_eq!(
            decider_set_stop(true, false, true),
            DecisionStop::Appliquer { enabled: true }
        );
        assert_eq!(
            decider_set_stop(true, true, false),
            DecisionStop::Appliquer { enabled: false }
        );
    }
}
