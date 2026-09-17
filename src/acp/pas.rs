//! Decision de `rotation.advance` / `rotation.previous` : pas d'I/O ACP.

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

#[cfg(test)]
mod tests {
    use super::*;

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
