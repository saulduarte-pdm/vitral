//! Session mpv pour la lecture d'une video en fond d'ecran.
//!
//! mpv.exe est un executable portable place a cote de wallpaper-rotator.exe.
//! Aucun decodage video n'est effectue dans l'application : tout est delegue
//! a mpv qui dessine dans la fenetre hote creee par workerw::create_host.

use std::ffi::OsString;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;

use crate::workerw;

/// Compteur monotone de sessions : incremente a chaque spawn pour generer
/// des noms de pipe uniques meme si plusieurs sessions se succedent.
static SESSION_SEQ: AtomicU64 = AtomicU64::new(0);

/// Renvoie le nom du named pipe Windows pour la session mpv identifiee par
/// `pid` (PID du processus wallpaper-rotator) et `seq` (compteur monotone).
///
/// Format : `\\.\pipe\iwallpaper-mpv-{pid}-{seq}`.
pub fn pipe_name(pid: u32, seq: u64) -> String {
    format!(r"\\.\pipe\iwallpaper-mpv-{pid}-{seq}")
}

/// Renvoie la commande JSON IPC mpv de seek relatif, terminee par un saut de
/// ligne, prete a etre ecrite dans le named pipe.
///
/// `secs` : nombre de secondes (positif = avancer, negatif = reculer).
/// Seeker au-dela de la fin termine simplement la video (mpv quitte, la
/// rotation enchaine) -- comportement assume, aucun traitement special.
pub fn seek_command_json(secs: i64) -> String {
    format!("{{\"command\":[\"seek\",{secs},\"relative\"]}}\n")
}

/// Construit la liste d'arguments a passer a mpv.
///
/// Fonction pure separee pour permettre les tests unitaires sans fenetre reelle.
/// Arguments : `--no-config`, `--loop-file=no`, `--player-operation-mode=cplayer`,
/// `--wid=<hwnd_raw>`, `--no-audio`, `--no-osc`, `--keep-open=no`,
/// `--input-ipc-server=<ipc_pipe>`, puis le chemin de la video.
///
/// `--no-config` : isole l'application de toute configuration mpv utilisateur
/// (fichier mpv.conf, scripts Lua, etc.) qui pourrait activer une boucle ou
/// modifier le comportement de fin de lecture.
///
/// `--loop-file=no` : verrouille la sortie de mpv en fin de lecture du fichier.
/// Sans cet argument, une config utilisateur ou la valeur par defaut compilee
/// pourrait boucler indefiniment -- ce serait la cause principale du bug ou
/// le watchdog ne saurait jamais terminer la session. C'est aussi la condition
/// que le watchdog suppose : il attend que mpv sorte de lui-meme apres la duree
/// connue du fichier + marge, et le tue si ce n'est pas le cas.
///
/// `ipc_pipe` est le nom du named pipe Windows (voir `pipe_name`) que mpv cree
/// au demarrage pour recevoir des commandes JSON (seek, etc.).
///
/// Le mode cplayer est indispensable : mpv.exe demarre par defaut en pseudo-gui
/// (idle=yes force), et un fichier illisible le laisserait alors tourner idle
/// indefiniment sans jamais quitter -- finished_success resterait None et
/// l'ecran resterait reserve pour toujours. En cplayer, mpv quitte en fin de
/// lecture comme en cas d'erreur.
pub fn build_args(hwnd_raw: isize, ipc_pipe: &str, video: &Path) -> Vec<OsString> {
    vec![
        OsString::from("--no-config"),
        OsString::from("--loop-file=no"),
        OsString::from("--player-operation-mode=cplayer"),
        OsString::from(format!("--wid={hwnd_raw}")),
        OsString::from("--no-audio"),
        OsString::from("--no-osc"),
        OsString::from("--keep-open=no"),
        OsString::from(format!("--input-ipc-server={ipc_pipe}")),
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

/// Marge du watchdog en secondes au-dela de la duree connue du fichier.
///
/// Couvre : demarrage lent de mpv, latence disque reseau, arrondi de la
/// propriete Shell System.Media.Duration (exprimee en unites de 100 ns,
/// arrondie a la seconde pres). 30 s est suffisamment grand pour eviter les
/// faux positifs sur une video normale, suffisamment petit pour ne pas bloquer
/// l'ecran trop longtemps si mpv est reellement bloque.
const WATCHDOG_MARGIN_SECS: u64 = 30;

/// Indique si une session video depasse la duree connue du fichier + marge.
///
/// Renvoie `true` uniquement si la duree est connue ET que `elapsed` depasse
/// `duration_secs + WATCHDOG_MARGIN_SECS`. Si la duree est inconnue (None),
/// renvoie toujours `false` : tuer une video dont on ignore la longueur risque
/// d'interrompre une lecture valide, la securite prime sur la reactivite.
///
/// Fonction pure testable independamment de VideoSession.
pub fn overdue(elapsed: Duration, duration_secs: Option<u64>) -> bool {
    match duration_secs {
        None => false,
        Some(d) => elapsed > Duration::from_secs(d + WATCHDOG_MARGIN_SECS),
    }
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
    /// Nom du named pipe Windows cree par mpv pour l'IPC JSON.
    ipc_pipe: String,
    /// Duree du fichier en secondes (propriete Shell System.Media.Duration),
    /// ou None si la propriete est indisponible. Utilisee par le watchdog
    /// (is_overdue) pour detecter les sessions bloquees.
    duration_secs: Option<u64>,
}

impl VideoSession {
    /// Lance mpv pour lire `video` dans la fenetre `host` sur l'ecran `screen`.
    ///
    /// `mpv` est le chemin vers mpv.exe (obtenu via `mpv_path()`).
    /// `duration_secs` est la duree du fichier en secondes entiere (propriete
    /// Shell System.Media.Duration), ou None si indisponible. Stockee pour le
    /// watchdog (is_overdue).
    /// Renvoie une erreur si le processus ne peut pas etre lance.
    ///
    /// Un named pipe unique est genere a chaque spawn (via `pipe_name`) et
    /// passe a mpv via `--input-ipc-server`. mpv cree le pipe au demarrage ;
    /// `seek_relative` peut alors y ecrire des commandes JSON sans polling.
    pub fn spawn(
        mpv: &Path,
        video: &Path,
        host: HWND,
        screen: usize,
        duration_secs: Option<u64>,
    ) -> std::io::Result<Self> {
        // HWND.0 est *mut c_void dans windows 0.58 ; double cast pour obtenir isize.
        let hwnd_raw = host.0 as usize as isize;
        // Generer un nom de pipe unique pour cette session.
        let seq = SESSION_SEQ.fetch_add(1, Ordering::Relaxed);
        let ipc = pipe_name(std::process::id(), seq);
        let args = build_args(hwnd_raw, &ipc, video);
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
            ipc_pipe: ipc,
            duration_secs,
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

    /// Watchdog : vrai si mpv depasse la duree connue du fichier + marge.
    ///
    /// Quand vrai, l'appelant doit appeler kill() puis enchainer sur le fond
    /// suivant. Faux si la duree du fichier est inconnue (aucun risque de tuer
    /// une video valide dont on ignore la longueur). Deleguee a la fonction
    /// pure `overdue` pour la testabilite.
    pub fn is_overdue(&self) -> bool {
        overdue(self.elapsed(), self.duration_secs)
    }

    /// Duree connue du fichier en secondes (propriete Shell), ou None si indisponible.
    /// Exposee pour le journal de diagnostic (watchdog).
    pub fn duration_secs(&self) -> Option<u64> {
        self.duration_secs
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

    /// Envoie une commande de seek relatif a mpv via le named pipe IPC.
    ///
    /// Best effort : toute erreur (pipe pas encore cree par mpv, mpv deja
    /// sorti, permissions) est silencieusement ignoree. Aucune lecture de
    /// reponse, aucun thread, aucun polling.
    ///
    /// Seeker au-dela de la fin de la video termine simplement la video (mpv
    /// quitte proprement, la rotation enchaine sur le fond suivant) --
    /// comportement assume, aucun traitement special n'est necessaire.
    pub fn seek_relative(&self, secs: i64) {
        if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(&self.ipc_pipe) {
            let _ = f.write_all(seek_command_json(secs).as_bytes());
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
    fn build_args_contient_les_huit_flags_et_le_chemin() {
        let pipe = r"\\.\pipe\iwallpaper-mpv-1234-0";
        let args = build_args(12345, pipe, Path::new("C:/fond/video.mp4"));
        assert_eq!(args.len(), 9);
        assert_eq!(args[0], OsString::from("--no-config"));
        assert_eq!(args[1], OsString::from("--loop-file=no"));
        assert_eq!(args[2], OsString::from("--player-operation-mode=cplayer"));
        assert_eq!(args[3], OsString::from("--wid=12345"));
        assert_eq!(args[4], OsString::from("--no-audio"));
        assert_eq!(args[5], OsString::from("--no-osc"));
        assert_eq!(args[6], OsString::from("--keep-open=no"));
        assert_eq!(
            args[7],
            OsString::from(format!("--input-ipc-server={pipe}"))
        );
        assert_eq!(args[8], OsString::from("C:/fond/video.mp4"));
    }

    #[test]
    fn build_args_no_config_en_premiere_position() {
        // --no-config doit etre le premier argument pour isoler mpv de toute
        // configuration utilisateur avant que les autres options soient parsees.
        let args = build_args(0, r"\\.\pipe\test", Path::new("v.mp4"));
        assert_eq!(
            args[0],
            OsString::from("--no-config"),
            "--no-config doit etre en position 0"
        );
    }

    #[test]
    fn build_args_loop_file_no_en_deuxieme_position() {
        // --loop-file=no doit suivre immediatement --no-config : condition
        // requise par le watchdog (mpv doit sortir en fin de fichier).
        let args = build_args(0, r"\\.\pipe\test", Path::new("v.mp4"));
        assert_eq!(
            args[1],
            OsString::from("--loop-file=no"),
            "--loop-file=no doit etre en position 1"
        );
    }

    #[test]
    fn build_args_ipc_server_presente_avant_chemin_video() {
        // Verifie que --input-ipc-server precede bien le chemin de la video.
        let pipe = r"\\.\pipe\iwallpaper-mpv-999-7";
        let args = build_args(0, pipe, Path::new("video.mp4"));
        let ipc_idx = args
            .iter()
            .position(|a| a.to_string_lossy().starts_with("--input-ipc-server="))
            .expect("--input-ipc-server absent");
        let video_idx = args.len() - 1;
        assert!(ipc_idx < video_idx, "ipc doit preceder le chemin video");
    }

    #[test]
    fn build_args_hwnd_negatif_est_encode_correctement() {
        let args = build_args(-1isize, r"\\.\pipe\test", Path::new("v.mp4"));
        // --no-config et --loop-file=no decalent les indices de 2.
        assert_eq!(args[3], OsString::from("--wid=-1"));
    }

    #[test]
    fn pipe_name_format_exact() {
        let nom = pipe_name(1234, 5);
        assert_eq!(nom, r"\\.\pipe\iwallpaper-mpv-1234-5");
    }

    #[test]
    fn pipe_name_prefixe_correct() {
        let nom = pipe_name(0, 0);
        assert!(
            nom.starts_with(r"\\.\pipe\"),
            "Le pipe doit commencer par \\\\.\\pipe\\"
        );
    }

    #[test]
    fn seek_command_json_soixante_secondes() {
        let cmd = seek_command_json(60);
        assert_eq!(cmd, "{\"command\":[\"seek\",60,\"relative\"]}\n");
    }

    #[test]
    fn seek_command_json_valeur_negative() {
        let cmd = seek_command_json(-600);
        assert_eq!(cmd, "{\"command\":[\"seek\",-600,\"relative\"]}\n");
    }

    #[test]
    fn seek_command_json_se_termine_par_saut_de_ligne() {
        let cmd = seek_command_json(1);
        assert!(cmd.ends_with('\n'), "La commande doit se terminer par \\n");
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

    // --- Tests de la fonction pure overdue (watchdog) ---

    #[test]
    fn overdue_false_si_duree_inconnue() {
        // Duree None : jamais overdue, peu importe le temps ecoule.
        assert!(!overdue(Duration::from_secs(9999), None));
    }

    #[test]
    fn overdue_false_si_elapsed_sous_duree_plus_marge() {
        // elapsed = duree - 1 s : largement sous le seuil.
        let duree = 60u64;
        let elapsed = Duration::from_secs(duree - 1);
        assert!(!overdue(elapsed, Some(duree)));
    }

    #[test]
    fn overdue_false_si_elapsed_egal_duree_plus_marge() {
        // elapsed = duree + WATCHDOG_MARGIN_SECS exactement : le seuil est
        // strict (>), donc ce cas renvoie false.
        let duree = 60u64;
        let elapsed = Duration::from_secs(duree + WATCHDOG_MARGIN_SECS);
        assert!(!overdue(elapsed, Some(duree)));
    }

    #[test]
    fn overdue_true_si_elapsed_depasse_duree_plus_marge() {
        // elapsed = duree + WATCHDOG_MARGIN_SECS + 1 s : seuil depasse.
        let duree = 60u64;
        let elapsed = Duration::from_secs(duree + WATCHDOG_MARGIN_SECS + 1);
        assert!(overdue(elapsed, Some(duree)));
    }
}
