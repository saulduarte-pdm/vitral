//! Decision de `rotation.set_noir` : cas d'usage unique, pas d'I/O ACP.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionNoir {
    Appliquer { enabled: bool },
    DejaDansLEtat,
    RotationArretee,
}

pub(crate) fn decider_set_noir(
    running: bool,
    ecran_noir: bool,
    enabled: bool,
) -> DecisionNoir {
    if !running {
        return DecisionNoir::RotationArretee;
    }
    if ecran_noir == enabled {
        DecisionNoir::DejaDansLEtat
    } else {
        DecisionNoir::Appliquer { enabled }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arretee_si_pas_running_true_ou_false() {
        assert_eq!(
            decider_set_noir(false, false, true),
            DecisionNoir::RotationArretee
        );
        assert_eq!(
            decider_set_noir(false, false, false),
            DecisionNoir::RotationArretee
        );
    }

    #[test]
    fn deja_si_meme_etat() {
        assert_eq!(
            decider_set_noir(true, true, true),
            DecisionNoir::DejaDansLEtat
        );
        assert_eq!(
            decider_set_noir(true, false, false),
            DecisionNoir::DejaDansLEtat
        );
    }

    #[test]
    fn appliquer_si_oppose() {
        assert_eq!(
            decider_set_noir(true, false, true),
            DecisionNoir::Appliquer { enabled: true }
        );
        assert_eq!(
            decider_set_noir(true, true, false),
            DecisionNoir::Appliquer { enabled: false }
        );
    }
}
