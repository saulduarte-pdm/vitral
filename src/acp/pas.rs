//! Decision de `rotation.advance` / `rotation.previous` : pas d'I/O ACP.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionPas {
    Appliquer,
    RotationArretee,
}

pub(crate) fn decider_pas(running: bool) -> DecisionPas {
    if running {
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
        assert_eq!(decider_pas(false), DecisionPas::RotationArretee);
    }

    #[test]
    fn appliquer_si_running() {
        assert_eq!(decider_pas(true), DecisionPas::Appliquer);
    }
}
