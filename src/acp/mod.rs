//! Plan de controle applicatif local (POC named pipe JSON).

mod audit;
pub(crate) mod contract;
mod enabled;
mod favorites;
pub(crate) mod identite;
mod interface;
mod pas;
mod pause;
mod pipe;
mod profile;
mod projection;
mod queue;
mod stop;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use rand::RngCore;

use crate::App;

use audit::Audit;
use contract::{encoder_erreur, encoder_get, encoder_pause, CodeErreur, Commande};
use identite::Identite;
use pipe::{Serveur, NOM_PIPE};
use projection::{projeter, reviser, CorpsProjection, EntreeProjection, Snapshot};
use queue::Job;

pub(crate) use enabled::{decider_set_enabled, DecisionBascule};
pub(crate) use favorites::{decider_set_favorites_mode, DecisionFavoris};
pub(crate) use interface::{coquille_nommee, decider_modele, nom_coquille, DecisionInterface};
pub(crate) use pas::{decider_pas, decider_pas_ecran, DecisionPas, DecisionPasEcran};
pub(crate) use pause::DecisionPause as StatutPause;
pub(crate) use pause::{decider_set_paused, DecisionPause};
pub(crate) use profile::{decider_set_active, DecisionProfil};
pub(crate) use stop::{decider_set_stop, DecisionStop};

pub(crate) struct AcpEtat {
    pub(crate) instance_id: String,
    state_revision: u64,
    dernier_corps: Option<CorpsProjection>,
    jobs: Option<Receiver<Job>>,
    stop: Arc<AtomicBool>,
    serveur: Option<Serveur>,
    audit: Option<Arc<Audit>>,
    waker: Arc<Mutex<Option<egui::Context>>>,
}

impl AcpEtat {
    pub(crate) fn inactif() -> Self {
        Self {
            instance_id: nouvel_instance_id(),
            state_revision: 0,
            dernier_corps: None,
            jobs: None,
            stop: Arc::new(AtomicBool::new(false)),
            serveur: None,
            audit: None,
            waker: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn demarrer(hors_cloud: bool) -> Self {
        let mut etat = Self::inactif();
        let Some(identite) = Identite::du_processus() else {
            crate::diag::log("acp pipe: create failed code=token");
            return etat;
        };
        let (tx, rx) = queue::scinder();
        let chemin = crate::paths::appdata_path("acp-audit.jsonl");
        let audit = Arc::new(Audit::demarrer(chemin, hors_cloud));
        let actives = Arc::new(AtomicUsize::new(0));
        let Some(serveur) = Serveur::lancer(
            NOM_PIPE.to_owned(),
            identite,
            tx,
            Arc::clone(&audit),
            etat.instance_id.clone(),
            Arc::clone(&etat.waker),
            Arc::clone(&etat.stop),
            actives,
        ) else {
            crate::diag::log("acp pipe: create failed code=thread");
            return etat;
        };
        etat.jobs = Some(rx);
        etat.serveur = Some(serveur);
        etat.audit = Some(audit);
        etat
    }

    pub(crate) fn installer_waker(&self, ctx: egui::Context) {
        if let Ok(mut g) = self.waker.lock() {
            *g = Some(ctx);
        }
    }

    pub(crate) fn arreter(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(mut s) = self.serveur.take() {
            s.arreter(NOM_PIPE);
        }
        self.jobs = None;
    }
}

fn nouvel_instance_id() -> String {
    let mut b = [0u8; 16];
    rand::rng().fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub(crate) fn traiter_file(app: &mut App, ctx: &egui::Context) {
    let job = {
        let Some(rx) = app.acp.jobs.as_ref() else {
            return;
        };
        match rx.try_recv() {
            Ok(j) => j,
            Err(_) => return,
        }
    };
    let reponse = executer_job(app, &job);
    let _ = job.reponse.send(reponse);
    // Peindre APRES la mutation : le reveil worker a lieu a l'enqueue,
    // avant `set_pause`. Sans ce second request, egui peut rester sur
    // la tessellation d'avant (carré pause / LED).
    ctx.request_repaint();
}

fn executer_job(app: &mut App, job: &Job) -> String {
    synchroniser_revision(app);
    match job.commande {
        Commande::StateGet => {
            let snap = snapshot_app(app);
            encoder_get(
                &job.request_id,
                &snap.instance_id,
                snap.state_revision,
                serde_json::to_value(&snap).unwrap_or(serde_json::Value::Null),
            )
        }
        Commande::SetPaused { paused } => match app.set_pause(paused) {
            DecisionPause::RotationArretee => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::PreconditionFailed,
            ),
            DecisionPause::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionPause::Appliquer { .. } => {
                synchroniser_revision(app);
                encoder_pause(
                    &job.request_id,
                    &app.acp.instance_id,
                    app.acp.state_revision,
                    false,
                )
            }
        },
        Commande::SetEnabled { enabled } => match app.set_rotation_enabled(enabled) {
            DecisionBascule::Occupe => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::Busy,
            ),
            DecisionBascule::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionBascule::Appliquer { .. } => {
                synchroniser_revision(app);
                encoder_pause(
                    &job.request_id,
                    &app.acp.instance_id,
                    app.acp.state_revision,
                    false,
                )
            }
        },
        Commande::SetFavoritesMode { enabled } => match app.basculer_favoris(enabled) {
            DecisionFavoris::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionFavoris::Appliquer { .. } => {
                synchroniser_revision(app);
                encoder_pause(
                    &job.request_id,
                    &app.acp.instance_id,
                    app.acp.state_revision,
                    false,
                )
            }
        },
        Commande::SetExcludeFavoritesMode { enabled } => match app.basculer_hors_favoris(enabled) {
            DecisionFavoris::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionFavoris::Appliquer { .. } => {
                synchroniser_revision(app);
                encoder_pause(
                    &job.request_id,
                    &app.acp.instance_id,
                    app.acp.state_revision,
                    false,
                )
            }
        },
        Commande::SetActive { ref name } => match app.basculer_profil(name) {
            DecisionProfil::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionProfil::Inconnu => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::InvalidParameters,
            ),
            DecisionProfil::Appliquer { .. } => {
                synchroniser_revision(app);
                encoder_pause(
                    &job.request_id,
                    &app.acp.instance_id,
                    app.acp.state_revision,
                    false,
                )
            }
        },
        Commande::SetStop { enabled } => match app.set_stop(enabled) {
            DecisionStop::RotationArretee => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::PreconditionFailed,
            ),
            DecisionStop::DejaDansLEtat => encoder_pause(
                &job.request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                true,
            ),
            DecisionStop::Appliquer { .. } => {
                synchroniser_revision(app);
                encoder_pause(
                    &job.request_id,
                    &app.acp.instance_id,
                    app.acp.state_revision,
                    false,
                )
            }
        },
        Commande::Advance => match app.advance() {
            DecisionPas::RotationArretee => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::PreconditionFailed,
            ),
            DecisionPas::Appliquer => {
                let rev = bumper_revision_apres_pas(app);
                encoder_pause(&job.request_id, &app.acp.instance_id, rev, false)
            }
        },
        Commande::AdvanceDisplay { display } => match app.advance_display(display) {
            DecisionPasEcran::EcranInconnu => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::InvalidParameters,
            ),
            DecisionPasEcran::Refuse => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::PreconditionFailed,
            ),
            DecisionPasEcran::Appliquer { .. } => {
                let rev = bumper_revision_apres_pas(app);
                encoder_pause(&job.request_id, &app.acp.instance_id, rev, false)
            }
        },
        Commande::Previous => match app.previous() {
            DecisionPas::RotationArretee => encoder_erreur(
                &job.request_id,
                Some(&app.acp.instance_id),
                Some(app.acp.state_revision),
                CodeErreur::PreconditionFailed,
            ),
            DecisionPas::Appliquer => {
                let rev = bumper_revision_apres_pas(app);
                encoder_pause(&job.request_id, &app.acp.instance_id, rev, false)
            }
        },
        Commande::SetInterface { ref name } => {
            let decision = app.set_interface(name);
            repondre_interface(app, &job.request_id, decision)
        }
        Commande::SetColorPreset { preset } => {
            let decision = app.set_modele_couleurs(preset);
            repondre_interface(app, &job.request_id, decision)
        }
    }
}

fn repondre_interface(app: &mut App, request_id: &str, decision: DecisionInterface) -> String {
    let code = match decision {
        DecisionInterface::Inconnu => CodeErreur::InvalidParameters,
        DecisionInterface::Refuse => CodeErreur::PreconditionFailed,
        DecisionInterface::Appliquer | DecisionInterface::DejaDansLEtat => {
            synchroniser_revision(app);
            return encoder_pause(
                request_id,
                &app.acp.instance_id,
                app.acp.state_revision,
                decision == DecisionInterface::DejaDansLEtat,
            );
        }
    };
    encoder_erreur(
        request_id,
        Some(&app.acp.instance_id),
        Some(app.acp.state_revision),
        code,
    )
}

pub(crate) fn synchroniser_revision(app: &mut App) {
    let corps = corps_depuis_app(app);
    reviser(
        &mut app.acp.dernier_corps,
        corps,
        &mut app.acp.state_revision,
    );
}

/// Un pas n'expose pas le lot dans la projection : `reviser` peut donc
/// rester muet. On bump quand même, sinon un retry ressemble à un no-op.
fn bumper_revision_apres_pas(app: &mut App) -> u64 {
    let avant = app.acp.state_revision;
    synchroniser_revision(app);
    if app.acp.state_revision == avant {
        app.acp.state_revision = avant.saturating_add(1);
    }
    app.acp.state_revision
}

fn corps_depuis_app(app: &App) -> CorpsProjection {
    let sessions = app.media.videos.len();
    let sessions_en_pause = app.media.videos.iter().filter(|v| v.en_pause()).count();
    let mpv_verifie = app
        .media
        .integrite_mpv
        .lock()
        .map(|g| g.is_some())
        .unwrap_or(false);
    projeter(EntreeProjection {
        stopping: app.interface.quitting || app.acp.stop.load(Ordering::SeqCst),
        running: app.rotation.running,
        paused: app.rotation.pause_reste.is_some(),
        cycle_exhausted: app.interface.cycle_epuise,
        favoris_actif: app.config.favoris_actif,
        hors_favoris_actif: app.config.hors_favoris_actif,
        profil_actif: &app.config.profil_actif,
        displays: app.media.monitor_count,
        sessions,
        sessions_en_pause,
        mpv_absent: app.media.mpv_absent,
        mpv_verifie,
        interface: nom_coquille(app.interface.coquille),
        modele_couleurs: app.modele_couleurs(),
    })
}

fn snapshot_app(app: &App) -> Snapshot {
    Snapshot {
        instance_id: app.acp.instance_id.clone(),
        state_revision: app.acp.state_revision,
        corps: corps_depuis_app(app),
    }
}
