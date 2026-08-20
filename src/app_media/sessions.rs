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

    /// Bascule pause/reprise du menu tray et du raccourci clavier associe.
    ///
    /// Une pause n'est pas un arret : `running` reste vrai (l'application est
    /// toujours en rotation, simplement suspendue), c'est `pause_reste` qui
    /// porte l'etat. Mettre en pause quand la rotation est deja arretee n'a
    /// aucun sens : l'action est alors ignoree.
    pub(crate) fn basculer_pause(&mut self) {
        if !self.rotation.running {
            diag::log("pause ignoree: rotation arretee");
            return;
        }
        match self.rotation.pause_reste.take() {
            Some(reste) => {
                // Reprise : le minuteur repart pour le temps qui restait, pas
                // pour un intervalle complet.
                self.rotation.next_tick = Instant::now() + reste;
                // Une session dont l'ecran est gele par la pause SELECTIVE
                // plein ecran reste en pause : la degeler ici la ferait
                // repartir le temps d'une frame, jusqu'a ce que la
                // reconciliation d'`update` la regele (video qui sursaute).
                for v in &self.media.videos {
                    if !plein_ecran::doit_pauser_ecran(
                        self.config.pause_plein_ecran,
                        self.rotation.ecran_plein_ecran,
                        v.screen,
                    ) {
                        v.set_pause(false);
                    }
                }
                diag::log("pause=false cause=tray/hotkey pause");
            }
            None => {
                self.rotation.pause_reste = Some(
                    self.rotation
                        .next_tick
                        .saturating_duration_since(Instant::now()),
                );
                for v in &self.media.videos {
                    v.set_pause(true);
                }
                diag::log("pause=true cause=tray/hotkey pause");
            }
        }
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
            let ecran_gele = self.rotation.ecran_plein_ecran;
            for v in self
                .media
                .videos
                .iter()
                .filter(|v| v.en_pause())
                .filter(|v| !plein_ecran::doit_pauser_ecran(option_pause, ecran_gele, v.screen))
            {
                v.set_pause(false);
            }
        }
    }
}
