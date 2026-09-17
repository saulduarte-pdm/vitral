//! Etape "minuterie" du cycle : sonde plein ecran, sync pause video, timer de
//! rotation, reveil programme.

use std::time::Instant;

use crate::diag;
use crate::plein_ecran;
use crate::sonde_plein_ecran;
use crate::App;

/// Vrai quand le timer de rotation doit tirer a cette frame.
///
/// Fonction pure (testable) qui porte les quatre gardes : la rotation doit
/// etre active, ne pas etre en pause, l'application ne doit pas etre en train
/// de se fermer, et l'instant prevu doit etre depasse.
pub(crate) fn timer_doit_tirer(
    running: bool,
    en_pause: bool,
    quitting: bool,
    echu: bool,
    ecran_noir: bool,
) -> bool {
    running && !en_pause && !quitting && echu && !ecran_noir
}

pub(in crate::app_update) fn sonde_plein_ecran(app: &mut App) {
    // Pause selective plein ecran (docs/specs/2026-07-25-pause-selective-
    // plein-ecran.md, lot 7b) : sonde Win32 au plus une fois par seconde
    // (machine de MAO, voir en-tete de src/main.rs : aucune activite
    // inutile pendant l'attente). Tourne INCONDITIONNELLEMENT, meme
    // rotation arretee ou en pause globale : une fenetre tierce peut
    // passer en plein ecran/en sortir a tout moment independamment de
    // l'etat de la rotation, et la reconciliation des sessions video
    // ci-dessous (regle C de la spec) doit rester a jour dans tous les cas.
    if !app.config.pause_plein_ecran {
        // Option desactivee : ne jamais sonder, et oublier tout etat
        // memorise -- sinon un ecran resterait fige indefiniment apres
        // que l'utilisateur a decoche l'option.
        if app.rotation.ecran_plein_ecran.is_some() {
            diag::log("plein ecran: option desactivee, sortie de pause selective");
        }
        app.rotation.ecran_plein_ecran = None;
    } else {
        let ecoule = Instant::now().duration_since(app.rotation.derniere_sonde_plein_ecran);
        if plein_ecran::doit_sonder(app.config.pause_plein_ecran, ecoule) {
            app.rotation.derniere_sonde_plein_ecran = Instant::now();
            let n = app.media.monitor_count as usize;
            let nouveau = sonde_plein_ecran::ecran_en_plein_ecran(&app.media.dw, n);
            if nouveau != app.rotation.ecran_plein_ecran {
                // Journalise uniquement les TRANSITIONS (jamais l'etat a
                // chaque sonde) : target/release/diagnostic.log est la
                // principale source de preuve du projet et doit rester
                // lisible.
                match (app.rotation.ecran_plein_ecran, nouveau) {
                    (None, Some(e)) => {
                        diag::log(&format!("plein ecran: entree en pause selective ecran {e}"))
                    }
                    (Some(e), None) => {
                        diag::log(&format!("plein ecran: sortie de pause selective ecran {e}"))
                    }
                    (Some(a), Some(b)) => diag::log(&format!(
                        "plein ecran: pause selective bascule ecran {a} -> {b}"
                    )),
                    (None, None) => {}
                }
                app.rotation.ecran_plein_ecran = nouveau;
            }
        }
    }
}

pub(in crate::app_update) fn pause_video_sync(app: &mut App) {
    // Applique aux sessions video l'etat de pause voulu : pause GLOBALE
    // (menu tray, `pause_reste`) OU pause SELECTIVE de leur ecran (voir
    // `plein_ecran::doit_pauser_ecran`), recalcule et applique de facon
    // IDEMPOTENTE (n'envoie la commande que si l'etat voulu differe de
    // `v.en_pause()`, evite un aller-retour IPC a chaque frame). Ne
    // touche JAMAIS `self.rotation.pause_reste` ici : c'est l'inverse, la pause
    // globale entre dans le calcul de l'etat voulu, pas le contraire
    // (etats independants, decision C de la spec).
    for v in &app.media.videos {
        let voulu = app.rotation.pause_reste.is_some()
            || plein_ecran::doit_pauser_ecran(
                app.config.pause_plein_ecran,
                app.rotation.ecran_plein_ecran,
                v.screen,
            );
        if voulu != v.en_pause() {
            v.set_pause(voulu);
        }
    }
}

pub(in crate::app_update) fn executer_etape(app: &mut App) {
    #[cfg(test)]
    super::tests_support::trace_etape("minuterie");

    // Timer : on n'agit que si l'instant prévu est dépassé. Jamais quand
    // la fermeture est engagée (ceinture : running est deja remis a false
    // par Blackout/Quit, mais aucun lot ne doit partir apres un ecran noir
    // de sortie), ni pendant une pause (le minuteur est gele, voir
    // `pause_reste`).
    if timer_doit_tirer(
        app.rotation.running,
        app.rotation.pause_reste.is_some(),
        app.interface.quitting,
        Instant::now() >= app.rotation.next_tick,
        app.rotation.ecran_noir,
    ) {
        app.apply_next();
        app.rearm_timer();
    }
}

pub(in crate::app_update) fn reveil_programme(app: &mut App, ctx: &egui::Context) {
    // Sommeil réel : egui est event-driven. En rotation, on programme un
    // unique réveil a l'instant exact du prochain tick (et non un réveil par
    // seconde) : la boucle dort entièrement entre deux changements de fond.
    // Les raccourcis et le menu tray réveillent la boucle en cross-thread,
    // donc la réactivité reste intacte malgré l'absence de réveil périodique.
    // Pendant une pause, le minuteur est gele : aucun reveil a programmer.
    if app.rotation.running && app.rotation.pause_reste.is_none() && !app.rotation.ecran_noir {
        let remaining = app
            .rotation
            .next_tick
            .saturating_duration_since(Instant::now());
        ctx.request_repaint_after(remaining);
    }
}

#[cfg(test)]
mod tests_timer_doit_tirer {
    use super::timer_doit_tirer;

    #[test]
    fn cas_nominal_vrai() {
        assert!(timer_doit_tirer(true, false, false, true, false));
    }

    #[test]
    fn faux_car_en_pause() {
        assert!(!timer_doit_tirer(true, true, false, true, false));
    }

    #[test]
    fn faux_car_arrete() {
        assert!(!timer_doit_tirer(false, false, false, true, false));
    }

    #[test]
    fn faux_car_en_fermeture() {
        assert!(!timer_doit_tirer(true, false, true, true, false));
    }

    #[test]
    fn faux_car_pas_encore_echu() {
        assert!(!timer_doit_tirer(true, false, false, false, false));
    }

    #[test]
    fn faux_car_ecran_noir() {
        assert!(!timer_doit_tirer(true, false, false, true, true));
    }
}
