//! Bloc de domaine media : contenu a faire tourner (playlist, lots),
//! sessions video actives, caches de scan (vues/illisibles/dossiers),
//! integrite mpv, et le handle COM d'ancrage bureau.

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;
use windows::Win32::UI::Shell::IDesktopWallpaper;

use crate::folders::FolderInfo;
use crate::scanner::Playlist;
use crate::{mpv_integrite, refresh, video};

/// Etat en memoire du domaine media, regroupe hors de la racine plate de
/// `App`.
///
/// Ne derive pas `Default` : `dw` (handle COM) n'a pas de valeur par
/// defaut sensee et est pose explicitement par `App::new` (issu de
/// `wallpaper::create_desktop_wallpaper`).
pub(crate) struct MediaState {
    pub(crate) dw: IDesktopWallpaper,
    pub(crate) monitor_count: u32,
    /// Derniere liste d'ecrans actifs (connectes ET non exclus) calculee par
    /// `App::rafraichir_ecrans_actifs`. Le panneau du bas la consulte a chaque
    /// frame : sans ce cache, chaque frame declenchait un balayage COM complet
    /// du shell (deux appels par ecran) sur le fil de rendu.
    pub(crate) ecrans_actifs: Vec<usize>,
    /// Instant du dernier calcul de `ecrans_actifs` (None = jamais calcule).
    pub(crate) ecrans_actifs_maj: Option<Instant>,
    /// Cle du dernier calcul : (nombre de moniteurs connus du shell, ecrans
    /// exclus par l'utilisateur). Tout changement force un recalcul immediat
    /// sans attendre l'expiration du cache.
    pub(crate) ecrans_actifs_cle: Option<(u32, Vec<usize>)>,
    pub(crate) playlist: Option<Playlist>,
    /// Ensemble en memoire des images vues, pour des tests d'appartenance O(1).
    pub(crate) seen: HashSet<PathBuf>,
    /// Ensemble en memoire des images que le shell n'a pas su appliquer (illisibles).
    /// Exclues du compteur et de la rotation jusqu'a une reinitialisation complete.
    pub(crate) unreadable: HashSet<PathBuf>,
    /// Images non bannies scannees par dossier (parallele a config.folders),
    /// rempli au refresh ; sert au compteur vues/total sans relecture disque.
    pub(crate) folder_images: Vec<Vec<PathBuf>>,
    /// Cache des infos par dossier (vues/total) calcule une seule fois par frame
    /// quand folder_infos_dirty est vrai. Evite le double recomptage par frame.
    pub(crate) folder_infos: Vec<FolderInfo>,
    /// Vrai quand le cache folder_infos doit etre recalcule (mutation de seen
    /// ou de folder_images depuis le dernier calcul).
    pub(crate) folder_infos_dirty: bool,
    /// Lot actuellement affiché (un chemin par moniteur).
    pub(crate) current_batch: Vec<PathBuf>,
    /// Lot précédemment affiché.
    pub(crate) previous_batch: Vec<PathBuf>,
    /// Canal de reception du resultat de refresh en cours (lot 2, docs/specs/
    /// 2026-08-15-latence-demarrage-thread-ui.md) : `None` quand aucun scan
    /// n'est en vol. Vide en `try_recv()` a chaque frame par `update`.
    pub(crate) refresh_rx: Option<std::sync::mpsc::Receiver<(u64, refresh::ResultatRefresh)>>,
    /// Numero de generation incremente a chaque appel de `refresh()`. Permet
    /// de reconnaitre un resultat perime (scan superseede par un plus recent)
    /// via `refresh::resultat_utilisable`.
    pub(crate) refresh_generation: u64,
    /// Sessions video actives (au plus une par ecran ; vide si aucune video ne tourne).
    pub(crate) videos: Vec<video::VideoSession>,
    /// Resultat partage de la verification d'integrite de mpv.exe (voir
    /// `mpv_integrite`). Le hachage SHA256 de mpv.exe (~40 Mo) coute 100 a
    /// 200 ms : contrainte de sobriete (cible MAO), il est donc calcule une
    /// seule fois par execution, dans un thread de fond declenche au premier
    /// lancement video (`app_media::apply_media_on`), jamais sur le chemin
    /// chaud ni a chaque frame. `None` tant qu'aucune video n'a encore ete
    /// lancee. La page Parametres consulte ce champ sans jamais declencher
    /// le calcul elle-meme.
    pub(crate) integrite_mpv: mpv_integrite::ResultatPartage,
    /// Vrai des que le thread de verification d'integrite de mpv.exe a ete
    /// lance : garde-fou pour n'en lancer qu'un seul par execution, meme si
    /// plusieurs videos demarrent successivement (un ecran, puis un autre).
    pub(crate) integrite_mpv_lancee: bool,
    /// Vrai des que le resultat d'integrite a ete porte au JOURNAL (P2-2).
    /// Le calcul finit dans un thread de fond : la ligne ne peut donc pas
    /// etre ecrite au lancement, elle l'est au premier tick qui voit le
    /// resultat disponible. Ce drapeau evite de la reecrire ensuite.
    pub(crate) integrite_mpv_journalisee: bool,
    /// Vrai quand `mpv.exe` est introuvable a cote de l'executable, constate
    /// a la derniere tentative de lancement video. Etat de SESSION, jamais
    /// persiste (`state.json` n'en garde pas trace) : ecrit dans les deux
    /// sens a chaque appel de `apply_media_on` sur la branche video, pour
    /// que le fichier remis en place soit reconnu des le lot suivant sans
    /// redemarrer l'application. Lu par l'onglet Parametres -> Avance (bande
    /// VIDEO) pour ne pas afficher un etat d'integrite perime alors qu'aucune
    /// video n'a pu etre lancee.
    pub(crate) mpv_absent: bool,
    /// Voies de l'interface Moderne : derniere tentative de pose par ecran et
    /// choix en attente (voir `app_media::voies`). Memoire seule.
    pub(crate) voies: crate::app_media::VoiesState,
}
