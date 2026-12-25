//! Onglet AVANCÉ de la page Paramètres (lot P1-2).
//!
//! Quatre bandes qui exposent des réglages aujourd'hui invisibles (éditables
//! seulement en JSON) et deux informations de diagnostic : SYNCHRONISATION
//! (config.hors_cloud), HISTORIQUE (config.historique_memoire, avec
//! confirmation in-place à l'activation), VIDÉO (état de la vérification
//! d'intégrité de mpv.exe, lecture seule) et DIAGNOSTIC (chemin du journal,
//! bouton pour l'ouvrir).
//!
//! Hors périmètre (décision C6) : les couleurs de bandes et les intervalles
//! de session restent configurables uniquement par le JSON, aucune UI ici.

use crate::app_interface::NiveauStatut;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::mpv_integrite::{self, EtatIntegriteMpv};
use crate::App;

/// Pose les quatre bandes de l'onglet Avancé, dans l'ordre SYNCHRONISATION,
/// HISTORIQUE, VIDÉO, DIAGNOSTIC.
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    poser_synchronisation(app, ui);
    section_separator(ui);
    poser_historique(app, ui);
    section_separator(ui);
    poser_video(app, ui);
    section_separator(ui);
    poser_diagnostic(app, ui);
}

/// Bande SYNCHRONISATION : une case à cocher, `config.hors_cloud`.
fn poser_synchronisation(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let mut v = app.config.hors_cloud;
    let mut changed = false;
    bande_section(ui, tr(lang, TrKey::BandeSynchronisation), |ui| {
        changed = setting_checkbox(ui, &mut v, tr(lang, TrKey::ChkHorsCloud));
    });
    if changed {
        app.config.hors_cloud = v;
        let dir = crate::paths::data_dir();
        if v {
            crate::paths::appliquer_hors_cloud(&dir);
        } else {
            crate::paths::retirer_hors_cloud(&dir);
        }
        app.persist();
    }
}

/// Bande HISTORIQUE : `config.historique_memoire`, avec confirmation
/// in-place a l'activation seulement (voir doc de module). Le passage
/// vrai -> faux ne demande, lui, aucune confirmation.
fn poser_historique(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let en_confirmation = app.interface.confirm_historique_memoire;
    let mut v = app.config.historique_memoire;
    let mut changed = false;
    let mut confirmer = false;
    let mut annuler = false;

    bande_section(ui, tr(lang, TrKey::BandeHistoriqueAvance), |ui| {
        ui.add_enabled_ui(!en_confirmation, |ui| {
            changed = setting_checkbox(ui, &mut v, tr(lang, TrKey::ChkHistoriqueMemoire));
        });
        if en_confirmation {
            ui.add_space(SPACING_XS);
            ui.label(egui::RichText::new(tr(lang, TrKey::TitreConfirmEffacerHistorique)).strong());
            ui.label(tr(lang, TrKey::CorpsConfirmEffacerHistorique));
            ui.horizontal(|ui| {
                let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                if button_neutral_sized(
                    ui,
                    egui::RichText::new(tr(lang, TrKey::BtnEffacerHistorique))
                        .color(palette_ui(ui).lisible(COLOR_ERROR)),
                    w,
                    BTN_H_MD,
                )
                .clicked()
                {
                    confirmer = true;
                }
                if button_neutral_sized(ui, tr(lang, TrKey::BtnAnnuler), w, BTN_H_MD).clicked() {
                    annuler = true;
                }
            });
        }
    });

    if en_confirmation {
        if confirmer {
            app.config.historique_memoire = true;
            app.persist();
            app.persist_state();
            app.interface
                .status
                .poser(tr(lang, TrKey::StatutHistoriqueEfface), NiveauStatut::Info);
            app.interface.confirm_historique_memoire = false;
        } else if annuler {
            app.interface.confirm_historique_memoire = false;
        }
        return;
    }

    if changed {
        if v {
            // false -> true : on leve la confirmation, la config n'est pas
            // encore modifiee (voir Confirmer/Annuler ci-dessus).
            app.interface.confirm_historique_memoire = true;
        } else {
            // true -> false : aucune confirmation necessaire, l'ecriture
            // disque de l'historique reprend d'elle-meme.
            app.config.historique_memoire = false;
            app.persist();
        }
    }
}

/// Bande VIDÉO : bandeau lecture seule de l'état d'intégrité de mpv.exe.
/// Jamais interactif, jamais bloquant : aucun bouton, aucune action.
fn poser_video(app: &App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let resultat = resultat_courant(app);
    bande_section(ui, tr(lang, TrKey::BandeVideoAvance), |ui| {
        ui.label(egui::RichText::new(tr(lang, TrKey::TitreIntegriteMpv)).strong());
        let cle = cle_etat_integrite(resultat.as_ref(), app.media.mpv_absent);
        ui.label(tr(lang, cle));
        // Meme regle que cle_etat_integrite : mpv.exe absent MAINTENANT prime
        // sur un resultat calcule plus tot dans la session. Afficher son
        // empreinte sous un message d'introuvable serait contradictoire.
        if let (false, Some((_, Some(empreinte)))) = (app.media.mpv_absent, &resultat) {
            ui.label(format!(
                "{}{}",
                tr(lang, TrKey::LabelEmpreinteCalculee),
                empreinte
            ));
        }
    });
}

/// Lit l'etat partage d'integrite mpv sans jamais paniquer : un verrou
/// empoisonne ou indisponible se traite comme `None`, exactement comme
/// "aucune verification effectuee".
fn resultat_courant(app: &App) -> Option<mpv_integrite::Resultat> {
    app.media
        .integrite_mpv
        .lock()
        .ok()
        .and_then(|guard| (*guard).clone())
}

/// Correspondance etat d'integrite -> cle de traduction. Fonction pure,
/// seul endroit du depot ou cette correspondance existe (testee sur les
/// cinq cas : les quatre etats plus `None`, plus les deux cas ou mpv.exe est
/// absent).
///
/// `mpv_absent` prime sur `r` : quand mpv.exe manque a l'instant present,
/// c'est la verite du moment, meme si un resultat partage plus ancien
/// (calcule lors d'un lancement video anterieur, dans une session ou mpv
/// etait encore present) dit le contraire.
fn cle_etat_integrite(r: Option<&mpv_integrite::Resultat>, mpv_absent: bool) -> TrKey {
    if mpv_absent {
        return TrKey::StatutIntegriteMpvAbsent;
    }
    match r {
        None => TrKey::StatutIntegritePasEncoreVerifiee,
        Some((etat, _)) => match etat {
            EtatIntegriteMpv::Conforme => TrKey::StatutIntegriteConforme,
            EtatIntegriteMpv::NonConforme => TrKey::StatutIntegriteNonConforme,
            EtatIntegriteMpv::Inconnu => TrKey::StatutIntegriteInconnu,
            EtatIntegriteMpv::Indisponible => TrKey::StatutIntegriteIndisponible,
        },
    }
}

/// Bande DIAGNOSTIC : chemin du journal (à côté de l'exécutable, jamais dans
/// %APPDATA%) et bouton pour l'ouvrir dans la visionneuse par défaut.
fn poser_diagnostic(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let chemin = crate::diag::log_path();
    let mut ouvrir = false;
    bande_section(ui, tr(lang, TrKey::BandeDiagnostic), |ui| {
        match &chemin {
            Some(p) => {
                ui.add(egui::Label::new(p.display().to_string()).selectable(true));
            }
            None => {
                // current_exe() a echoue (environnement degrade) : aucune
                // cle existante ne decrit ce cas precis sans detourner son
                // sens (voir StatutIntegriteIndisponible, propre a mpv) ;
                // ligne neutre sans chemin, choix documente dans le rapport
                // du lot.
                ui.label("-");
            }
        }
        ui.add_enabled_ui(chemin.is_some(), |ui| {
            if button_neutral_sized(
                ui,
                tr(lang, TrKey::BtnOuvrirDiagnostic),
                ui.available_width(),
                BTN_H_MD,
            )
            .clicked()
            {
                ouvrir = true;
            }
        });
    });

    if ouvrir {
        if let Some(p) = &chemin {
            if p.exists() {
                crate::shellops::open_in_viewer(p);
            } else {
                // Pas de silence : le chemin est connu mais le fichier n'a
                // pas encore ete cree (aucun evenement journalise depuis le
                // demarrage). Choix documente dans le rapport du lot : aucune
                // cle existante ne decrit precisement "fichier absent", on
                // prefixe donc le chemin par une cle deja traduite (TrKey::Chemin).
                app.interface.status.poser(
                    format!("{} : {}", tr(lang, TrKey::Chemin), p.display()),
                    NiveauStatut::Avertissement,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cle_etat_integrite_none_pas_encore_verifiee() {
        assert_eq!(
            cle_etat_integrite(None, false),
            TrKey::StatutIntegritePasEncoreVerifiee
        );
    }

    #[test]
    fn cle_etat_integrite_conforme() {
        let r = (EtatIntegriteMpv::Conforme, Some("abcd".to_string()));
        assert_eq!(
            cle_etat_integrite(Some(&r), false),
            TrKey::StatutIntegriteConforme
        );
    }

    #[test]
    fn cle_etat_integrite_non_conforme() {
        let r = (EtatIntegriteMpv::NonConforme, Some("abcd".to_string()));
        assert_eq!(
            cle_etat_integrite(Some(&r), false),
            TrKey::StatutIntegriteNonConforme
        );
    }

    #[test]
    fn cle_etat_integrite_inconnu() {
        let r = (EtatIntegriteMpv::Inconnu, Some("abcd".to_string()));
        assert_eq!(
            cle_etat_integrite(Some(&r), false),
            TrKey::StatutIntegriteInconnu
        );
    }

    #[test]
    fn cle_etat_integrite_indisponible() {
        let r = (EtatIntegriteMpv::Indisponible, None);
        assert_eq!(
            cle_etat_integrite(Some(&r), false),
            TrKey::StatutIntegriteIndisponible
        );
    }

    #[test]
    fn cle_etat_integrite_mpv_absent_sans_resultat() {
        assert_eq!(
            cle_etat_integrite(None, true),
            TrKey::StatutIntegriteMpvAbsent
        );
    }

    #[test]
    fn cle_etat_integrite_mpv_absent_prime_sur_resultat_conforme() {
        // Un resultat partage Conforme peut dater d'un lancement anterieur
        // dans la meme session, alors que mpv.exe est absent MAINTENANT :
        // l'absence prime, le message ne doit pas mentir sur l'etat present.
        let r = (EtatIntegriteMpv::Conforme, Some("abcd".to_string()));
        assert_eq!(
            cle_etat_integrite(Some(&r), true),
            TrKey::StatutIntegriteMpvAbsent
        );
    }
}
