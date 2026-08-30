//! Journal de diagnostic minimal, une ligne par evenement, horodatage en secondes epoch.
//! Lisible via PowerShell : [DateTimeOffset]::FromUnixTimeSeconds(secs).
//! Best effort, jamais bloquant : toute erreur d'ecriture est ignoree silencieusement.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Chemin du fichier journal, a cote de l'executable.
/// Renvoie None si current_exe() echoue.
///
/// Visible dans le crate (P1-2, bande DIAGNOSTIC de l'onglet Avance) : l'UI
/// affiche ce chemin et propose de l'ouvrir, sans jamais le recalculer
/// autrement qu'en appelant cette meme fonction.
pub(crate) fn log_path() -> Option<PathBuf> {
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

// Instrumentation de la phase 1 du chantier
// docs/specs/2026-08-15-latence-demarrage-thread-ui.md : accumulateur de
// mesures par etape, destine a attribuer le cout du gel de l'interface au
// clic sur "Demarrer". Le code instrumente tourne entierement sur le thread
// UI, d'ou le thread_local plutot qu'un etat partage synchronise.
thread_local! {
    static MESURES: RefCell<HashMap<&'static str, (u128, u32)>> = RefCell::new(HashMap::new());
}

/// Vide l'accumulateur de mesures courant.
pub fn mesure_reinit() {
    MESURES.with(|m| m.borrow_mut().clear());
}

/// Ajoute au cumul de `etiquette` le temps ecoule depuis `depuis`, en
/// microsecondes, et incremente son compteur d'appels. Les etiquettes
/// s'accumulent : plusieurs appels de la meme etiquette dans un lot
/// s'additionnent.
pub fn compter(etiquette: &'static str, depuis: Instant) {
    let ecoule = depuis.elapsed().as_micros();
    MESURES.with(|m| {
        let mut m = m.borrow_mut();
        let entree = m.entry(etiquette).or_insert((0u128, 0u32));
        entree.0 += ecoule;
        entree.1 += 1;
    });
}

/// Renvoie le contenu de l'accumulateur (etiquette, microsecondes cumulees,
/// nombre d'appels), trie par microsecondes decroissantes.
pub fn mesures() -> Vec<(&'static str, u128, u32)> {
    MESURES.with(|m| {
        let m = m.borrow();
        let mut v: Vec<(&'static str, u128, u32)> =
            m.iter().map(|(&k, &(us, n))| (k, us, n)).collect();
        v.sort_by_key(|&(_, us, _)| std::cmp::Reverse(us));
        v
    })
}

/// Formate la ligne de journal de profilage. Fonction pure : aucun acces au
/// thread_local, aucun I/O. `portee` nomme la section mesuree (`apply_batch`,
/// `refresh`) : plusieurs sections cohabitent dans le meme journal et doivent
/// rester distinguables a la lecture.
pub fn format_mesures(
    portee: &str,
    total_us: u128,
    mesures: &[(&'static str, u128, u32)],
) -> String {
    let mut s = format!("profil {portee} total={}ms", total_us / 1000);
    for (etiquette, us, appels) in mesures {
        s.push_str(&format!(" | {etiquette}={}ms x{appels}", us / 1000));
    }
    s
}

/// Formate et journalise le contenu courant de l'accumulateur de mesures.
pub fn log_mesures(portee: &str, total_us: u128) {
    let m = mesures();
    log(&format_mesures(portee, total_us, &m));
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

    #[test]
    fn format_mesures_plusieurs_etiquettes() {
        let m = vec![
            ("create_host", 900_000u128, 2u32),
            ("spawn", 600_000u128, 2u32),
            ("get_wallpaper", 300_000u128, 4u32),
        ];
        let ligne = format_mesures("apply_batch", 1_980_000, &m);
        assert_eq!(
            ligne,
            "profil apply_batch total=1980ms | create_host=900ms x2 | spawn=600ms x2 | get_wallpaper=300ms x4"
        );
    }

    #[test]
    fn format_mesures_liste_vide_ne_produit_que_le_prefixe() {
        let ligne = format_mesures("apply_batch", 1_980_000, &[]);
        assert_eq!(ligne, "profil apply_batch total=1980ms");
    }

    #[test]
    fn format_mesures_nomme_la_portee_mesuree() {
        // Deux sections mesurees cohabitent dans le journal : la portee doit
        // apparaitre telle quelle pour qu'on puisse les distinguer.
        let m = vec![("scan_dossiers", 1_900_000u128, 1u32)];
        let ligne = format_mesures("refresh", 1_950_000, &m);
        assert_eq!(
            ligne,
            "profil refresh total=1950ms | scan_dossiers=1900ms x1"
        );
    }

    #[test]
    fn compter_accumule_deux_appels_de_la_meme_etiquette() {
        mesure_reinit();
        let t = Instant::now();
        compter("set_wallpaper", t);
        compter("set_wallpaper", t);
        let m = mesures();
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].0, "set_wallpaper");
        assert_eq!(m[0].2, 2);
    }

    #[test]
    fn mesures_triees_du_plus_couteux_au_moins_couteux() {
        mesure_reinit();
        // depuis differents pour obtenir des cumuls distincts et ordonnes.
        let ancien = Instant::now() - std::time::Duration::from_millis(30);
        let recent = Instant::now() - std::time::Duration::from_millis(10);
        compter("lent", ancien);
        compter("rapide", recent);
        let m = mesures();
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].0, "lent");
        assert_eq!(m[1].0, "rapide");
        assert!(m[0].1 >= m[1].1);
    }

    #[test]
    fn mesure_reinit_vide_l_accumulateur() {
        mesure_reinit();
        compter("etape", Instant::now());
        assert!(!mesures().is_empty());
        mesure_reinit();
        assert!(mesures().is_empty());
    }
}
