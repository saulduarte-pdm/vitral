//! File FIFO unique vers le thread UI (capacite 8).

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::time::Duration;

use super::contract::Commande;

pub(crate) const CAPACITE: usize = 8;
pub(crate) const TIMEOUT_UI: Duration = Duration::from_millis(1_000);

pub(crate) struct Job {
    pub(crate) request_id: String,
    pub(crate) commande: Commande,
    pub(crate) reponse: SyncSender<String>,
}

pub(crate) fn scinder() -> (SyncSender<Job>, Receiver<Job>) {
    mpsc::sync_channel(CAPACITE)
}

pub(crate) fn enqueuer(tx: &SyncSender<Job>, job: Job) -> Result<(), TrySendError<Job>> {
    tx.try_send(job)
}

pub(crate) fn attendre_reponse(rx: Receiver<String>) -> Result<String, RecvTimeoutError> {
    rx.recv_timeout(TIMEOUT_UI)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acp::contract::Commande;

    fn job(id: &str, tx: SyncSender<String>) -> Job {
        Job {
            request_id: id.to_owned(),
            commande: Commande::StateGet,
            reponse: tx,
        }
    }

    #[test]
    fn neuvieme_est_busy() {
        let (tx, _rx) = scinder();
        for i in 0..CAPACITE {
            let (r_tx, _r_rx) = mpsc::sync_channel(1);
            enqueuer(&tx, job(&format!("j{i}"), r_tx)).expect("slot");
        }
        let (r_tx, _r_rx) = mpsc::sync_channel(1);
        assert!(matches!(
            enqueuer(&tx, job("plein", r_tx)),
            Err(TrySendError::Full(_))
        ));
    }

    #[test]
    fn timeout_canal_ferme() {
        let (tx, rx) = mpsc::sync_channel::<String>(1);
        drop(tx);
        assert!(matches!(
            rx.recv_timeout(Duration::from_millis(1)),
            Err(RecvTimeoutError::Disconnected)
        ));
    }
}
