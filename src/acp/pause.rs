//! Decision de `rotation.set_paused` : cycle de rotation, pas mpv.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionPause {
    Appliquer { paused: bool },
    DejaDansLEtat,
    RotationArretee,
}

pub(crate) fn decider_set_paused(running: bool, deja_pause: bool, paused: bool) -> DecisionPause {
    if !running {
        return DecisionPause::RotationArretee;
    }
    if deja_pause == paused {
        return DecisionPause::DejaDansLEtat;
    }
    DecisionPause::Appliquer { paused }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignore_si_rotation_arretee() {
        assert_eq!(
            decider_set_paused(false, false, true),
            DecisionPause::RotationArretee
        );
    }

    #[test]
    fn no_op_si_deja_pause() {
        assert_eq!(
            decider_set_paused(true, true, true),
            DecisionPause::DejaDansLEtat
        );
    }

    #[test]
    fn no_op_si_deja_actif() {
        assert_eq!(
            decider_set_paused(true, false, false),
            DecisionPause::DejaDansLEtat
        );
    }

    #[test]
    fn appliquer_pause() {
        assert_eq!(
            decider_set_paused(true, false, true),
            DecisionPause::Appliquer { paused: true }
        );
    }

    #[test]
    fn appliquer_reprise() {
        assert_eq!(
            decider_set_paused(true, true, false),
            DecisionPause::Appliquer { paused: false }
        );
    }
}
