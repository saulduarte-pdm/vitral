//! Saisie clavier de l'intervalle dans le pied compact / étendu.
//!
//! La décision (valider / annuler) est pure et testée sans egui.
//! Le widget vit dans ce module pour ne pas grossir `compact.rs`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui_bas) enum FinSaisie {
    Valider(u64),
    Annuler,
}

/// Parse le brouillon. `"0"` et toute valeur < `min` → `Valider(min)`.
/// Vide / non numérique → `Annuler` (l'appelant resynchronise sur `actuel`).
pub(in crate::ui_bas) fn fin_saisie(brouillon: &str, _actuel: u64, min: u64) -> FinSaisie {
    match brouillon.trim().parse::<u64>() {
        Ok(v) => FinSaisie::Valider(v.max(min)),
        Err(_) => FinSaisie::Annuler,
    }
}

#[cfg(test)]
mod fin_saisie_tests {
    use super::{fin_saisie, FinSaisie};

    #[test]
    fn quarante_cinq_valide() {
        assert_eq!(fin_saisie("45", 300, 1), FinSaisie::Valider(45));
    }

    #[test]
    fn zero_clamp_au_plancher() {
        assert_eq!(fin_saisie("0", 300, 1), FinSaisie::Valider(1));
    }

    #[test]
    fn lettres_annulent() {
        assert_eq!(fin_saisie("abc", 300, 1), FinSaisie::Annuler);
    }

    #[test]
    fn vide_annule() {
        assert_eq!(fin_saisie("", 12, 1), FinSaisie::Annuler);
    }

    #[test]
    fn espaces_autour_d_un_nombre() {
        assert_eq!(fin_saisie("  8  ", 300, 1), FinSaisie::Valider(8));
    }
}
