//! Journal de diagnostic minimal, une ligne par evenement, horodatage en secondes epoch.
//! Lisible via PowerShell : [DateTimeOffset]::FromUnixTimeSeconds(secs).
//! Best effort, jamais bloquant : toute erreur d'ecriture est ignoree silencieusement.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Chemin du fichier journal, a cote de l'executable.
/// Renvoie None si current_exe() echoue.
fn log_path() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    Some(dir.join("diagnostic.log"))
}

/// Chemin de l'ancien journal (rotation a 512 Kio).
fn old_log_path() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    Some(dir.join("diagnostic.old.log"))
}

/// Formate une ligne de journal : "{secs_epoch} | {msg}\n".
/// Fonction pure exposee pour les tests unitaires.
pub fn format_line(secs: u64, msg: &str) -> String {
    format!("{secs} | {msg}\n")
}

/// Ecrit une ligne de diagnostic dans diagnostic.log (best effort).
/// Toute erreur est ignoree silencieusement.
pub fn log(msg: &str) {
    let Some(path) = log_path() else {
        return;
    };
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = format_line(secs, msg);
    use std::io::Write as _;
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(line.as_bytes()));
}

/// Initialise le journal au demarrage.
/// Si diagnostic.log depasse 512 Kio, il est renomme en diagnostic.old.log
/// (ecrase l'ancien .old si present). Puis logue "demarrage app".
pub fn init() {
    const MAX_SIZE: u64 = 512 * 1024;
    if let (Some(path), Some(old)) = (log_path(), old_log_path()) {
        if path.exists() {
            let too_large = std::fs::metadata(&path)
                .map(|m| m.len() > MAX_SIZE)
                .unwrap_or(false);
            if too_large {
                // rename ecrase la destination si elle existe deja.
                let _ = std::fs::rename(&path, &old);
            }
        }
    }
    log("demarrage app");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_line_contient_secs_et_message() {
        let ligne = format_line(1700000000, "test ok");
        assert_eq!(ligne, "1700000000 | test ok\n");
    }

    #[test]
    fn format_line_se_termine_par_saut_de_ligne() {
        let ligne = format_line(0, "msg");
        assert!(ligne.ends_with('\n'), "la ligne doit se terminer par \\n");
    }

    #[test]
    fn format_line_separe_par_pipe() {
        let ligne = format_line(42, "evenement");
        assert!(
            ligne.contains(" | "),
            "la ligne doit contenir ' | ' comme separateur"
        );
    }

    #[test]
    fn log_ne_panique_pas() {
        // log() est best effort : quel que soit l'environnement de test,
        // l'appel ne doit jamais paniquer.
        log("test unitaire diag::log");
    }

    #[test]
    fn init_ne_panique_pas() {
        // Meme garantie que log() : init() ne doit jamais paniquer.
        init();
    }
}
