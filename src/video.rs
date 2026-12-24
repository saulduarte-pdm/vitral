//! Session mpv pour la lecture d'une video en fond d'ecran.
//!
//! mpv.exe est un executable portable place a cote de vitral.exe.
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
/// `pid` (PID du processus vitral) et `seq` (compteur monotone).
///
/// Format : `\\.\pipe\vitral-mpv-{pid}-{seq}`.
pub fn pipe_name(pid: u32, seq: u64) -> String {
    format!(r"\\.\pipe\vitral-mpv-{pid}-{seq}")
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

/// Renvoie la commande JSON IPC mpv de seek absolu, terminee par un saut de
/// ligne, prete a etre ecrite dans le named pipe.
///
/// `pos_secs` : position cible en secondes depuis le debut du fichier.
pub fn seek_absolute_command_json(pos_secs: u64) -> String {
    format!("{{\"command\":[\"seek\",{pos_secs},\"absolute\"]}}\n")
}

/// Renvoie la commande JSON IPC mpv qui met la propriete `pause` a vrai ou
/// faux, terminee par un saut de ligne, prete a etre ecrite dans le named
/// pipe.
///
/// `en_pause` : true pour mettre en pause, false pour reprendre la lecture.
pub fn pause_command_json(en_pause: bool) -> String {
    format!("{{\"command\":[\"set_property\",\"pause\",{en_pause}]}}\n")
}

/// Marge en secondes avant la fin de la video en-deca de laquelle un seek
/// relatif est borne a un seek absolu (voir `seek_target`).
const SEEK_END_MARGIN_SECS: u64 = 10;

/// Resultat du calcul de borne d'un seek : soit relatif (comportement non
/// borne actuel), soit absolu (borne a la fin de la video moins la marge).
#[derive(Debug, PartialEq)]
pub enum SeekCmd {
    Relative(i64),
    Absolute(u64),
}

/// Calcule la commande de seek a envoyer a mpv, en bornant le seek relatif
/// pres de la fin de la video pour eviter de provoquer une fin anticipee.
///
/// `elapsed_secs` : temps ecoule depuis le lancement de mpv (approximation de
/// la position de lecture, voir VideoSession::elapsed).
/// `jump_secs` : saut demande (positif = avancer).
/// `duration_secs` : duree connue du fichier, ou None si indisponible.
///
/// Si la duree est inconnue, ou si la position visee (elapsed + jump) ne
/// depasse pas duration - SEEK_END_MARGIN_SECS, le seek relatif non borne est
/// conserve. Sinon, un seek absolu a duration - SEEK_END_MARGIN_SECS est
/// renvoye.
///
/// Fonction pure testable independamment de VideoSession.
pub fn seek_target(elapsed_secs: u64, jump_secs: i64, duration_secs: Option<u64>) -> SeekCmd {
    let Some(duration_secs) = duration_secs else {
        return SeekCmd::Relative(jump_secs);
    };
    let pos_approx = elapsed_secs as i64;
    let borne = duration_secs as i64 - SEEK_END_MARGIN_SECS as i64;
    if pos_approx + jump_secs > borne {
        SeekCmd::Absolute(duration_secs.saturating_sub(SEEK_END_MARGIN_SECS))
    } else {
        SeekCmd::Relative(jump_secs)
    }
}

/// Position de lecture approximee : temps ecoule depuis le spawn de mpv
/// corrige du decalage cumule des seeks deja envoyes. Bornee a zero (un seek
/// arriere pourrait rendre la somme negative alors que mpv borne a 0).
///
/// Fonction pure testable independamment de VideoSession.
pub fn position_approx(elapsed_secs: u64, offset_secs: i64) -> u64 {
    (elapsed_secs as i64 + offset_secs).max(0) as u64
}

/// Indique si un saut relatif de `jump_secs` tient dans les bornes de la
/// video, c'est-a-dire ne serait PAS borne par `seek_target`. Sert a griser
/// les boutons +1/+10 min de l'UI quand le saut depasserait la fin.
///
/// Duree inconnue = saut permis (meme comportement best effort que le seek).
pub fn seek_possible(elapsed_secs: u64, jump_secs: i64, duration_secs: Option<u64>) -> bool {
    matches!(
        seek_target(elapsed_secs, jump_secs, duration_secs),
        SeekCmd::Relative(_)
    )
}

/// Indique si un recul (-1 m) a du sens a la position de lecture donnee.
///
/// Vrai si `position_secs > 0`. Sert a griser le bouton "-1 m" de l'UI quand
/// la lecture est (approximativement) au debut du fichier. mpv bornerait de
/// toute facon la position a 0 : ce grisage est purement informatif.
///
/// Fonction pure testable independamment de VideoSession.
pub fn recul_possible(position_secs: u64) -> bool {
    position_secs > 0
}

/// Calcule le nouveau decalage cumule apres un seek relatif, borne pour
/// suivre le clamp a zero applique par mpv sur la position de lecture.
///
/// `decalage` est le decalage cumule actuel, `saut` le seek relatif demande
/// (positif = avancer, negatif = reculer), `elapsed_secs` le temps ecoule
/// depuis le lancement de mpv.
///
/// mpv borne toujours la position de lecture a 0 : un seek arriere au-dela du
/// debut du fichier ne fait que ramener la lecture a 0, sans la rendre
/// negative. Sans ce clamp cote decalage, marteler "-1 m" en debut de lecture
/// rendrait le decalage cumule tres negatif alors que la position reelle
/// resterait a 0, faussant ensuite `position_approx` (et donc le grisage des
/// boutons) pour les sauts suivants.
///
/// Fonction pure testable independamment de VideoSession.
pub fn decalage_apres_seek(decalage: i64, saut: i64, elapsed_secs: u64) -> i64 {
    (decalage + saut).max(-(elapsed_secs as i64))
}

/// Calcule le temps ecoule depuis le spawn de mpv, diminue du temps passe en
/// pause : le cumul des pauses deja terminees, plus la pause en cours si elle
/// est active.
///
/// `brut` est `self.started.elapsed()` (temps ecoule brut, sans correction).
/// `cumul` est le total des pauses deja terminees. `depuis` est la duree
/// ecoulee depuis le debut de la pause en cours, ou None si aucune pause
/// n'est active.
///
/// mpv fige la lecture pendant une pause, mais le temps horloge de vitral
/// continue de courir : sans cette correction, une pause prolongee
/// declencherait a tort les watchdogs (is_overdue, is_fenetre_manquante) et
/// fausserait position_secs. `saturating_sub` evite tout panic si les
/// arrondis amenaient la pause totale a legerement depasser le brut.
///
/// Fonction pure testable independamment de VideoSession.
pub fn elapsed_hors_pause(brut: Duration, cumul: Duration, depuis: Option<Duration>) -> Duration {
    let pause_totale = cumul + depuis.unwrap_or(Duration::ZERO);
    brut.saturating_sub(pause_totale)
}

/// Calcule le nouveau cumul de pause et si la session est desormais en pause,
/// a partir de l'etat courant et de la demande utilisateur.
///
/// `cumul` est le cumul actuel des pauses terminees. `etait_en_pause` est
/// l'etat courant. `demande_pause` est l'etat demande. `duree_pause_en_cours`
/// est la duree ecoulee depuis le debut de la pause en cours (pertinente
/// uniquement si `etait_en_pause` est vrai et qu'on sort de pause).
///
/// Si l'etat demande est identique a l'etat courant (double pause, ou reprise
/// alors qu'on ne l'est pas), le cumul est inchange : la comptabilite reste
/// idempotente, marteler le bouton pause ne doit pas fausser le decompte.
/// Sinon, entrer en pause laisse le cumul inchange (la pause en cours n'est
/// comptee qu'a sa fin), et sortir de pause ajoute `duree_pause_en_cours` au
/// cumul.
///
/// Fonction pure testable independamment de VideoSession.
pub fn pause_transition(
    cumul: Duration,
    etait_en_pause: bool,
    demande_pause: bool,
    duree_pause_en_cours: Duration,
) -> (Duration, bool) {
    if etait_en_pause == demande_pause {
        (cumul, etait_en_pause)
    } else if demande_pause {
        (cumul, true)
    } else {
        (cumul + duree_pause_en_cours, false)
    }
}

/// Construit la liste d'arguments a passer a mpv.
///
/// Fonction pure separee pour permettre les tests unitaires sans fenetre reelle.
/// Arguments : `--no-config`, `--loop-file=no`, `--player-operation-mode=cplayer`,
/// `--wid=<hwnd_raw>`, `--no-audio`, `--no-osc`, `--keep-open=no`,
/// `--target-colorspace-hint=no`, `--input-ipc-server=<ipc_pipe>`,
/// puis le chemin de la video.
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
///
/// ATTENTION : ne jamais ajouter `--d3d11-flip=no`. Le modele BLT rend la video
/// invisible dans la fenetre enfant du WorkerW (mpv lit, time-pos avance, mais
/// rien ne s'affiche -- regression constatee le 2026-07-19). Le flip model est
/// donc obligatoire, meme s'il est soumis au throttling d'occlusion de DWM
/// (video figee sous des fenetres puis rattrapage accelere au focus).
///
/// `--target-colorspace-hint=no` : le defaut mpv (`auto`) demande a Windows de
/// renegocier le HDR de la sortie a chaque ouverture et fermeture du processus.
/// L'ecran flashe et le panneau HDR s'affiche, meme quand le HDR Windows est
/// deja laisse allume. On garde le flip D3D11, on cesse seulement cette
/// renegociation.
pub fn build_args(hwnd_raw: isize, ipc_pipe: &str, video: &Path) -> Vec<OsString> {
    vec![
        OsString::from("--no-config"),
        OsString::from("--loop-file=no"),
        OsString::from("--player-operation-mode=cplayer"),
        OsString::from(format!("--wid={hwnd_raw}")),
        OsString::from("--no-audio"),
        OsString::from("--no-osc"),
        OsString::from("--keep-open=no"),
        OsString::from("--target-colorspace-hint=no"),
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

/// Seuil en secondes au-dela duquel l'absence de fenetre enfant dans l'hote
/// signale que mpv est bloque avant d'avoir rendu quoi que ce soit.
///
/// mpv cree sa fenetre en moins d'une seconde en conditions normales ; 15 s
/// couvrent largement un demarrage lent (disque reseau) et restent
/// superieurs au seuil failed_fast (10 s) pour ne pas interferer avec la
/// detection d'erreur rapide.
const FENETRE_MANQUANTE_SECS: u64 = 15;

/// Indique si mpv est bloque sans avoir JAMAIS cree sa fenetre dans l'hote.
///
/// Vrai uniquement si l'hote n'a aucune fenetre enfant MAINTENANT
/// (`!a_enfant`) ET qu'aucune fenetre enfant n'a jamais ete vue au cours de
/// la session (`!enfant_deja_vu`) ET que `elapsed` depasse
/// `FENETRE_MANQUANTE_SECS`.
///
/// `enfant_deja_vu` desarme definitivement ce watchdog des qu'une fenetre a
/// ete observee une seule fois : sans lui, la destruction normale de la
/// fenetre enfant en fin de lecture (mpv quitte proprement) serait confondue
/// avec un mpv jamais demarre, et une video jouee jusqu'au bout serait a tort
/// marquee unreadable.
///
/// Fonction pure testable independamment de VideoSession.
pub fn fenetre_manquante(elapsed: Duration, a_enfant: bool, enfant_deja_vu: bool) -> bool {
    !a_enfant && !enfant_deja_vu && elapsed > Duration::from_secs(FENETRE_MANQUANTE_SECS)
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
    /// Decalage cumule (secondes) des seeks deja envoyes a mpv. La position de
    /// lecture approximee est elapsed + ce decalage : sans lui, marteler +1 min
    /// resterait permis puisque elapsed ignore les sauts deja effectues.
    seek_offset_secs: std::cell::Cell<i64>,
    /// Vrai des qu'une fenetre enfant a ete observee au moins une fois dans
    /// l'hote au cours de la session. Desarme definitivement le watchdog de
    /// fenetre (voir is_fenetre_manquante) : sa disparition ulterieure (fin de
    /// lecture normale, mpv tue en cours de route) ne doit plus etre confondue
    /// avec un mpv qui n'a jamais demarre.
    enfant_vu: std::cell::Cell<bool>,
    /// Cumul des pauses deja terminees (voir `elapsed_hors_pause`). N'inclut
    /// pas la pause en cours : elle n'est ajoutee qu'a sa fin (voir
    /// `pause_transition`).
    cumul_pause: std::cell::Cell<Duration>,
    /// Instant de debut de la pause en cours, ou None si la lecture n'est pas
    /// en pause. Sert a la fois a determiner l'etat (`en_pause`) et a calculer
    /// la duree de la pause en cours pour `elapsed`.
    debut_pause: std::cell::Cell<Option<Instant>>,
}

impl VideoSession {
    /// Lance mpv pour lire `video` dans la fenetre `host` sur l'ecran `screen`.
    ///
    /// `mpv` est le chemin vers mpv.exe (obtenu via `mpv_path()`).
    /// `duration_secs` est la duree du fichier en secondes entiere (propriete
    /// Shell System.Media.Duration), ou None si indisponible. Stockee pour le
    /// watchdog (is_overdue).
    /// `en_pause` : mpv demarre fige sur sa premiere image.
    /// Renvoie une erreur si le processus ne peut pas etre lance.
    ///
    /// Un named pipe unique est genere a chaque spawn (via `pipe_name`) et
    /// passe a mpv via `--input-ipc-server`. mpv cree le pipe au demarrage ;
    /// `seek` peut alors y ecrire des commandes JSON sans polling.
    pub fn spawn(
        mpv: &Path,
        video: &Path,
        host: HWND,
        screen: usize,
        duration_secs: Option<u64>,
        en_pause: bool,
    ) -> std::io::Result<Self> {
        // HWND.0 est *mut c_void dans windows 0.58 ; double cast pour obtenir isize.
        let hwnd_raw = host.0 as usize as isize;
        // Generer un nom de pipe unique pour cette session.
        let seq = SESSION_SEQ.fetch_add(1, Ordering::Relaxed);
        let ipc = pipe_name(std::process::id(), seq);
        let args = build_args(hwnd_raw, &ipc, video);
        let mut commande = std::process::Command::new(mpv);
        if en_pause {
            commande.arg("--pause=yes");
        }
        let child = commande.args(&args).spawn()?;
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
            seek_offset_secs: std::cell::Cell::new(0),
            enfant_vu: std::cell::Cell::new(false),
            cumul_pause: std::cell::Cell::new(Duration::ZERO),
            debut_pause: std::cell::Cell::new(en_pause.then(Instant::now)),
        })
    }

    /// Session sans mpv ni fenetre hote, pour les tests de selection d'ecran.
    /// Le processus attend une touche sur une entree jamais ecrite : il reste
    /// vivant jusqu'a `kill()` ou au Drop.
    #[cfg(test)]
    pub(crate) fn factice(path: &Path, screen: usize) -> Self {
        use std::process::Stdio;
        let child = std::process::Command::new("cmd")
            .args(["/c", "pause"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("cmd.exe disponible");
        Self {
            child,
            path: path.to_path_buf(),
            screen,
            host: None,
            hook: None,
            started: Instant::now(),
            ipc_pipe: String::new(),
            duration_secs: None,
            seek_offset_secs: std::cell::Cell::new(0),
            enfant_vu: std::cell::Cell::new(false),
            cumul_pause: std::cell::Cell::new(Duration::ZERO),
            debut_pause: std::cell::Cell::new(None),
        }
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

    /// Duree ecoulee depuis le lancement de mpv, diminuee du temps passe en
    /// pause (voir `elapsed_hors_pause`).
    ///
    /// Sans cette correction, une pause utilisateur prolongee ferait courir
    /// les watchdogs (is_overdue, is_fenetre_manquante) et faussait
    /// position_secs alors que mpv est fige.
    pub fn elapsed(&self) -> Duration {
        let brut = self.started.elapsed();
        let depuis = self.debut_pause.get().map(|i| i.elapsed());
        elapsed_hors_pause(brut, self.cumul_pause.get(), depuis)
    }

    /// Position de lecture approximee en secondes : temps ecoule depuis le
    /// spawn corrige du decalage cumule des seeks deja envoyes (voir
    /// `position_approx`). Sert au bornage des seeks et au grisage des
    /// boutons +1/+10 de l'UI.
    pub fn position_secs(&self) -> u64 {
        position_approx(self.elapsed().as_secs(), self.seek_offset_secs.get())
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

    /// Watchdog de fenetre : vrai si mpv n'a JAMAIS cree de fenetre enfant
    /// dans l'hote apres FENETRE_MANQUANTE_SECS.
    ///
    /// Si l'hote a deja ete detruit (host == None), la session est en fin de
    /// vie : on considere par prudence qu'il y a un enfant pour ne pas la
    /// tuer par ce chemin. Des qu'une fenetre enfant est observee, enfant_vu
    /// est arme et desarme definitivement ce watchdog pour le reste de la
    /// session (voir doc de `fenetre_manquante`) : sa disparition ulterieure
    /// (fin de lecture normale, mpv tue en cours de route) n'est plus prise
    /// pour un mpv jamais demarre. Deleguee a la fonction pure
    /// `fenetre_manquante` pour la testabilite.
    pub fn is_fenetre_manquante(&self) -> bool {
        let a_enfant = self.host.map(workerw::hote_a_enfant).unwrap_or(true);
        if a_enfant {
            self.enfant_vu.set(true);
        }
        fenetre_manquante(self.elapsed(), a_enfant, self.enfant_vu.get())
    }

    /// Envoie TerminateProcess a mpv sans attendre sa sortie.
    ///
    /// Permet de terminer plusieurs sessions en parallele : appeler
    /// `terminate()` sur chacune puis `kill()` sur chacune fait se recouvrir
    /// les arrets mpv, la ou des `kill()` en sequence attendent la sortie
    /// complete d'un mpv avant de terminer le suivant (ecrans repasses au
    /// fond statique l'un apres l'autre au lieu d'ensemble).
    pub fn terminate(&mut self) {
        let _ = self.child.kill();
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

    /// Envoie une commande de seek a mpv via le named pipe IPC.
    ///
    /// `jump_secs` est le saut demande (positif = avancer). Le saut est borne
    /// pres de la fin de la video via `seek_target`, a partir de la position
    /// approximee `position_secs` (elapsed + seeks deja envoyes). Le decalage
    /// cumule n'est mis a jour que si l'ecriture sur le pipe reussit.
    ///
    /// Best effort : toute erreur (pipe pas encore cree par mpv, mpv deja
    /// sorti, permissions) est silencieusement ignoree. Aucune lecture de
    /// reponse, aucun thread, aucun polling.
    pub fn seek(&self, jump_secs: i64) {
        let (cmd, nouveau_decalage) =
            match seek_target(self.position_secs(), jump_secs, self.duration_secs) {
                SeekCmd::Relative(s) => (
                    seek_command_json(s),
                    decalage_apres_seek(self.seek_offset_secs.get(), s, self.elapsed().as_secs()),
                ),
                SeekCmd::Absolute(p) => (
                    seek_absolute_command_json(p),
                    p as i64 - self.elapsed().as_secs() as i64,
                ),
            };
        if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(&self.ipc_pipe) {
            if f.write_all(cmd.as_bytes()).is_ok() {
                self.seek_offset_secs.set(nouveau_decalage);
            }
        }
    }

    /// Met mpv en pause ou reprend la lecture via le named pipe IPC.
    ///
    /// Best effort, exactement comme `seek` : toute erreur d'ecriture (pipe
    /// pas encore cree par mpv, mpv deja sorti, permissions) est
    /// silencieusement ignoree, aucune lecture de reponse, aucun thread,
    /// aucun polling.
    ///
    /// La comptabilite du temps de pause (voir `pause_transition`) est mise a
    /// jour meme si l'ecriture echoue : l'etat interne doit refleter ce que
    /// l'utilisateur a demande, sinon une pause ratee cote pipe mais reussie
    /// cote comptabilite desynchroniserait les watchdogs de la realite (ou
    /// inversement). L'appel est idempotent : demander une pause deja active,
    /// ou une reprise deja effective, ne fausse pas le cumul.
    pub fn set_pause(&self, en_pause: bool) {
        if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(&self.ipc_pipe) {
            let _ = f.write_all(pause_command_json(en_pause).as_bytes());
        }
        let debut_actuel = self.debut_pause.get();
        let etait_en_pause = debut_actuel.is_some();
        let duree_pause_en_cours = debut_actuel.map(|i| i.elapsed()).unwrap_or(Duration::ZERO);
        let (nouveau_cumul, maintenant_en_pause) = pause_transition(
            self.cumul_pause.get(),
            etait_en_pause,
            en_pause,
            duree_pause_en_cours,
        );
        self.cumul_pause.set(nouveau_cumul);
        self.debut_pause.set(if maintenant_en_pause {
            Some(debut_actuel.unwrap_or_else(Instant::now))
        } else {
            None
        });
    }

    /// Vrai si une pause est en cours.
    pub fn en_pause(&self) -> bool {
        self.debut_pause.get().is_some()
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
    fn build_args_contient_les_neuf_flags_et_le_chemin() {
        let pipe = r"\\.\pipe\vitral-mpv-1234-0";
        let args = build_args(12345, pipe, Path::new("C:/fond/video.mp4"));
        assert_eq!(args.len(), 10);
        assert_eq!(args[0], OsString::from("--no-config"));
        assert_eq!(args[1], OsString::from("--loop-file=no"));
        assert_eq!(args[2], OsString::from("--player-operation-mode=cplayer"));
        assert_eq!(args[3], OsString::from("--wid=12345"));
        assert_eq!(args[4], OsString::from("--no-audio"));
        assert_eq!(args[5], OsString::from("--no-osc"));
        assert_eq!(args[6], OsString::from("--keep-open=no"));
        assert_eq!(args[7], OsString::from("--target-colorspace-hint=no"));
        assert_eq!(
            args[8],
            OsString::from(format!("--input-ipc-server={pipe}"))
        );
        assert_eq!(args[9], OsString::from("C:/fond/video.mp4"));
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
    fn build_args_sans_d3d11_flip_no() {
        // Garde-fou : --d3d11-flip=no rend la video invisible dans la fenetre
        // enfant du WorkerW (regression 2026-07-19, mpv lisait en aveugle).
        // Le flip model D3D11 par defaut est obligatoire pour l'affichage.
        let args = build_args(0, r"\\.\pipe\test", Path::new("v.mp4"));
        assert!(
            !args.contains(&OsString::from("--d3d11-flip=no")),
            "--d3d11-flip=no interdit : video invisible derriere le WorkerW"
        );
    }

    #[test]
    fn build_args_ipc_server_presente_avant_chemin_video() {
        // Verifie que --input-ipc-server precede bien le chemin de la video.
        let pipe = r"\\.\pipe\vitral-mpv-999-7";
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
        assert_eq!(nom, r"\\.\pipe\vitral-mpv-1234-5");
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

    // --- Tests de la fonction pure fenetre_manquante (watchdog de fenetre) ---

    #[test]
    fn fenetre_manquante_false_si_enfant_present() {
        // Enfant present : jamais fenetre_manquante, peu importe le temps ecoule.
        assert!(!fenetre_manquante(Duration::from_secs(9999), true, false));
    }

    #[test]
    fn fenetre_manquante_false_si_elapsed_sous_le_seuil() {
        let elapsed = Duration::from_secs(FENETRE_MANQUANTE_SECS - 1);
        assert!(!fenetre_manquante(elapsed, false, false));
    }

    #[test]
    fn fenetre_manquante_false_si_elapsed_egal_au_seuil() {
        // Seuil strict (>) : elapsed == FENETRE_MANQUANTE_SECS renvoie false.
        let elapsed = Duration::from_secs(FENETRE_MANQUANTE_SECS);
        assert!(!fenetre_manquante(elapsed, false, false));
    }

    #[test]
    fn fenetre_manquante_true_si_elapsed_depasse_le_seuil() {
        let elapsed = Duration::from_secs(FENETRE_MANQUANTE_SECS + 1);
        assert!(fenetre_manquante(elapsed, false, false));
    }

    #[test]
    fn fenetre_manquante_false_si_enfant_deja_vu() {
        // Une fenetre a deja ete vue une fois (fin de lecture normale, mpv
        // qui detruit sa fenetre en sortant) : le watchdog ne doit plus se
        // declencher, meme largement au-dela du seuil et sans enfant present.
        let elapsed = Duration::from_secs(FENETRE_MANQUANTE_SECS * 10);
        assert!(!fenetre_manquante(elapsed, false, true));
    }

    #[test]
    fn fenetre_manquante_true_si_jamais_vue() {
        // Aucune fenetre jamais observee (mpv bloque avant tout rendu) et
        // seuil depasse : le watchdog doit se declencher.
        let elapsed = Duration::from_secs(FENETRE_MANQUANTE_SECS + 1);
        assert!(fenetre_manquante(elapsed, false, false));
    }

    // --- Tests de la fonction pure seek_target (borne de fin de video) ---

    #[test]
    fn seek_target_saut_loin_de_la_fin_reste_relatif() {
        // pos_approx + saut = 120, duration - 10 = 590 : 120 <= 590.
        assert_eq!(seek_target(60, 60, Some(600)), SeekCmd::Relative(60));
    }

    #[test]
    fn seek_target_saut_depassant_la_fin_devient_absolu() {
        // pos_approx + saut = 1140 > 590 : borne.
        assert_eq!(seek_target(540, 600, Some(600)), SeekCmd::Absolute(590));
    }

    #[test]
    fn seek_target_saut_arriere_reste_relatif_meme_pres_de_la_fin() {
        // Item "-1 min" du menu tray : la borne de fin ne doit jamais convertir
        // un recul en seek absolu, meme joue a un endroit ou un saut avant le
        // serait. Ici pos = 595 et duration - marge = 590 : +60 deviendrait
        // absolu, -60 vise 535 et reste relatif.
        assert_eq!(seek_target(595, -60, Some(600)), SeekCmd::Relative(-60));
    }

    #[test]
    fn seek_target_duree_inconnue_reste_relatif() {
        assert_eq!(seek_target(540, 600, None), SeekCmd::Relative(600));
    }

    #[test]
    fn seek_target_position_deja_au_dela_devient_absolu() {
        // pos_approx + saut = 655 > 590 : borne.
        assert_eq!(seek_target(595, 60, Some(600)), SeekCmd::Absolute(590));
    }

    #[test]
    fn seek_target_duree_dix_secondes_borne_a_zero() {
        // duration.saturating_sub(10) = 0.
        assert_eq!(seek_target(0, 60, Some(10)), SeekCmd::Absolute(0));
    }

    #[test]
    fn seek_target_saut_negatif_reste_relatif() {
        // pos_approx + saut = 240, 240 <= 590 : relatif.
        assert_eq!(seek_target(300, -60, Some(600)), SeekCmd::Relative(-60));
    }

    #[test]
    fn seek_absolute_command_json_format_exact() {
        let cmd = seek_absolute_command_json(590);
        assert_eq!(cmd, "{\"command\":[\"seek\",590,\"absolute\"]}\n");
    }

    // --- Tests de la fonction pure seek_possible (grisage des boutons) ---

    #[test]
    fn seek_possible_saut_dans_les_bornes() {
        // pos_approx + saut = 120 <= 590 : permis.
        assert!(seek_possible(60, 60, Some(600)));
    }

    #[test]
    fn seek_possible_saut_depassant_la_fin_refuse() {
        // pos_approx + saut = 1140 > 590 : le bouton doit se griser.
        assert!(!seek_possible(540, 600, Some(600)));
    }

    #[test]
    fn seek_possible_duree_inconnue_permis() {
        assert!(seek_possible(540, 600, None));
    }

    #[test]
    fn seek_possible_video_courte_refuse() {
        // Video de 3 min : +10 min toujours refuse, des le depart.
        assert!(!seek_possible(0, 600, Some(180)));
    }

    // --- Tests de la fonction pure position_approx (position corrigee des seeks) ---

    #[test]
    fn position_approx_cumule_les_seeks() {
        // 10 s ecoulees + 2 seeks de 60 s deja envoyes : position 130 s.
        // Sur une video de 3 min (180 s), un 3e +1 min doit etre refuse.
        assert_eq!(position_approx(10, 120), 130);
        assert!(!seek_possible(position_approx(10, 120), 60, Some(180)));
    }

    #[test]
    fn position_approx_bornee_a_zero() {
        assert_eq!(position_approx(5, -60), 0);
    }

    // --- Tests de la fonction pure recul_possible (grisage du bouton -1 m) ---

    #[test]
    fn recul_possible_faux_au_debut() {
        assert!(!recul_possible(0));
    }

    #[test]
    fn recul_possible_vrai_hors_debut() {
        assert!(recul_possible(1));
    }

    // --- Tests de la fonction pure decalage_apres_seek (clamp du decalage cumule) ---

    #[test]
    fn decalage_apres_seek_addition_simple() {
        // Loin de 0 : simple addition, pas de clamp.
        assert_eq!(decalage_apres_seek(-60, -60, 300), -120);
    }

    #[test]
    fn decalage_apres_seek_clampe_en_debut_de_lecture() {
        // elapsed = 30 s, decalage deja tres negatif (-25), un nouveau recul de
        // -60 s emmenerait le decalage brut a -85 (position -55, impossible
        // puisque mpv borne a 0) : le resultat doit etre clampe a -elapsed.
        assert_eq!(decalage_apres_seek(-25, -60, 30), -30);
    }

    #[test]
    fn decalage_apres_seek_saut_positif_non_affecte_par_le_clamp() {
        // Saut positif : jamais clampe, le resultat est l'addition brute.
        assert_eq!(decalage_apres_seek(-10, 600, 5), 590);
    }

    // --- Tests de la fonction pure pause_command_json ---

    #[test]
    fn pause_command_json_vrai() {
        let cmd = pause_command_json(true);
        assert_eq!(cmd, "{\"command\":[\"set_property\",\"pause\",true]}\n");
    }

    #[test]
    fn pause_command_json_faux() {
        let cmd = pause_command_json(false);
        assert_eq!(cmd, "{\"command\":[\"set_property\",\"pause\",false]}\n");
    }

    #[test]
    fn pause_command_json_se_termine_par_saut_de_ligne() {
        let cmd = pause_command_json(true);
        assert!(cmd.ends_with('\n'), "La commande doit se terminer par \\n");
    }

    // --- Tests de la fonction pure elapsed_hors_pause (compensation du temps de pause) ---

    #[test]
    fn elapsed_hors_pause_inchange_si_aucune_pause() {
        let brut = Duration::from_secs(100);
        assert_eq!(
            elapsed_hors_pause(brut, Duration::ZERO, None),
            Duration::from_secs(100)
        );
    }

    #[test]
    fn elapsed_hors_pause_diminue_du_cumul() {
        let brut = Duration::from_secs(100);
        let cumul = Duration::from_secs(30);
        assert_eq!(
            elapsed_hors_pause(brut, cumul, None),
            Duration::from_secs(70)
        );
    }

    #[test]
    fn elapsed_hors_pause_diminue_aussi_de_la_pause_en_cours() {
        let brut = Duration::from_secs(100);
        let cumul = Duration::from_secs(30);
        let depuis = Some(Duration::from_secs(20));
        assert_eq!(
            elapsed_hors_pause(brut, cumul, depuis),
            Duration::from_secs(50)
        );
    }

    #[test]
    fn elapsed_hors_pause_bornee_a_zero() {
        // cumul + pause en cours depassant le brut : pas de panic, borne a 0.
        let brut = Duration::from_secs(10);
        let cumul = Duration::from_secs(30);
        assert_eq!(elapsed_hors_pause(brut, cumul, None), Duration::ZERO);
    }

    // --- Tests de la fonction pure pause_transition (comptabilite des pauses) ---

    #[test]
    fn pause_transition_double_demande_de_pause_ne_double_pas_le_cumul() {
        // Deja en pause, on redemande la pause : cumul inchange, on reste en pause.
        let cumul = Duration::from_secs(5);
        let (nouveau_cumul, en_pause) =
            pause_transition(cumul, true, true, Duration::from_secs(999));
        assert_eq!(nouveau_cumul, cumul);
        assert!(en_pause);
    }

    #[test]
    fn pause_transition_reprise_sans_pause_en_cours_sans_effet() {
        // Pas en pause, on redemande la reprise : cumul inchange, toujours actif.
        let cumul = Duration::from_secs(5);
        let (nouveau_cumul, en_pause) =
            pause_transition(cumul, false, false, Duration::from_secs(999));
        assert_eq!(nouveau_cumul, cumul);
        assert!(!en_pause);
    }

    #[test]
    fn pause_transition_debut_de_pause_laisse_le_cumul_intact() {
        let cumul = Duration::from_secs(5);
        let (nouveau_cumul, en_pause) = pause_transition(cumul, false, true, Duration::ZERO);
        assert_eq!(nouveau_cumul, cumul);
        assert!(en_pause);
    }

    #[test]
    fn pause_transition_fin_de_pause_ajoute_la_duree_au_cumul() {
        let cumul = Duration::from_secs(5);
        let duree_pause = Duration::from_secs(42);
        let (nouveau_cumul, en_pause) = pause_transition(cumul, true, false, duree_pause);
        assert_eq!(nouveau_cumul, Duration::from_secs(47));
        assert!(!en_pause);
    }
}
