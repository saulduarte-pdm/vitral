//! Decision de `source.set_favorites_mode` : cas d'usage unique, pas d'I/O ACP.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionFavoris {
    Appliquer { enabled: bool },
    DejaDansLEtat,
}

pub(crate) fn decider_set_favorites_mode(actuel: bool, enabled: bool) -> DecisionFavoris {
    if actuel == enabled {
        DecisionFavoris::DejaDansLEtat
    } else {
        DecisionFavoris::Appliquer { enabled }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deja_si_meme_valeur() {
        assert_eq!(
            decider_set_favorites_mode(false, false),
            DecisionFavoris::DejaDansLEtat
        );
        assert_eq!(
            decider_set_favorites_mode(true, true),
            DecisionFavoris::DejaDansLEtat
        );
    }

    #[test]
    fn appliquer_si_autre_valeur() {
        assert_eq!(
            decider_set_favorites_mode(false, true),
            DecisionFavoris::Appliquer { enabled: true }
        );
        assert_eq!(
            decider_set_favorites_mode(true, false),
            DecisionFavoris::Appliquer { enabled: false }
        );
    }
}
