//! Audit JSONL best-effort, hors UI, fail-open.

use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

use super::contract::CodeErreur;

const CAPACITE: usize = 128;
const TAILLE_ROTATION: u64 = 256 * 1024;

#[derive(Clone, Copy)]
pub(crate) struct Evenement {
    pub(crate) capability: &'static str,
    pub(crate) outcome: &'static str,
    pub(crate) error_code: Option<CodeErreur>,
    pub(crate) duration_ms: u128,
}

struct Ligne {
    ts: u64,
    request_id_hash: String,
    instance_id: String,
    ev: Evenement,
    lost: u64,
}

pub(crate) struct Audit {
    tx: SyncSender<Ligne>,
    pertes: Arc<AtomicU64>,
    _thread: JoinHandle<()>,
}

impl Audit {
    pub(crate) fn demarrer(chemin: PathBuf, hors_cloud: bool) -> Self {
        let (tx, rx) = mpsc::sync_channel::<Ligne>(CAPACITE);
        let pertes = Arc::new(AtomicU64::new(0));
        let pertes_t = Arc::clone(&pertes);
        let thread = std::thread::Builder::new()
            .name("acp-audit".to_owned())
            .spawn(move || {
                ecrire_boucle(rx, chemin, hors_cloud, &pertes_t);
            })
            .unwrap_or_else(|_| std::thread::spawn(|| {}));
        Self {
            tx,
            pertes,
            _thread: thread,
        }
    }

    pub(crate) fn enregistrer(&self, instance_id: &str, request_id: &str, ev: Evenement) {
        let lost = self.pertes.load(Ordering::Relaxed);
        let ligne = Ligne {
            ts: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            request_id_hash: hasher_id(request_id),
            instance_id: instance_id.to_owned(),
            ev,
            lost,
        };
        if let Err(TrySendError::Full(_)) = self.tx.try_send(ligne) {
            self.pertes.fetch_add(1, Ordering::Relaxed);
        }
    }
}

pub(crate) fn hasher_id(request_id: &str) -> String {
    let mut h = Sha256::new();
    h.update(request_id.as_bytes());
    h.finalize().iter().map(|x| format!("{x:02x}")).collect()
}

fn ecrire_boucle(rx: mpsc::Receiver<Ligne>, chemin: PathBuf, hors_cloud: bool, pertes: &AtomicU64) {
    let mut file = ouvrir(&chemin, hors_cloud);
    let mut tampon: VecDeque<Ligne> = VecDeque::new();
    while let Ok(ligne) = rx.recv() {
        tampon.push_back(ligne);
        while let Ok(plus) = rx.try_recv() {
            tampon.push_back(plus);
        }
        file = vider_tampon(file, &mut tampon, &chemin, hors_cloud, pertes);
    }
}

fn vider_tampon(
    file: Option<File>,
    tampon: &mut VecDeque<Ligne>,
    chemin: &PathBuf,
    hors_cloud: bool,
    pertes: &AtomicU64,
) -> Option<File> {
    let Some(mut f) = file else {
        pertes.fetch_add(tampon.len() as u64, Ordering::Relaxed);
        tampon.clear();
        return None;
    };
    while let Some(l) = tampon.pop_front() {
        if writeln!(f, "{}", formater(&l)).is_err() {
            pertes.fetch_add(1 + tampon.len() as u64, Ordering::Relaxed);
            tampon.clear();
            return None;
        }
    }
    let _ = f.flush();
    let trop_gros = f
        .metadata()
        .map(|m| m.len() >= TAILLE_ROTATION)
        .unwrap_or(false);
    if trop_gros {
        drop(f);
        let old = chemin.with_extension("jsonl.old");
        let _ = std::fs::rename(chemin, &old);
        return ouvrir(chemin, hors_cloud);
    }
    Some(f)
}

fn ouvrir(chemin: &PathBuf, hors_cloud: bool) -> Option<File> {
    if let Some(parent) = chemin.parent() {
        let _ = std::fs::create_dir_all(parent);
        if hors_cloud {
            crate::paths::appliquer_hors_cloud(parent);
        }
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(chemin)
        .ok()
}

fn formater(l: &Ligne) -> String {
    let err = l.ev.error_code.map(CodeErreur::as_str).unwrap_or("");
    format!(
        "{{\"ts\":{},\"event\":\"acp\",\"capability\":\"{}\",\"outcome\":\"{}\",\"error_code\":\"{}\",\"duration_ms\":{},\"request_id\":\"{}\",\"instance_id\":\"{}\",\"lost\":{}}}",
        l.ts,
        l.ev.capability,
        l.ev.outcome,
        err,
        l.ev.duration_ms,
        l.request_id_hash,
        l.instance_id,
        l.lost
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_stable_sans_clair() {
        let h = hasher_id("secret-id");
        assert_eq!(h.len(), 64);
        assert!(!h.contains("secret"));
    }

    #[test]
    fn hash_vecteur_de_test_abc() {
        assert_eq!(
            hasher_id("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn formater_allowlist() {
        let l = Ligne {
            ts: 1,
            request_id_hash: "ab".into(),
            instance_id: "i".into(),
            ev: Evenement {
                capability: "vitral.state.get",
                outcome: "ok",
                error_code: None,
                duration_ms: 3,
            },
            lost: 0,
        };
        let s = formater(&l);
        assert!(!s.contains("SID"));
        assert!(!s.contains("pipe"));
        assert!(s.contains("\"lost\":0"));
    }
}
