use std::time::{Duration, Instant};

use crate::diag;
use crate::plein_ecran;
use crate::App;

impl App {
    /// Tue toutes les sessions video actives (mpv + fenetre hote).
    /// Utilisee pour : pause, quit, Fond suivant global, ecran noir global.
    ///
    /// Deux phases pour que les ecrans basculent ensemble : TerminateProcess
    /// est d'abord envoye a TOUS les mpv (sans attendre), puis chaque session
    /// est attendue et son hote detruit. Les arrets mpv se recouvrent au lieu
    /// de s'enchainer, les hotes tombent quasi simultanement.
    pub(crate) fn kill_all_videos(&mut self) {
        for v in self.media.videos.iter_mut() {
            v.terminate();
        }
        for mut v in self.media.videos.drain(..) {
            v.kill();
        }
    }

    /// Tue la session video sur l'ecran `screen` si elle existe.
    /// Utilisee pour : ban et recyclage d'une video sur un ecran precis.
    /// Note : swap_remove est utilise pour l'efficacite ; l'ordre du Vec n'est
    /// pas significatif.
    pub(crate) fn kill_video_on_screen(&mut self, screen: usize) {
        if let Some(pos) = self.media.videos.iter().position(|v| v.screen == screen) {
            let mut session = self.media.videos.swap_remove(pos);
            session.kill();
        }
    }

    /// Redonne une duree pleine au timer de rotation (nouveau media = nouvel
    /// intervalle complet, y compris apres un "Fond suivant" manuel).
    pub(crate) fn rearm_timer(&mut self) {
        self.rotation.next_tick = Instant::now() + Duration::from_secs(self.config.interval_secs);
    }

    /// Pause/reprise idempotente du cycle de rotation (`paused: true|false`).
    ///
    /// Cas d'usage unique pour UI, tray, hotkeys, NOIR et ACP. `running` reste
    /// vrai pendant une pause. Sans rotation : `RotationArretee`, aucun IPC.
    /// Deja dans l'etat demande : aucun `set_pause` mpv.
    pub(crate) fn set_pause(&mut self, paused: bool) -> crate::acp::StatutPause {
        use crate::acp::StatutPause;
        if self.rotation.ecran_noir {
            return StatutPause::RotationArretee;
        }
        let deja = self.rotation.pause_reste.is_some();
        match crate::acp::decider_set_paused(self.rotation.running, deja, paused) {
            StatutPause::RotationArretee => {
                diag::log("pause ignoree: rotation arretee");
                StatutPause::RotationArretee
            }
            StatutPause::DejaDansLEtat => StatutPause::DejaDansLEtat,
            StatutPause::Appliquer { paused: true } => {
                self.rotation.pause_reste = Some(
                    self.rotation
                        .next_tick
                        .saturating_duration_since(Instant::now()),
                );
                for v in &self.media.videos {
                    v.set_pause(true);
                }
                diag::log("pause=true cause=set_pause");
                StatutPause::Appliquer { paused: true }
            }
            StatutPause::Appliquer { paused: false } => {
                if let Some(reste) = self.rotation.pause_reste.take() {
                    self.rotation.next_tick = Instant::now() + reste;
                }
                for v in &self.media.videos {
                    if !plein_ecran::doit_pauser_ecran(
                        self.config.pause_plein_ecran,
                        &self.rotation.ecrans_plein_ecran,
                        v.screen,
                    ) {
                        v.set_pause(false);
                    }
                }
                diag::log("pause=false cause=set_pause");
                StatutPause::Appliquer { paused: false }
            }
        }
    }

    /// Bascule pause/reprise du menu tray et du raccourci clavier associe.
    pub(crate) fn basculer_pause(&mut self) {
        let vouloir_pause = self.rotation.pause_reste.is_none();
        let _ = self.set_pause(vouloir_pause);
    }

    /// Annule une pause en cours sans toucher au minuteur (l'appelant le
    /// rearme lui-meme). Idempotente : sans effet si aucune pause n'est en
    /// cours.
    ///
    /// A appeler avant de poser un nouveau lot (Fond suivant/precedent,
    /// Demarrer/Arreter) : ces actions rearment le minuteur elles-memes, si
    /// l'etat de pause survivait le minuteur resterait gele alors que la
    /// nouvelle video tournerait, malgre l'utilisateur qui se croit en pause.
    pub(crate) fn sortir_de_pause(&mut self) {
        if self.rotation.pause_reste.take().is_some() {
            // Seules les sessions reellement en pause recoivent la commande :
            // les autres (video lancee juste avant l'appel) sont deja en
            // lecture, leur envoyer set_pause(false) serait un aller-retour
            // IPC inutile. Meme garde que `basculer_pause` pour la pause
            // SELECTIVE plein ecran : un ecran gele le reste.
            let option_pause = self.config.pause_plein_ecran;
            let ecrans_geles = self.rotation.ecrans_plein_ecran.clone();
            for v in self
                .media
                .videos
                .iter()
                .filter(|v| v.en_pause())
                .filter(|v| !plein_ecran::doit_pauser_ecran(option_pause, &ecrans_geles, v.screen))
            {
                v.set_pause(false);
            }
        }
    }
}

#[cfg(test)]
mod tests_set_pause {
    use crate::acp::DecisionPause;
    use crate::app_update::tests_support::fixture_test;

    #[test]
    fn set_pause_refuse_si_arrete() {
        let mut app = fixture_test();
        assert_eq!(app.set_pause(true), DecisionPause::RotationArretee);
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn set_pause_idempotent() {
        let mut app = fixture_test();
        app.rotation.running = true;
        assert_eq!(
            app.set_pause(true),
            DecisionPause::Appliquer { paused: true }
        );
        assert!(app.rotation.pause_reste.is_some());
        assert_eq!(app.set_pause(true), DecisionPause::DejaDansLEtat);
        assert_eq!(
            app.set_pause(false),
            DecisionPause::Appliquer { paused: false }
        );
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn basculer_delegue_au_set() {
        let mut app = fixture_test();
        app.rotation.running = true;
        app.basculer_pause();
        assert!(app.rotation.pause_reste.is_some());
        app.basculer_pause();
        assert!(app.rotation.pause_reste.is_none());
    }

    #[test]
    fn set_pause_refuse_si_stop_arme() {
        let mut app = fixture_test();
        app.rotation.running = true;
        app.rotation.ecran_noir = true;
        app.rotation.pause_reste = Some(std::time::Duration::from_secs(3));
        assert_eq!(app.set_pause(false), DecisionPause::RotationArretee);
        assert!(app.rotation.pause_reste.is_some());
        assert!(app.rotation.ecran_noir);
    }
}
