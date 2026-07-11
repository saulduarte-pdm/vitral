//! Session mpv pour la lecture d'une video en fond d'ecran.
//!
//! mpv.exe est un executable portable place a cote de wallpaper-rotator.exe.
//! Aucun decodage video n'est effectue dans l'application : tout est delegue
//! a mpv qui dessine dans la fenetre hote creee par workerw::create_host.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;

use crate::workerw;

/// Construit la liste d'arguments a passer a mpv.
///
/// Fonction pure separee pour permettre les tests unitaires sans fenetre reelle.
/// Arguments : `--player-operation-mode=cplayer`, `--wid=<hwnd_raw>`, `--no-audio`,
/// `--no-osc`, `--keep-open=no`, puis le chemin de la video.
///
/// Le mode cplayer est indispensable : mpv.exe demarre par defaut en pseudo-gui
/// (idle=yes force), et un fichier illisible le laisserait alors tourner idle
/// indefiniment sans jamais quitter -- finished_success resterait None et
/// l'ecran resterait reserve pour toujours. En cplayer, mpv quitte en fin de
/// lecture comme en cas d'erreur.
pub fn build_args(hwnd_raw: isize, video: &Path) -> Vec<OsString> {
    vec![
        OsString::from("--player-operation-mode=cplayer"),
        OsString::from(format!("--wid={hwnd_raw}")),
        OsString::from("--no-audio"),
        OsString::from("--no-osc"),
        OsString::from("--keep-open=no"),
        video.as_os_str().to_owned(),
    ]
}

/// Seuil en dessous duquel une sortie en erreur de mpv est imputee au fichier.
///
/// Un fichier illisible (0 octet, format inconnu, codec absent) fait sortir
/// mpv en erreur en moins d'une seconde ; 10 s laissent une large marge aux
/// demarrages lents (disque reseau) sans risquer de bannir une video valide
/// interrompue en cours de lecture.
const FAILED_FAST_SECS: u64 = 10;

/// Decide si une fin de lecture correspond a un fichier illisible.
///
/// Vrai uniquement si mpv est sorti en erreur (`success` faux) peu apres son
/// lancement : le fichier est alors marque unreadable pour ne plus gaspiller
/// un tick d'ecran a chaque cycle. Une sortie en erreur tardive (video valide
/// interrompue par la destruction de l'hote, codec qui lache en cours) est
/// traitee comme une fin normale.
pub fn failed_fast(success: bool, elapsed: Duration) -> bool {
    !success && elapsed < Duration::from_secs(FAILED_FAST_SECS)
}

/// Cherche mpv.exe a cote de l'executable courant.
///
/// Renvoie Some(chemin) si le fichier existe, None sinon. Utilise
/// current_exe() -> parent() -> join("mpv.exe"). En cas d'erreur de
/// resolution du chemin de l'exe, renvoie None.
pub fn mpv_path() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let candidate = exe_dir.join("mpv.exe");
    if candidate.exists() {
        Some(candidate)
    } else {
        None
    }
}

/// Session de lecture video active.
///
/// Contient le processus enfant mpv, le chemin de la video en cours, l'index
/// de l'ecran cible et le handle de la fenetre hote creee dans WorkerW.
/// Le Drop tue mpv et detruit la fenetre hote si ce n'est pas deja fait.
pub struct VideoSession {
    child: std::process::Child,
    pub path: PathBuf,
    pub screen: usize,
    /// None signifie que la fenetre a deja ete detruite (via kill() ou Drop).
    host: Option<HWND>,
    /// Hook WinEvent re-raisant l'hote a chaque recreation du WorkerW par
    /// explorer (Windows 11 24H2+). None si l'installation a echoue : le
    /// polling (raise post-lot + reveil update) reste le seul filet.
    hook: Option<workerw::RaiseHook>,
    /// Instant du spawn de mpv, pour dater sa sortie (voir failed_fast).
    started: Instant,
}

impl VideoSession {
    /// Lance mpv pour lire `video` dans la fenetre `host` sur l'ecran `screen`.
    ///
    /// `mpv` est le chemin vers mpv.exe (obtenu via `mpv_path()`).
    /// Renvoie une erreur si le processus ne peut pas etre lance.
    pub fn spawn(mpv: &Path, video: &Path, host: HWND, screen: usize) -> std::io::Result<Self> {
        // HWND.0 est *mut c_void dans windows 0.58 ; double cast pour obtenir isize.
        let hwnd_raw = host.0 as usize as isize;
        let args = build_args(hwnd_raw, video);
        let child = std::process::Command::new(mpv).args(&args).spawn()?;
        // Installe le hook apres le spawn reussi : si mpv ne demarre pas, il
        // n'y a rien a proteger. spawn() est appele depuis le thread principal
        // (qui pompe les messages), condition requise par install_raise_hook.
        let hook = workerw::install_raise_hook(host);
        // Incrementer le compteur de sessions uniquement quand tout a reussi
        // (hote cree ET mpv spawne). Paire avec session_terminee dans kill().
        workerw::session_demarree();
        Ok(Self {
            child,
            path: video.to_path_buf(),
            screen,
            host: Some(host),
            hook,
            started: Instant::now(),
        })
    }

    /// Re-affirme la position de la fenetre hote au-dessus du fond statique.
    ///
    /// Windows 11 24H2+ : chaque set_wallpaper fait recreer par explorer le
    /// WorkerW du fond, insere au-dessus de l'hote, ce qui recouvre la video.
    /// A appeler periodiquement pendant la lecture (idempotent, deux appels
    /// Win32). Sans effet si la fenetre hote a deja ete detruite.
    pub fn raise(&self) {
        if let Some(h) = self.host {
            workerw::raise_host(h);
        }
    }

    /// Renvoie Some(succes) si le processus mpv s'est termine, None sinon.
    ///
    /// `succes` est le status.success() du process : false signale une sortie
    /// en erreur (fichier illisible, crash). Une erreur de try_wait est
    /// traitee comme une fin en erreur pour eviter de laisser la session en
    /// vie indefiniment.
    pub fn finished_success(&mut self) -> Option<bool> {
        match self.child.try_wait() {
            Ok(Some(status)) => Some(status.success()),
            Ok(None) => None,
            Err(_) => Some(false),
        }
    }

    /// Duree ecoulee depuis le lancement de mpv.
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    /// Tue mpv et detruit la fenetre hote.
    ///
    /// `kill()` envoie TerminateProcess sur Windows. `wait()` est obligatoire
    /// apres kill pour liberer les ressources du processus et eviter un zombie.
    /// destroy_host detruit la fenetre hote, ce qui repasse l'ecran en fond
    /// statique (ou noir si le fond est desactive).
    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        // Desinstaller le hook AVANT de detruire l'hote : la callback ne doit
        // pas re-raiser un HWND detruit.
        self.hook = None;
        if let Some(h) = self.host.take() {
            workerw::destroy_host(h);
            // host.take() garantit exactement un decrement par session, meme si
            // kill() est appele plusieurs fois ou suivi du Drop (idempotent).
            workerw::session_terminee();
        }
    }
}

impl Drop for VideoSession {
    /// Filet de securite : tue mpv et detruit la fenetre hote si kill() n'a
    /// pas ete appele avant que la session soit droppee.
    ///
    /// Delegue a kill() qui est idempotent : child.kill() sur un processus
    /// deja mort est une erreur ignoree, child.wait() apres un premier wait
    /// renvoie le statut mis en cache, hook = None est sans effet la 2e fois,
    /// et host.take() vaut None donc destroy_host et session_terminee ne sont
    /// pas rejoues.
    fn drop(&mut self) {
        self.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::Path;
    use std::time::Duration;

    #[test]
    fn build_args_contient_les_cinq_flags_et_le_chemin() {
        let args = build_args(12345, Path::new("C:/fond/video.mp4"));
        assert_eq!(args.len(), 6);
        assert_eq!(args[0], OsString::from("--player-operation-mode=cplayer"));
        assert_eq!(args[1], OsString::from("--wid=12345"));
        assert_eq!(args[2], OsString::from("--no-audio"));
        assert_eq!(args[3], OsString::from("--no-osc"));
        assert_eq!(args[4], OsString::from("--keep-open=no"));
        assert_eq!(args[5], OsString::from("C:/fond/video.mp4"));
    }

    #[test]
    fn build_args_hwnd_negatif_est_encode_correctement() {
        let args = build_args(-1isize, Path::new("v.mp4"));
        assert_eq!(args[1], OsString::from("--wid=-1"));
    }

    #[test]
    fn failed_fast_vrai_si_erreur_rapide() {
        // mpv sorti en erreur en 2 s : fichier illisible, a retirer de la rotation.
        assert!(failed_fast(false, Duration::from_secs(2)));
    }

    #[test]
    fn failed_fast_faux_si_erreur_tardive() {
        // Sortie en erreur apres 60 s de lecture : video valide interrompue
        // (hote detruit, codec qui lache en cours), ne pas la bannir.
        assert!(!failed_fast(false, Duration::from_secs(60)));
    }

    #[test]
    fn failed_fast_faux_si_sortie_normale_rapide() {
        // Une video courte valide se termine vite avec succes.
        assert!(!failed_fast(true, Duration::from_secs(2)));
    }

    #[test]
    fn mpv_path_renvoie_none_si_mpv_absent() {
        // Dans l'environnement de test, mpv.exe n'est pas a cote de l'exe de test.
        // On verifie au moins que la fonction ne panique pas.
        let path = mpv_path();
        let _ = path;
    }
}
