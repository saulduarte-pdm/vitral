//! Bande SYSTÈME de la page Paramètres.
//!
//! Huit cases à cocher posées sur DEUX colonnes : sur 760 px, une seule
//! colonne laissait la moitié droite de la bande vide. Les cases sont
//! décrites par une énumération plutôt qu'écrites en ligne, pour que la
//! répartition en colonnes reste une boucle et non huit blocs recopiés.

use crate::ds::*;
use crate::i18n::{tr, Lang, TrKey};
use crate::App;

/// Les huit réglages système, dans l'ordre d'affichage (colonne gauche
/// d'abord, puis colonne droite). L'écran de veille est juste après le
/// lancement au démarrage.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::ui_parametres) enum Case {
    SousDossiers,
    PlusieursVideos,
    LancerAuDemarrage,
    EcranDeVeille,
    RotationAuDemarrage,
    DemarrerEtendue,
    PausePleinEcran,
    FermerAvecWindows,
}

/// Ordre d'affichage. `TOUTES` est la source unique : la répartition en
/// colonnes s'en déduit, aucun indice n'est écrit à la main ailleurs.
pub(in crate::ui_parametres) const TOUTES: [Case; 8] = [
    Case::SousDossiers,
    Case::PlusieursVideos,
    Case::LancerAuDemarrage,
    Case::EcranDeVeille,
    Case::RotationAuDemarrage,
    Case::DemarrerEtendue,
    Case::PausePleinEcran,
    Case::FermerAvecWindows,
];

fn libelle(lang: Lang, c: Case) -> &'static str {
    let key = match c {
        Case::SousDossiers => TrKey::ChkInclureSousDossiers,
        Case::PlusieursVideos => TrKey::ChkPlusieursVideos,
        Case::LancerAuDemarrage => TrKey::TooltipLancerDemarrage,
        Case::EcranDeVeille => TrKey::ChkEcranDeVeille,
        Case::RotationAuDemarrage => TrKey::ChkLancerRotationDemarrage,
        Case::DemarrerEtendue => TrKey::ChkDemarrerVueEtendue,
        Case::PausePleinEcran => TrKey::LabelPausePleinEcran,
        Case::FermerAvecWindows => TrKey::LabelFermerAvecWindows,
    };
    tr(lang, key)
}

fn valeur(app: &App, c: Case) -> bool {
    match c {
        Case::SousDossiers => app.config.recursive,
        Case::PlusieursVideos => app.config.multi_videos,
        Case::LancerAuDemarrage => app.interface.launch_at_startup,
        Case::EcranDeVeille => app.interface.screen_saver_enabled,
        Case::RotationAuDemarrage => app.config.autoplay,
        Case::DemarrerEtendue => app.config.start_expanded,
        Case::PausePleinEcran => app.config.pause_plein_ecran,
        Case::FermerAvecWindows => app.config.fermer_avec_windows,
    }
}

/// Applique le basculement d'une case, avec ses effets de bord d'origine
/// (persistance, rafraîchissement, réglage de démarrage Windows).
fn appliquer(app: &mut App, c: Case, v: bool) {
    match c {
        Case::SousDossiers => {
            app.config.recursive = v;
            app.persist();
            app.refresh();
        }
        Case::PlusieursVideos => {
            // Pas de refresh : le quota s'applique au prochain apply_next ;
            // les videos deja en cours finissent normalement.
            app.config.multi_videos = v;
            app.persist();
        }
        Case::LancerAuDemarrage => {
            app.interface.launch_at_startup = v;
            app.apply_startup_setting();
        }
        Case::EcranDeVeille => {
            app.interface.screen_saver_enabled = v;
            app.apply_screen_saver_setting();
        }
        Case::RotationAuDemarrage => {
            app.config.autoplay = v;
            app.persist();
        }
        Case::DemarrerEtendue => {
            // N'affecte que le prochain lancement (App::new) : pas de bascule
            // de vue en cours de session.
            app.config.start_expanded = v;
            app.persist();
        }
        Case::PausePleinEcran => {
            app.config.pause_plein_ecran = v;
            app.persist();
        }
        Case::FermerAvecWindows => {
            app.config.fermer_avec_windows = v;
            app.rotation.extinction.definir_option(v);
            app.persist();
        }
    }
}

/// Nombre de cases de la colonne gauche : la moitié haute, arrondie au
/// supérieur (la colonne gauche est la plus chargée quand le total est impair).
pub(in crate::ui_parametres) fn coupure(n: usize) -> usize {
    n.div_ceil(2)
}

/// Pose la bande SYSTÈME. Le séparateur de section qui la précède reste à la
/// charge du parent.
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let coupe = coupure(TOUTES.len());
    let mut bascule: Option<(Case, bool)> = None;
    bande_section(ui, tr(lang, TrKey::TitreBandeSysteme), |ui| {
        ui.columns(2, |colonnes| {
            for (i, case) in TOUTES.iter().enumerate() {
                let col = &mut colonnes[usize::from(i >= coupe)];
                let mut v = valeur(app, *case);
                if setting_checkbox(col, &mut v, libelle(lang, *case)) {
                    bascule = Some((*case, v));
                }
            }
        });
    });
    // Une seule case peut changer par frame : appliquer APRÈS la boucle évite
    // d'emprunter `app` en mutable pendant qu'on le lit pour les suivantes.
    if let Some((case, v)) = bascule {
        appliquer(app, case, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coupure_repartit_la_moitie_haute_a_gauche() {
        assert_eq!(coupure(7), 4);
        assert_eq!(coupure(6), 3);
        assert_eq!(coupure(1), 1);
        assert_eq!(coupure(0), 0);
        // La colonne gauche n'est jamais moins fournie que la droite.
        for n in 0..12 {
            assert!(coupure(n) >= n - coupure(n));
        }
    }

    #[test]
    fn toutes_les_cases_sont_distinctes() {
        for c in TOUTES {
            assert_eq!(TOUTES.iter().filter(|d| **d == c).count(), 1, "{c:?}");
        }
    }

    #[test]
    fn chaque_case_a_un_libelle_traduit_et_distinct() {
        for lang in Lang::TOUTES.iter().copied() {
            let libelles: Vec<&str> = TOUTES.iter().map(|c| libelle(lang, *c)).collect();
            for (i, l) in libelles.iter().enumerate() {
                assert!(!l.trim().is_empty(), "{lang:?} case {i}");
                assert_eq!(
                    libelles.iter().filter(|m| *m == l).count(),
                    1,
                    "{l} en double"
                );
            }
        }
    }
}
