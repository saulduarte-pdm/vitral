//! Decisions de `interface.set_active` et `interface.set_color_preset` : pas
//! d'I/O ACP.

use crate::config::Coquille;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionInterface {
    Appliquer,
    DejaDansLEtat,
    Inconnu,
    /// Les modeles de couleurs n'agissent que dans Moderne.
    Refuse,
}

/// Memes noms que les drapeaux `--legacy` et `--moderne`.
pub(crate) fn nom_coquille(coquille: Coquille) -> &'static str {
    match coquille {
        Coquille::Legacy => "legacy",
        Coquille::Moderne => "moderne",
    }
}

pub(crate) fn coquille_nommee(nom: &str) -> Option<Coquille> {
    [Coquille::Legacy, Coquille::Moderne]
        .into_iter()
        .find(|c| nom_coquille(*c) == nom)
}

/// `actuel` et `preset` : numero du modele, a partir de 1, dans l'ordre des
/// Parametres. `actuel` vaut `None` sans modele en vigueur.
pub(crate) fn decider_modele(
    moderne: bool,
    actuel: Option<usize>,
    modeles: usize,
    preset: u64,
) -> DecisionInterface {
    if preset == 0 || preset > modeles as u64 {
        DecisionInterface::Inconnu
    } else if !moderne {
        DecisionInterface::Refuse
    } else if actuel.is_some_and(|n| n as u64 == preset) {
        DecisionInterface::DejaDansLEtat
    } else {
        DecisionInterface::Appliquer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_noms_font_l_aller_retour() {
        for c in [Coquille::Legacy, Coquille::Moderne] {
            assert_eq!(coquille_nommee(nom_coquille(c)), Some(c));
        }
        assert_eq!(coquille_nommee("Moderne"), None);
        assert_eq!(coquille_nommee(""), None);
    }

    #[test]
    fn modele_borne_puis_interface_puis_etat() {
        use DecisionInterface::*;
        assert_eq!(decider_modele(true, None, 6, 0), Inconnu);
        assert_eq!(decider_modele(false, None, 6, 7), Inconnu);
        assert_eq!(decider_modele(false, None, 6, 1), Refuse);
        assert_eq!(decider_modele(true, Some(2), 6, 2), DejaDansLEtat);
        assert_eq!(decider_modele(true, Some(2), 6, 6), Appliquer);
    }
}
