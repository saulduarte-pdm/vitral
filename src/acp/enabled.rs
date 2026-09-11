//! Decision de `rotation.set_enabled` : armement UI, pas COM/mpv.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionBascule {
    Appliquer { enabled: bool },
    DejaDansLEtat,
    Occupe,
}

pub(crate) fn decider_set_enabled(
    running: bool,
    disponible: bool,
    enabled: bool,
) -> DecisionBascule {
    if running == enabled {
        DecisionBascule::DejaDansLEtat
    } else if !disponible {
        DecisionBascule::Occupe
    } else {
        DecisionBascule::Appliquer { enabled }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deja_si_meme_valeur_disponible() {
        assert_eq!(
            decider_set_enabled(false, true, false),
            DecisionBascule::DejaDansLEtat
        );
        assert_eq!(
            decider_set_enabled(true, true, true),
            DecisionBascule::DejaDansLEtat
        );
    }

    #[test]
    fn deja_si_meme_valeur_indisponible() {
        assert_eq!(
            decider_set_enabled(true, false, true),
            DecisionBascule::DejaDansLEtat
        );
        assert_eq!(
            decider_set_enabled(false, false, false),
            DecisionBascule::DejaDansLEtat
        );
    }

    #[test]
    fn occupe_si_autre_valeur_indisponible() {
        assert_eq!(
            decider_set_enabled(true, false, false),
            DecisionBascule::Occupe
        );
        assert_eq!(
            decider_set_enabled(false, false, true),
            DecisionBascule::Occupe
        );
    }

    #[test]
    fn appliquer_si_autre_valeur_disponible() {
        assert_eq!(
            decider_set_enabled(false, true, true),
            DecisionBascule::Appliquer { enabled: true }
        );
        assert_eq!(
            decider_set_enabled(true, true, false),
            DecisionBascule::Appliquer { enabled: false }
        );
    }
}
