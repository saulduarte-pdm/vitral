//! Etape "videos" du cycle : watchdogs des sessions video et filet de
//! securite du z-order.

use std::time::Duration;

use crate::diag;
use crate::i18n::{tr, TrKey};
use crate::mpv_integrite::EtatIntegriteMpv;
use crate::App;

/// Porte au JOURNAL (P2-2) le resultat de la verification d'integrite de
/// mpv.exe, une seule fois par execution. Le hachage tourne dans un thread de
/// fond declenche au premier lancement video : le resultat n'existe donc pas
/// au moment ou la video demarre, on le releve au premier tick qui le voit.
///
/// `EtatIntegriteMpv::Inconnu` (build depuis les sources, aucune empreinte de
/// reference) ne produit aucune ligne : il n'y a rien a en dire a
/// l'utilisateur. La trace complete reste dans le journal de diagnostic.
fn journaliser_integrite_mpv(app: &mut App) {
    if app.media.integrite_mpv_journalisee {
        return;
    }
    let Some((etat, _)) = app
        .media
        .integrite_mpv
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|(e, h)| (*e, h.clone())))
    else {
        return;
    };
    app.media.integrite_mpv_journalisee = true;
    let cle = match etat {
        EtatIntegriteMpv::Conforme => TrKey::JournalIntegriteMpvOk,
        EtatIntegriteMpv::NonConforme => TrKey::JournalIntegriteMpvAlerte,
        EtatIntegriteMpv::Indisponible => TrKey::JournalIntegriteMpvIndisponible,
        EtatIntegriteMpv::Inconnu => return,
    };
    app.interface
        .status
        .journaliser(tr(app.interface.lang, cle));
}

pub(in crate::app_update) fn executer(app: &mut App, ctx: &egui::Context) {
    #[cfg(test)]
    super::tests_support::trace_etape("videos");

    journaliser_integrite_mpv(app);

    // Fin de video detectee entre deux ticks : remplacer immediatement
    // les seuls ecrans liberes, sans attendre le prochain tick ni faire
    // tourner les autres ecrans en avance (leur cadence est inchangee).
    // MEME rotation arretee : un "Fond suivant" manuel peut lancer des
    // videos avec running=false ; sans ce nettoyage, la session terminee
    // resterait dans self.media.videos et son hote (pinceau noir, mpv sorti)
    // couvrirait l'ecran en noir indefiniment.
    if !app.media.videos.is_empty() {
        let mut liberes: Vec<usize> = Vec::new();
        let mut unreadable_ajoute = false;
        for v in app.media.videos.iter_mut() {
            // Watchdog de fenetre : mpv reste vivant sans jamais creer sa
            // fenetre enfant dans l'hote (I/O bloquee sur un fichier
            // devenu illisible, dossier supprime pendant la lecture). Le
            // watchdog de duree (is_overdue ci-dessous) ne peut pas tirer
            // dans ce cas car la duree Shell est inconnue (None). Le
            // fichier n'a jamais rien affiche : il est exclu de la
            // rotation.
            if v.is_fenetre_manquante() {
                let nom = v
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                diag::log(&format!(
                    "watchdog fenetre: kill {nom} ecran {} elapsed={}s (aucune fenetre mpv dans l'hote)",
                    v.screen,
                    v.elapsed().as_secs()
                ));
                app.media.unreadable.insert(v.path.clone());
                unreadable_ajoute = true;
                v.kill();
            }
            // Watchdog : mpv depassant la duree connue du fichier + marge est
            // repute bloque (fichier aux metadonnees cassees, demuxer qui ne
            // sort jamais) : on le tue, ce qui rend finished_success Some et
            // libere l'ecran ci-dessous. elapsed > marge (30 s) > seuil
            // failed_fast (10 s) : la video n'est PAS marquee unreadable.
            if v.is_overdue() {
                let nom = v
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                diag::log(&format!(
                    "watchdog: kill {nom} ecran {} elapsed={}s duree={:?}s",
                    v.screen,
                    v.elapsed().as_secs(),
                    v.duration_secs()
                ));
                v.kill();
            }
            if v.finished_success().is_some() {
                diag::log(&format!("video terminee ecran {}", v.screen));
                liberes.push(v.screen);
            }
        }
        if !liberes.is_empty() {
            app.apply_batch_on(Some(&liberes));
            // Meme regle que ban+remplacer / corbeille du fond courant : l'image
            // posee a la fin de la video tient un intervalle complet (pas le
            // reliquat du tick deja arme pendant la lecture).
            app.rearm_timer();
            // Course etroite mais reelle : une video peut se terminer
            // pendant une pause (elle etait deja en fin de lecture au
            // moment du clic). Le lot de remplacement peut alors lancer
            // une video, qui demarrerait en lecture alors que
            // l'utilisateur se croit en pause. On fige les sessions
            // nouvellement lancees ; celles deja en pause sont ignorees
            // pour eviter un aller-retour IPC inutile.
            if app.rotation.pause_reste.is_some() {
                for v in app.media.videos.iter().filter(|v| !v.en_pause()) {
                    v.set_pause(true);
                }
            }
        }
        if unreadable_ajoute {
            app.persist_state();
        }
    }

    // Pendant une video : filet de securite du z-order de la fenetre hote.
    // Le mecanisme principal est le hook WinEvent installe par VideoSession
    // (re-raise en quelques ms des que explorer recree le WorkerW du fond,
    // Windows 11 24H2+). Ce reveil a 250 ms couvre les cas ou le hook n'a
    // pas pu s'installer ou raterait un evenement ; raise() est desormais
    // no-op si l'hote est deja bien place, le cout est marginal. Il sert
    // aussi de scrutation des fins de video pour le bloc ci-dessus.
    if !app.media.videos.is_empty() {
        for v in &app.media.videos {
            v.raise();
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
