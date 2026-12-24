//! Etape "rafraichissement" du cycle : reception du resultat d'un scan de
//! fond.

use std::time::Duration;

use crate::diag;
use crate::App;

pub(in crate::app_update) fn executer(app: &mut App, ctx: &egui::Context) {
    #[cfg(test)]
    super::tests_support::trace_etape("rafraichissement");

    // Reception du resultat d'un scan de fond (refresh::lancer, lot 2 de
    // docs/archive/specs/2026-08-15-latence-demarrage-thread-ui.md) : place AVANT
    // le bloc pending_bascule pour que la playlist soit a jour avant tout
    // travail declenche cette meme frame. try_recv() : ne bloque jamais le
    // thread UI, le canal est simplement vide tant que le thread "refresh"
    // n'a pas fini.
    if let Some(rx) = app.media.refresh_rx.as_ref() {
        if let Ok((generation, resultat)) = rx.try_recv() {
            app.media.refresh_rx = None;
            if crate::refresh::resultat_utilisable(generation, app.media.refresh_generation) {
                app.appliquer_refresh(resultat);
                if let Some(lance_a) = app.rotation.refresh_lance_a.take() {
                    diag::log(&format!(
                        "refresh asynchrone: attente={}ms",
                        lance_a.elapsed().as_millis()
                    ));
                }
                if app.rotation.demarrage_apres_refresh {
                    app.rotation.demarrage_apres_refresh = false;
                    app.apply_next();
                    app.rearm_timer();
                }
            } else {
                // Resultat perime (une demande plus recente a remplace le
                // Receiver) : rien a appliquer, l'etat courant reflete deja
                // le scan le plus recent en cours ou termine.
                app.rotation.refresh_lance_a = None;
            }
        } else {
            // Scan toujours en cours : sans ce reveil, egui ne repeint pas
            // tant qu'aucune autre entree n'arrive et le resultat ne
            // serait jamais recu.
            ctx.request_repaint_after(Duration::from_millis(30));
        }
    }
}
