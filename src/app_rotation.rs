//! Bloc de domaine rotation : pilotage temporel et transitions du cycle
//! (minuterie, bascule Demarrer/Arreter, pause selective plein ecran,
//! extinction Windows).
//!
//! Frontiere explicite avec les blocs et structures voisins :
//! - `state::State::amorce` (voir `src/state.rs`) reste dans l'etat persiste ;
//!   ce bloc ne porte que l'etat en memoire, jamais serialise, du pilotage du
//!   cycle ;
//! - le lot courant, la playlist et les resultats de scan (`playlist`,
//!   `current_batch`, `previous_batch`, `refresh_rx`, `refresh_generation`,
//!   `seen`, `unreadable`, `folder_images`, `folder_infos`,
//!   `folder_infos_dirty`) restent temporairement a plat sur `App`, en attente
//!   du futur domaine Media qui les regroupera ;
//! - `RotationState` ne porte que le pilotage temporel et les transitions du
//!   cycle : minuterie (`running`, `next_tick`, `interval_input`,
//!   `pause_reste`), bascule (`pending_bascule`, `pending_frames`,
//!   `bascule_inerte_jusqu_a`, `demarrage_apres_refresh`, `refresh_lance_a`,
//!   `wants_autoplay`), pause selective plein ecran (`ecran_plein_ecran`,
//!   `derniere_sonde_plein_ecran`) et extinction (`extinction`).

use crate::extinction;
use std::time::{Duration, Instant};

/// Duree pendant laquelle ◀◀ / ▶▶ restent marques oxyde apres un zap.
pub(crate) const TRANSPORT_ZAP_MARQUE: Duration = Duration::from_millis(400);

/// Etat en memoire du pilotage temporel et des transitions du cycle de
/// rotation, regroupe hors de la racine plate de `App`.
///
/// Ne derive pas `Default` : `next_tick` et `derniere_sonde_plein_ecran`
/// (`Instant`) et `extinction` (construit via `SignalExtinction::new`) n'ont
/// pas de valeur par defaut naturelle et sont poses explicitement par
/// `App::new`.
pub(crate) struct RotationState {
    /// Vrai quand la rotation est active (le minuteur tourne).
    pub(crate) running: bool,
    /// Horodatage du prochain tick de rotation.
    pub(crate) next_tick: Instant,
    /// Contenu du champ de saisie de l'intervalle (page Parametres), texte
    /// brut avant validation/parse.
    pub(crate) interval_input: String,
    /// Etat de pause du menu tray. `Some(d)` : en pause, il restait `d` avant
    /// le prochain fond au moment de la mise en pause (le minuteur en
    /// repartira pour cette meme duree a la reprise, pas pour un intervalle
    /// complet). `None` : pas en pause. `running` reste vrai pendant une
    /// pause (ce n'est pas un arret) : c'est ce champ, pas `running`, qui
    /// suspend le minuteur.
    pub(crate) pause_reste: Option<Duration>,
    /// Bascule NOIR (écran noir sans quitter). Distinct de `pause_reste` :
    /// la pause fige le média à l'écran, NOIR pose le fond noir et permet
    /// de reprendre le même lot.
    pub(crate) ecran_noir: bool,
    /// Flash visuel du carre suivant (`true`) / precedent (`false`) jusqu'a
    /// cet instant. Pose par `action_next` / `action_previous` (clic, tray,
    /// ACP). Jamais serialise.
    pub(crate) zap_visuel: Option<(bool, Instant)>,
    /// Bascule demandee par le bouton Demarrer/Arreter et pas encore
    /// executee.
    ///
    /// La pose des fonds (COM) et le lancement de mpv gelent le thread UI
    /// pendant environ deux secondes (mesure au journal). Executee dans la
    /// frame du clic, cette attente commencait AVANT que le bouton n'ait ete
    /// repeint : l'utilisateur ne voyait rien changer, croyait son clic perdu
    /// et recliquait, ce qui rebasculait l'etat. Le travail est donc repousse
    /// le temps qu'une frame portant le nouveau libelle soit presentee.
    pub(crate) pending_bascule: Option<bool>,
    /// Nombre de frames peintes depuis l'armement de `pending_bascule`.
    pub(crate) pending_frames: u8,
    /// Instant jusqu'auquel le bouton Demarrer/Arreter reste inerte apres une
    /// bascule. Couvre la remise en file par Windows des clics d'insistance
    /// emis pendant le gel : ils sont delivres a la frame suivante, une fois
    /// le travail fini, et rebasculeraient l'etat sans ce delai de grace.
    pub(crate) bascule_inerte_jusqu_a: Option<Instant>,
    /// Vrai quand la bascule Demarrer doit enchainer `apply_next` +
    /// `rearm_timer` des que le scan en cours aura livre son resultat
    /// (premier demarrage avec playlist vide, `executer_bascule` ne peut plus
    /// attendre le resultat synchroniquement).
    pub(crate) demarrage_apres_refresh: bool,
    /// Horodatage du lancement du scan de fond declenche par
    /// `executer_bascule`, pose uniquement quand ce lancement fait partie
    /// d'une bascule Demarrer. Sert uniquement a journaliser la duree
    /// d'attente reelle (`refresh asynchrone: attente=..ms`) a la reception
    /// du resultat dans `update`.
    pub(crate) refresh_lance_a: Option<Instant>,
    /// Vrai a l'init si `config.autoplay` est actif et que des dossiers sont
    /// configures : consomme au debut de la premiere frame de `update` pour
    /// demarrer la rotation (replique exactement l'action du bouton
    /// Demarrer).
    pub(crate) wants_autoplay: bool,
    /// Dernier resultat de la sonde de pause selective plein ecran (voir
    /// `sonde_plein_ecran::ecran_en_plein_ecran`) : indice de l'ecran couvert
    /// par une fenetre en plein ecran, ou `None` si aucun ecran ne l'est, ou
    /// si l'option `config.pause_plein_ecran` est desactivee.
    pub(crate) ecran_plein_ecran: Option<usize>,
    /// Horodatage de la derniere sonde de plein ecran, pour limiter sa
    /// cadence a `plein_ecran::CADENCE_SONDE` (machine de MAO : aucune
    /// activite inutile a chaque frame).
    pub(crate) derniere_sonde_plein_ecran: Instant,
    /// Signal partage avec le thread d'ecoute `WM_QUERYENDSESSION` (voir
    /// `extinction.rs`). L'option `config.fermer_avec_windows` y est
    /// refletee (`definir_option`) a la construction et a chaque changement
    /// dans les Parametres ; `app_update::update` consomme `est_demandee()`
    /// pour declencher `action_quitter` avant de signaler la fin du
    /// nettoyage.
    pub(crate) extinction: std::sync::Arc<extinction::SignalExtinction>,
}
