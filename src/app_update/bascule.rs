//! Etape "bascule" du cycle : bouton Demarrer/Arreter (armement puis
//! execution differee).

use std::time::{Duration, Instant};

use crate::diag;
use crate::wallpaper;
use crate::App;

/// Delai de grace pendant lequel le bouton Demarrer/Arreter reste inerte
/// APRES l'execution d'une bascule.
///
/// Le travail lourd gele le thread UI environ deux secondes ; Windows met en
/// file les clics emis pendant ce gel et les delivre a la reprise. Sans ce
/// delai, ces clics d'insistance rebasculent aussitot l'etat que l'utilisateur
/// venait d'obtenir.
const BASCULE_GRACE: Duration = Duration::from_millis(600);

/// Vrai quand l'action lourde armee doit s'executer a cette frame.
///
/// Faux a la frame de l'armement : celle-ci sert a peindre ET presenter le
/// bouton dans son nouvel etat. Fonction pure (testable) qui porte le contrat
/// "au moins une frame presentee avant le gel".
pub(crate) fn bascule_prete(frames_depuis_armement: u8) -> bool {
    frames_depuis_armement >= 1
}

impl App {
    /// Vrai quand le bouton Demarrer/Arreter accepte un clic : aucune bascule
    /// en attente et delai de grace ecoule.
    pub(crate) fn bascule_disponible(&self) -> bool {
        self.rotation.pending_bascule.is_none()
            && self
                .rotation
                .bascule_inerte_jusqu_a
                .is_none_or(|fin| Instant::now() >= fin)
    }

    pub(crate) fn set_rotation_enabled(&mut self, enabled: bool) -> crate::acp::DecisionBascule {
        use crate::acp::DecisionBascule;
        match crate::acp::decider_set_enabled(
            self.rotation.running,
            self.bascule_disponible(),
            enabled,
        ) {
            DecisionBascule::DejaDansLEtat => DecisionBascule::DejaDansLEtat,
            DecisionBascule::Occupe => DecisionBascule::Occupe,
            DecisionBascule::Appliquer { enabled } => {
                self.rotation.running = enabled;
                if enabled {
                    // `next_tick` date d'avant l'arret : sans ce rearmement, la
                    // minuterie poserait un premier lot avant la bascule, qui
                    // le remplacerait aussitot par le sien.
                    self.rearm_timer();
                }
                self.rotation.pending_bascule = Some(enabled);
                self.rotation.pending_frames = 0;
                diag::log(&format!("running={enabled} cause=set_rotation_enabled"));
                DecisionBascule::Appliquer { enabled }
            }
        }
    }
}

/// Execute le travail lourd d'une bascule. `demarrer` vrai = mise en
/// route, faux = arret. Partage par le bouton et par le menu tray.
///
/// Au premier demarrage (playlist vide), `refresh()` ne bloque plus : elle
/// arme un scan de fond et retourne aussitot (docs/archive/specs/2026-08-15-
/// latence-demarrage-thread-ui.md, lot 2). `executer_bascule` pose alors
/// `demarrage_apres_refresh` et rend la main sans `apply_next`/`rearm_timer` ;
/// c'est `update` qui enchainera ces deux appels des que le resultat du
/// scan sera recu (voir plus bas dans ce fichier).
pub(in crate::app_update) fn executer_bascule(app: &mut App, demarrer: bool) {
    // Demarrer/Arreter pose un nouveau lot et rearme le minuteur : une
    // pause en cours doit ceder la place, sinon le minuteur resterait
    // gele derriere le nouvel etat.
    app.sortir_de_pause();
    app.rotation.ecran_noir = false;
    if demarrer {
        let t_bascule = Instant::now();
        let decision = crate::refresh::decider_demarrage(
            app.media.playlist.is_some(),
            app.media.refresh_rx.is_some(),
        );
        if !matches!(decision, crate::refresh::DemarrageBascule::Immediat) {
            // Amorce persistee (docs/archive/specs/2026-08-16-amorce-persistee-
            // premiers-fonds.md) : playlist vide, mais les derniers
            // chemins que la rotation precedente allait poser ont pu
            // etre persistes a la derniere rotation. Les poser tout de
            // suite evite d'attendre le scan pour le tout premier fond.
            let n_res = wallpaper::monitor_count(&app.media.dw);
            if let Ok(n) = n_res {
                app.media.monitor_count = n;
            }
            let ecrans: Vec<usize> = (0..app.media.monitor_count as usize)
                .filter(|i| app.ecran_utilisable(*i))
                .collect();
            let lot = crate::amorce::lot_utilisable(&app.state.amorce, &ecrans, &|p| p.exists());
            // Compte les poses REUSSIES, et non la taille du lot : un lot
            // integralement en echec (shell qui refuse la pose) ne doit pas
            // passer pour une amorce posee, sinon le premier tick serait
            // consomme pour rien et les ecrans resteraient sans fond
            // pendant tout un intervalle de rotation.
            let mut poses = 0usize;
            if !lot.is_empty() {
                // apply_media_on indexe current_batch[ecran] directement :
                // redimensionner AVANT toute pose, meme resize que celui
                // fait par apply_batch_on.
                let n = app.media.monitor_count as usize;
                if app.media.current_batch.len() != n {
                    app.media.current_batch.resize(n, std::path::PathBuf::new());
                }
                if app.media.previous_batch.len() != n {
                    app.media
                        .previous_batch
                        .resize(n, std::path::PathBuf::new());
                }
                if app.historique_state.historique.len() != n {
                    app.historique_state.historique.resize(n, Vec::new());
                }
                for (ecran, chemin) in &lot {
                    if app.apply_media_on(*ecran, chemin).is_none() {
                        poses += 1;
                    }
                }
                app.persist_state();
                app.rearm_timer();
            }
            let amorce_posee = poses > 0;
            // refresh() ne bloque plus : elle arme le scan de fond et
            // retourne aussitot. Le cout du scan lui-meme est journalise a
            // part, a la reception (voir `refresh_lance_a` et le bloc de
            // reception dans update ci-dessous).
            //
            // AttendreScanEnCours : un scan est deja en vol (pre-chauffage
            // du lancement, le plus souvent). On se contente de s'y
            // accrocher ; en relancer un ici ferait attendre deux scans
            // complets au lieu d'un.
            if matches!(decision, crate::refresh::DemarrageBascule::LancerScan) {
                app.refresh();
            }
            // Poser l'amorce consomme le premier tick de rotation : sans
            // desarmer demarrage_apres_refresh dans ce cas, la reception
            // du scan remplacerait aussitot les fonds qui viennent
            // d'apparaitre (voir amorce::demarrage_apres_scan).
            app.rotation.demarrage_apres_refresh =
                crate::amorce::demarrage_apres_scan(amorce_posee);
            app.rotation.refresh_lance_a = Some(t_bascule);
            // Ce qui reste a la charge du thread UI dans cette branche
            // n'est PAS nul : `refresh()` clone `seen` (des dizaines de
            // milliers d'entrees) avant de partir en tache de fond. C'est
            // ce residu, et non l'attente du scan, que le critere des
            // 200 ms de la spec vise ; sans cette ligne il n'apparaitrait
            // dans aucun journal.
            diag::log(&format!(
                "profil bascule total={}ms ({}{})",
                t_bascule.elapsed().as_micros() / 1000,
                if matches!(decision, crate::refresh::DemarrageBascule::LancerScan) {
                    "scan de fond arme"
                } else {
                    "accroche a un scan deja en vol"
                },
                if amorce_posee {
                    format!(", amorce posee sur {poses} ecran(s)")
                } else {
                    String::new()
                }
            ));
            return;
        }
        app.apply_next();
        app.rearm_timer();
        diag::log(&format!(
            "profil bascule total={}ms",
            t_bascule.elapsed().as_micros() / 1000
        ));
    } else {
        // Desarme un demarrage en attente : un Arreter pendant le scan de
        // fond doit gagner. Sans cela, le resultat du scan arriverait apres
        // et lancerait la rotation alors que l'utilisateur vient de
        // l'arreter (running faux, ecrans noircis juste en dessous).
        app.rotation.demarrage_apres_refresh = false;
        app.rotation.refresh_lance_a = None;
        // Arreter = ecrans au noir, images statiques comprises ; noircir
        // AVANT de tuer les videos (meme ordre que Blackout).
        app.blacken_all_screens();
        app.kill_all_videos();
    }
}

pub(in crate::app_update) fn executer_etape(app: &mut App, ctx: &egui::Context) {
    #[cfg(test)]
    super::tests_support::trace_etape("bascule");

    // Bascule Demarrer/Arreter armee par le bouton : on laisse passer une
    // frame complete (peinte ET presentee) avec le nouveau libelle avant
    // de lancer le travail lourd, qui gele l'interface le temps de poser
    // les fonds et de lancer mpv.
    if let Some(demarrer) = app.rotation.pending_bascule {
        if bascule_prete(app.rotation.pending_frames) {
            app.rotation.pending_bascule = None;
            app.rotation.pending_frames = 0;
            executer_bascule(app, demarrer);
            app.rotation.bascule_inerte_jusqu_a = Some(Instant::now() + BASCULE_GRACE);
            ctx.request_repaint_after(BASCULE_GRACE);
        } else {
            app.rotation.pending_frames = app.rotation.pending_frames.saturating_add(1);
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests_bascule {
    use super::{bascule_prete, BASCULE_GRACE};

    #[test]
    fn pas_executee_a_la_frame_de_l_armement() {
        // C'est tout l'objet du differe : cette frame-la sert a peindre le
        // bouton dans son nouvel etat. Executer ici reproduirait le bug.
        assert!(!bascule_prete(0));
    }

    #[test]
    fn executee_des_la_frame_suivante() {
        // Une seule frame d'attente : le retour visuel doit etre immediat, on
        // ne s'autorise pas a retarder davantage le demarrage de la rotation.
        assert!(bascule_prete(1));
    }

    #[test]
    fn reste_prete_si_des_frames_supplementaires_passent() {
        // Frames supplementaires possibles (fenetre masquee, repaint retarde) :
        // l'action ne doit jamais rester coincee en attente.
        assert!(bascule_prete(2));
        assert!(bascule_prete(u8::MAX));
    }

    #[test]
    fn delai_de_grace_couvre_le_gel_mesure() {
        // Le gel mesure au journal est d'environ deux secondes, mais les clics
        // d'insistance sont delivres des la reprise : la grace doit couvrir
        // cette remise en file sans bloquer l'utilisateur longtemps.
        assert!(BASCULE_GRACE.as_millis() >= 300);
        assert!(BASCULE_GRACE.as_millis() <= 1000);
    }

    use crate::acp::DecisionBascule;
    use crate::app_update::tests_support::fixture_test;
    use std::time::{Duration, Instant};

    #[test]
    fn set_arme_pending_sans_executer() {
        let mut app = fixture_test();
        assert_eq!(
            app.set_rotation_enabled(true),
            DecisionBascule::Appliquer { enabled: true }
        );
        assert!(app.rotation.running);
        assert_eq!(app.rotation.pending_bascule, Some(true));
        assert_eq!(app.rotation.pending_frames, 0);
        assert_eq!(
            app.set_rotation_enabled(true),
            DecisionBascule::DejaDansLEtat
        );
        assert_eq!(app.rotation.pending_bascule, Some(true));
    }

    #[test]
    fn demarrer_ne_laisse_pas_la_minuterie_tirer_avant_la_bascule() {
        let mut app = fixture_test();
        app.config.interval_secs = 60;
        app.rotation.next_tick = Instant::now() - Duration::from_secs(1);
        let _ = app.set_rotation_enabled(true);
        assert!(!crate::app_update::minuterie::timer_doit_tirer(
            app.rotation.running,
            app.rotation.pause_reste.is_some(),
            app.interface.quitting,
            Instant::now() >= app.rotation.next_tick,
            app.rotation.ecran_noir,
        ));
        assert_eq!(app.rotation.pending_bascule, Some(true));
    }

    #[test]
    fn set_occupe_pendant_la_grace() {
        let mut app = fixture_test();
        app.rotation.running = true;
        app.rotation.bascule_inerte_jusqu_a = Some(Instant::now() + Duration::from_secs(60));
        assert_eq!(app.set_rotation_enabled(false), DecisionBascule::Occupe);
        assert!(app.rotation.running);
        assert!(app.rotation.pending_bascule.is_none());
        assert_eq!(
            app.set_rotation_enabled(true),
            DecisionBascule::DejaDansLEtat
        );
    }

    #[test]
    fn occupe_mappe_sur_busy_cote_contrat() {
        use crate::acp::contract::{encoder_erreur, CodeErreur};
        let s = encoder_erreur("e1", Some("i"), Some(1), CodeErreur::Busy);
        assert!(s.contains("\"ok\":false"));
        assert!(s.contains("\"code\":\"busy\""));
        assert!(s.contains("\"retryable\":true"));
    }
}
