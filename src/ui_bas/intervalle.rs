//! Saisie clavier de l'intervalle dans le pied compact / étendu.
//!
//! La décision (valider / annuler) est pure et testée sans egui.
//! Le widget vit dans ce module pour ne pas grossir `compact.rs`.

use crate::config::MIN_INTERVAL_SECS;
use crate::App;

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

pub(in crate::ui_bas) fn intervalle_apres_delta(actuel: u64, delta: i64) -> u64 {
    (actuel as i64 + delta).max(MIN_INTERVAL_SECS as i64) as u64
}

/// Si une saisie est ouverte : commit le brouillon (parse OK) ou l'ignore (KO),
/// puis applique `delta` sur `interval_secs` persisté.
pub(in crate::ui_bas) fn appliquer_delta_apres_saisie(
    saisie_ouverte: bool,
    brouillon: &str,
    actuel: u64,
    delta: i64,
    min: u64,
) -> (u64, bool) {
    let base = if saisie_ouverte {
        match fin_saisie(brouillon, actuel, min) {
            FinSaisie::Valider(v) => v,
            FinSaisie::Annuler => actuel,
        }
    } else {
        actuel
    };
    (intervalle_apres_delta(base, delta), false)
}

pub(in crate::ui_bas) fn bump_interval(app: &mut App, delta: i64) {
    let (v, ouverte) = appliquer_delta_apres_saisie(
        app.interface.saisie_intervalle,
        &app.rotation.interval_input,
        app.config.interval_secs,
        delta,
        MIN_INTERVAL_SECS,
    );
    app.interface.saisie_intervalle = ouverte;
    app.config.interval_secs = v;
    app.rotation.interval_input = v.to_string();
    app.persist();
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

#[cfg(test)]
mod bump_pendant_saisie_tests {
    use super::appliquer_delta_apres_saisie;

    #[test]
    fn plus_pendant_saisie_valide_commit_puis_bump() {
        let (v, ouverte) = appliquer_delta_apres_saisie(true, "12", 300, 1, 1);
        assert_eq!(v, 13);
        assert!(!ouverte);
    }

    #[test]
    fn plus_pendant_saisie_invalide_ignore_le_brouillon() {
        let (v, ouverte) = appliquer_delta_apres_saisie(true, "abc", 300, 1, 1);
        assert_eq!(v, 301);
        assert!(!ouverte);
    }

    #[test]
    fn plus_sans_saisie_bump_seulement() {
        let (v, ouverte) = appliquer_delta_apres_saisie(false, "999", 10, -1, 1);
        assert_eq!(v, 9);
        assert!(!ouverte);
    }
}
