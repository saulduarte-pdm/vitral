//! Vitral — rotation discrète de fonds d'écran multiécran.
//!
//! Conçu pour une machine de MAO : aucune boucle CPU active pendant l'attente
//! (egui dort via `request_repaint_after`), aucune activité disque entre deux
//! ticks, aucune image chargée en RAM (décodage délégué au shell Windows).

#![windows_subsystem = "windows"] // pas de console au lancement

/// Nom affiche du produit (titre de fenetre, en-tete tray, titres de dialogues).
/// Nom propre : jamais traduit, jamais compose par template, d'ou une constante
/// unique plutot que des litteraux disperses.
pub(crate) const APP_NAME: &str = "Vitral";

mod amorce;
mod app_media;
mod app_update;
mod config;
mod diag;
mod ds;
mod extinction;
mod favoris;
mod folders;
mod historique;
mod hotkeys;
mod i18n;
mod instance;
mod mpv_integrite;
mod paths;
mod plein_ecran;
mod profil;
mod refresh;
mod rotation;
mod scanner;
mod shellops;
mod sonde_plein_ecran;
mod startup;
mod state;
mod tray;
mod ui;
mod ui_bas;
mod ui_central;
mod ui_parametres;
mod video;
mod wallpaper;
mod window;
mod workerw;

use config::{Config, ThemeMode};
use scanner::Playlist;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::IDesktopWallpaper;

use crate::ds::*;
use crate::folders::FolderInfo;
use crate::i18n::{tr, TrKey};

use paths::{config_path, state_path};
use rotation::{rotation_status, RotationStatus};
use window::OFFSCREEN_POS;

/// Quel lot le panneau de revue affiche.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReviewKind {
    Current,
    Previous,
}

/// État de l'application maintenu par egui entre les frames.
struct App {
    config: Config,
    config_path: PathBuf,
    dw: IDesktopWallpaper,
    monitor_count: u32,
    playlist: Option<Playlist>,
    /// Historique persiste des images deja affichees.
    state: state::State,
    /// Chemin du fichier d'etat (a cote de l'executable).
    state_path: PathBuf,
    /// Ensemble en memoire des images vues, pour des tests d'appartenance O(1).
    seen: HashSet<PathBuf>,
    /// Ensemble en memoire des images que le shell n'a pas su appliquer (illisibles).
    /// Exclues du compteur et de la rotation jusqu'a une reinitialisation complete.
    unreadable: HashSet<PathBuf>,
    /// Images non bannies scannees par dossier (parallele a config.folders),
    /// rempli au refresh ; sert au compteur vues/total sans relecture disque.
    folder_images: Vec<Vec<PathBuf>>,
    /// Cache des infos par dossier (vues/total) calcule une seule fois par frame
    /// quand folder_infos_dirty est vrai. Evite le double recomptage par frame.
    folder_infos: Vec<FolderInfo>,
    /// Vrai quand le cache folder_infos doit etre recalcule (mutation de seen
    /// ou de folder_images depuis le dernier calcul).
    folder_infos_dirty: bool,
    running: bool,
    next_tick: Instant,
    status: String,
    interval_input: String,
    launch_at_startup: bool,
    /// Lot actuellement affiché (un chemin par moniteur).
    current_batch: Vec<PathBuf>,
    /// Lot précédemment affiché.
    previous_batch: Vec<PathBuf>,
    /// Historique par ecran des derniers medias affiches, du plus recent au
    /// plus ancien, borne a `app_media::HISTORIQUE_MAX` entrees. Propre a la
    /// source active courante (profil reel ou Favoris) : charge depuis
    /// `state.historiques` a l'ouverture et a chaque bascule de source
    /// (`App::changer_source_historique`), sauve dans `state.historiques` par
    /// `persist_state` (voir `src/historique.rs`). Redimensionne aux memes
    /// endroits que `previous_batch` (voir `App::enregistrer_precedent`).
    historique: Vec<Vec<PathBuf>>,
    /// Vrai quand `historique` a change depuis la derniere `persist_state`
    /// (pose par `App::enregistrer_precedent` quand elle pousse reellement
    /// une entree). `apply_batch_on` s'en sert pour declencher `persist_state`
    /// meme quand ni `seen` ni `unreadable` n'ont change (recyclage d'une
    /// image deja vue, repose depuis le sous-menu tray). Remis a faux par
    /// `persist_state` elle-meme : pas de nouveau point d'ecriture disque,
    /// seulement un drapeau qui elargit une condition existante.
    historique_dirty: bool,
    /// Lot affiché par le panneau de revue, le cas échéant.
    review: Option<ReviewKind>,
    /// Dimensions des ecrans au moment de l'ouverture de la revue (calcule une seule
    /// fois via COM a l'ouverture, reutilise a chaque frame pendant que la revue est ouverte).
    review_dims: Vec<String>,
    /// Largeur interieure de fenetre necessaire pour afficher la ligne la plus
    /// longue de la revue sans elision (mesuree pendant le rendu, voir ui.rs).
    /// Sert au dimensionnement automatique revue ouverte (closure `largeur`),
    /// bornee entre la largeur du mode et REVIEW_W. None avant le premier rendu.
    review_needed_w: Option<f32>,
    /// Cache des durees des videos affichees dans la revue, par chemin.
    /// Rempli a la demande (un seul appel COM par fichier, jamais par frame) :
    /// le lot courant peut changer pendant que la revue est ouverte (rotation,
    /// Fond suivant), un instantane indexe par position serait perime.
    /// Chaine vide si la propriete est indisponible. Vide a la fermeture.
    review_durations: std::collections::HashMap<PathBuf, String>,
    /// Gestionnaire de raccourcis globaux (None si init échoue).
    hotkeys: Option<hotkeys::HotkeyManager>,
    /// Actions dont l'enregistrement a échoué (conflit ou combo invalide).
    hotkey_conflicts: Vec<hotkeys::HotkeyAction>,
    /// Vrai une fois le handler GlobalHotKeyEvent installé (OnceCell).
    hotkey_handler_set: bool,
    /// Action en cours de capture (attend la prochaine touche pressée).
    capturing: Option<hotkeys::HotkeyAction>,
    /// Modificateurs sélectionnés dans l'UI de capture.
    capture_ctrl: bool,
    capture_alt: bool,
    capture_shift: bool,
    /// Touche Windows / Super (non remontée par egui, gérée via case à cocher).
    capture_win: bool,
    /// Filtre textuel de la liste des dossiers (non persiste).
    filter_input: String,
    /// Confirmation en attente pour "Tout retirer" (les dossiers).
    confirm_remove_all: bool,
    /// Panneau tri+filtre visible (bascule par le bouton Filtrer, non persiste).
    show_filter: bool,
    /// Page Parametres affichee a la place des panneaux habituels (non persiste,
    /// toujours false a l'ouverture de l'application).
    show_settings: bool,
    /// Vrai a l'init si `config.autoplay` est actif et que des dossiers sont
    /// configures : consomme au debut de la premiere frame de `update` pour
    /// demarrer la rotation (replique exactement l'action du bouton Demarrer).
    wants_autoplay: bool,
    /// Bascule demandee par le bouton Demarrer/Arreter et pas encore executee.
    ///
    /// La pose des fonds (COM) et le lancement de mpv gelent le thread UI
    /// pendant environ deux secondes (mesure au journal). Executee dans la
    /// frame du clic, cette attente commencait AVANT que le bouton n'ait ete
    /// repeint : l'utilisateur ne voyait rien changer, croyait son clic perdu
    /// et recliquait, ce qui rebasculait l'etat. Le travail est donc repousse
    /// le temps qu'une frame portant le nouveau libelle soit presentee.
    pending_bascule: Option<bool>,
    /// Nombre de frames peintes depuis l'armement de `pending_bascule`.
    pending_frames: u8,
    /// Instant jusqu'auquel le bouton Demarrer/Arreter reste inerte apres une
    /// bascule. Couvre la remise en file par Windows des clics d'insistance
    /// emis pendant le gel : ils sont delivres a la frame suivante, une fois
    /// le travail fini, et rebasculeraient l'etat sans ce delai de grace.
    bascule_inerte_jusqu_a: Option<Instant>,
    /// Icone de zone de notification (None si creation echoue).
    tray: Option<tray::Tray>,
    /// Vrai quand l'utilisateur a demande a quitter (autorise la fermeture).
    quitting: bool,
    /// Vrai quand la fenetre est "masquee" (deplacee hors ecran). eframe ne tourne
    /// pas la boucle d'une fenetre reellement cachee (Visible(false)) : on garde
    /// donc la fenetre visible mais hors ecran pour que rotation et menu tray
    /// continuent de fonctionner en arriere-plan.
    hidden: bool,
    wants_tray_anchor: bool,
    /// Frames passees a attendre que l'ancrage tray soit effectivement
    /// observe (voir `ancrage_atteint`). Garde-fou : au-dela de
    /// TRAY_ANCHOR_MAX_FRAMES, on rend la main meme si l'OS n'a pas applique
    /// la position demandee.
    tray_anchor_frames: u8,
    /// Vrai apres un auto-resize : une fois la taille stabilisee, replace la
    /// fenetre dans la zone de travail (une section depliee en mode compact
    /// agrandit la fenetre vers le bas, qui sortirait sinon sous la barre des
    /// taches).
    wants_clamp: bool,
    /// Coin bas-droit (outer, points logiques) memorise au debut d'un
    /// auto-resize, restitue une fois la taille stabilisee : la fenetre
    /// grandit et retrecit par le haut et par la gauche, son coin bas-droit
    /// restant pose au meme endroit (au-dessus de la barre des taches, cote
    /// tray).
    clamp_anchor_br: Option<egui::Pos2>,
    last_auto_size: Option<egui::Vec2>,
    bottom_used_h: f32,
    central_used_h: f32,
    /// Garde mono-instance : conserve les handles vivants et reveille la fenetre
    /// quand une seconde instance est lancee.
    instance: instance::Primary,
    /// Sessions video actives (au plus une par ecran ; vide si aucune video ne tourne).
    videos: Vec<video::VideoSession>,
    /// Dernier etat envoye au tray (running, next_tick, en_pause). Evite les
    /// appels set_icon/set_tooltip a chaque frame quand rien n'a change.
    tray_state_envoye: Option<(bool, Instant, bool)>,
    /// Derniers ecrans actifs envoyes au tray pour les items de seek. Evite de
    /// reconstruire le menu a chaque frame quand rien n'a change.
    tray_ecrans_envoyes: Option<Vec<usize>>,
    /// Textures bitmap stitch (icone appli + icones +1/+10 min). None avant le premier
    /// rendu (egui::Context requis pour creer les textures).
    stitch_tex: Option<ui::StitchTextures>,
    /// Langue effective de l'interface : config.language si deja choisie,
    /// sinon locale systeme detectee au demarrage. Source unique pour l'UI et
    /// le tray, mise a jour par le selecteur de langue.
    lang: i18n::Lang,
    /// Derniere langue envoyee au tray (via `Tray::set_lang`). Meme cache que
    /// `tray_ecrans_envoyes` : evite de reconstruire le menu tray a chaque
    /// frame quand la langue n'a pas change.
    tray_lang_envoyee: Option<i18n::Lang>,
    /// Derniers etats de bannissement envoyes au tray (ecran, nom tronque non
    /// applique ici -- nom brut, etat banni) pour les items "Bannir/Debannir".
    /// Meme motif que `tray_ecrans_envoyes` : evite tout appel au menu natif
    /// quand rien n'a change (le fond courant d'un ecran peut rester
    /// identique pendant plusieurs frames entre deux rotations).
    tray_ban_envoye: Option<Vec<(usize, String, bool)>>,
    /// Derniers etats d'historique envoyes au tray (ecran, medias du plus
    /// recent au plus ancien, chacun avec son etat de favori et de
    /// bannissement) pour les sous-menus "Fond precedent" etendus. Meme
    /// motif que `tray_ban_envoye` : evite tout appel au menu natif quand
    /// rien n'a change -- y compris quand seul l'etat favori/banni d'un
    /// media a change, sans quoi le sous-menu d'actions garderait un libelle
    /// perime ("Ajouter aux favoris" apres un ajout). Invalide au changement
    /// de langue comme `tray_ban_envoye`, sinon le libelle du sous-menu
    /// resterait dans l'ancienne langue.
    tray_hist_envoye: Option<Vec<(usize, Vec<tray::MediaHistorique>)>>,
    /// Dernier etat du sous-menu Profils envoye au tray (libelle, est_actif)
    /// pour chaque profil, dans l'ordre de `config.profils` (sous-lot 3b).
    /// Meme motif que `tray_hist_envoye` : evite tout appel au menu natif
    /// quand rien n'a change. Invalide au changement de langue comme
    /// `tray_hist_envoye` (le libelle du profil par defaut est traduit), et
    /// aussi de facon inconditionnelle apres un clic sur `TrayAction::Profil`
    /// (voir `app_update.rs`) : un `CheckMenuItem` de muda coche/decoche sa
    /// propre case au clic sans le dire a l'appli, donc cliquer sur le
    /// profil deja actif ne changerait pas notre etat et laisserait l'item
    /// decoche sans cette invalidation forcee.
    tray_profils_envoye: Option<Vec<tray::SpecProfil>>,
    /// Derniers etats de favori envoyes au tray (un `EtatFavoriEcran` par
    /// ecran actif) pour les items "Ajouter/Retirer des favoris", compares
    /// par valeur. Invalide au changement de langue comme
    /// `tray_ban_envoye`/`tray_hist_envoye` (les suffixes sont traduits).
    tray_favoris_envoye: Option<Vec<tray::EtatFavoriEcran>>,
    /// Resultat partage de la verification d'integrite de mpv.exe (voir
    /// `mpv_integrite`). Le hachage SHA256 de mpv.exe (~40 Mo) coute 100 a
    /// 200 ms : contrainte de sobriete (cible MAO), il est donc calcule une
    /// seule fois par execution, dans un thread de fond declenche au premier
    /// lancement video (`app_media::apply_media_on`), jamais sur le chemin
    /// chaud ni a chaque frame. `None` tant qu'aucune video n'a encore ete
    /// lancee. La page Parametres consulte ce champ sans jamais declencher
    /// le calcul elle-meme.
    integrite_mpv: mpv_integrite::ResultatPartage,
    /// Vrai des que le thread de verification d'integrite de mpv.exe a ete
    /// lance : garde-fou pour n'en lancer qu'un seul par execution, meme si
    /// plusieurs videos demarrent successivement (un ecran, puis un autre).
    integrite_mpv_lancee: bool,
    /// HWND Win32 de la fenetre principale, resolu une seule fois a partir du
    /// `raw_window_handle` fourni par eframe (voir `update`). Stocke en isize
    /// (meme convention que `hwnd_raw` dans video.rs/workerw.rs) pour rester
    /// Send-neutre. None tant que non resolu, ou si le backend ne fournit pas
    /// un handle Win32 (degrade silencieusement : voir `appliquer_ex_style_masquage`).
    hwnd: Option<isize>,
    /// Canal de reception du resultat de refresh en cours (lot 2, docs/specs/
    /// 2026-08-15-latence-demarrage-thread-ui.md) : `None` quand aucun scan
    /// n'est en vol. Vide en `try_recv()` a chaque frame par `update`.
    refresh_rx: Option<std::sync::mpsc::Receiver<(u64, refresh::ResultatRefresh)>>,
    /// Numero de generation incremente a chaque appel de `refresh()`. Permet
    /// de reconnaitre un resultat perime (scan superseede par un plus recent)
    /// via `refresh::resultat_utilisable`.
    refresh_generation: u64,
    /// Vrai quand la bascule Demarrer doit enchainer `apply_next` +
    /// `rearm_timer` des que le scan en cours aura livre son resultat (premier
    /// demarrage avec playlist vide, `executer_bascule` ne peut plus attendre
    /// le resultat synchroniquement).
    demarrage_apres_refresh: bool,
    /// Horodatage du lancement du scan de fond declenche par `executer_bascule`,
    /// pose uniquement quand ce lancement fait partie d'une bascule Demarrer.
    /// Sert uniquement a journaliser la duree d'attente reelle (`refresh
    /// asynchrone: attente=..ms`) a la reception du resultat dans `update` ;
    /// champ hors de la liste imposee par le lot 2, ajoute par necessite (le
    /// point de mesure et le point de reception sont dans des frames
    /// differentes, un Instant local ne survivrait pas).
    refresh_lance_a: Option<Instant>,
    /// Etat de pause du menu tray. `Some(d)` : en pause, il restait `d` avant
    /// le prochain fond au moment de la mise en pause (le minuteur en repartira
    /// pour cette meme duree a la reprise, pas pour un intervalle complet).
    /// `None` : pas en pause. `running` reste vrai pendant une pause (ce n'est
    /// pas un arret) : c'est ce champ, pas `running`, qui suspend le minuteur.
    pause_reste: Option<Duration>,
    /// Contenu du champ de nom de la carte Profils (page Parametres). Nom
    /// BRUT (chaine vide pour le profil par defaut implicite), pas le libelle
    /// traduit (voir `profil::libelle`).
    profil_nom_input: String,
    /// Dernier resultat de la sonde de pause selective plein ecran (voir
    /// `sonde_plein_ecran::ecran_en_plein_ecran`) : indice de l'ecran couvert
    /// par une fenetre en plein ecran, ou `None` si aucun ecran ne l'est, ou
    /// si l'option `config.pause_plein_ecran` est desactivee.
    ecran_plein_ecran: Option<usize>,
    /// Horodatage de la derniere sonde de plein ecran, pour limiter sa
    /// cadence a `plein_ecran::CADENCE_SONDE` (machine de MAO : aucune
    /// activite inutile a chaque frame, voir en-tete de ce fichier).
    derniere_sonde_plein_ecran: Instant,
    /// Signal partage avec le thread d'ecoute `WM_QUERYENDSESSION` (voir
    /// `extinction.rs`). L'option `config.fermer_avec_windows` y est
    /// refletee (`definir_option`) a la construction et a chaque changement
    /// dans les Parametres ; `app_update::update` consomme `est_demandee()`
    /// pour declencher `action_quitter` avant de signaler la fin du
    /// nettoyage.
    extinction: std::sync::Arc<extinction::SignalExtinction>,
}

impl From<ThemeMode> for egui::ThemePreference {
    fn from(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => egui::ThemePreference::Light,
            ThemeMode::Dark => egui::ThemePreference::Dark,
            ThemeMode::Auto => egui::ThemePreference::System,
        }
    }
}

impl App {
    /// Initialise l'app : instance wallpaper (COM déjà init), config chargée.
    /// `start_hidden` : la fenetre demarre hors ecran (lancement `--tray`).
    fn new(start_hidden: bool, instance: instance::Primary) -> Self {
        diag::init();
        let config_path = config_path();
        let mut config = Config::load(&config_path);
        // Mode d'ouverture deterministe (point 15) : compact au lancement, sauf
        // option "Toujours demarrer en vue etendue". Pas de persist ici : la
        // config n'est ecrite que sur action utilisateur.
        config.compact = config.compact_au_demarrage();
        let lang = config.language.unwrap_or_else(i18n::detect_system_lang);
        let state_path = state_path();
        let state = state::State::load(&state_path);
        let seen: HashSet<PathBuf> = state.seen.iter().cloned().collect();
        let unreadable: HashSet<PathBuf> = state.unreadable.iter().cloned().collect();
        let (dw, monitor_count) = match wallpaper::create_desktop_wallpaper() {
            Ok(pair) => pair,
            Err(e) => {
                rfd::MessageDialog::new()
                    .set_title(format!(
                        "{APP_NAME} - {}",
                        tr(lang, TrKey::ErreurFataleTitreSuffixe)
                    ))
                    .set_description(format!(
                        "{}{e}",
                        tr(lang, TrKey::ErreurFataleDescriptionPrefixe)
                    ))
                    .set_buttons(rfd::MessageButtons::Ok)
                    .show();
                std::process::exit(1);
            }
        };
        let interval_input = config.interval_secs.to_string();
        let launch_at_startup = startup::is_enabled();
        let wants_autoplay = config.autoplay && !config.folders.is_empty();
        let mut hk = hotkeys::HotkeyManager::new();
        let mut hotkey_conflicts = Vec::new();
        if let Some(mgr) = hk.as_mut() {
            hotkey_conflicts = mgr.apply(&config.hotkeys);
        }
        // Capture avant que `config` ne soit deplace dans `Self` ci-dessous.
        let profil_nom_input = config.profil_actif.clone();
        // Historiques restaures au demarrage (docs/specs/2026-07-25-historique-
        // par-profil.md) : capture avant que `state` et `config` ne soient
        // deplaces dans `Self` ci-dessous.
        let historique_initial = historique::lire(
            &state.historiques,
            &historique::cle_courante(&config.profil_actif, config.favoris_actif),
            monitor_count as usize,
            app_media::HISTORIQUE_MAX,
        );
        let signal_extinction = std::sync::Arc::new(extinction::SignalExtinction::new());
        signal_extinction.definir_option(config.fermer_avec_windows);
        Self {
            config,
            config_path,
            dw,
            monitor_count,
            playlist: None,
            state,
            state_path,
            seen,
            unreadable,
            folder_images: Vec::new(),
            folder_infos: Vec::new(),
            folder_infos_dirty: true,
            running: false,
            next_tick: Instant::now(),
            status: format!(
                "{monitor_count}{}",
                tr(lang, TrKey::StatutEcransDetectesSuffixe)
            ),
            interval_input,
            launch_at_startup,
            current_batch: Vec::new(),
            previous_batch: Vec::new(),
            historique: historique_initial,
            historique_dirty: false,
            review: None,
            review_dims: Vec::new(),
            review_needed_w: None,
            review_durations: std::collections::HashMap::new(),
            hotkeys: hk,
            hotkey_conflicts,
            hotkey_handler_set: false,
            capturing: None,
            capture_ctrl: false,
            capture_alt: false,
            capture_shift: true,
            capture_win: true,
            filter_input: String::new(),
            confirm_remove_all: false,
            show_filter: false,
            show_settings: false,
            wants_autoplay,
            pending_bascule: None,
            pending_frames: 0,
            bascule_inerte_jusqu_a: None,
            tray: tray::Tray::new(monitor_count as usize, lang),
            quitting: false,
            hidden: start_hidden,
            // Lancement normal (fenetre visible) : ancrer en bas a droite,
            // comme une ouverture depuis le tray (choix utilisateur 2026-07-10).
            wants_tray_anchor: !start_hidden,
            tray_anchor_frames: 0,
            wants_clamp: false,
            clamp_anchor_br: None,
            last_auto_size: None,
            bottom_used_h: 0.0,
            central_used_h: 0.0,
            instance,
            videos: Vec::new(),
            tray_state_envoye: None,
            tray_ecrans_envoyes: None,
            stitch_tex: None,
            lang,
            tray_lang_envoyee: None,
            tray_ban_envoye: None,
            tray_hist_envoye: None,
            tray_profils_envoye: None,
            tray_favoris_envoye: None,
            integrite_mpv: mpv_integrite::nouveau_resultat_partage(),
            integrite_mpv_lancee: false,
            hwnd: None,
            refresh_rx: None,
            refresh_generation: 0,
            demarrage_apres_refresh: false,
            refresh_lance_a: None,
            pause_reste: None,
            profil_nom_input,
            ecran_plein_ecran: None,
            // Decale d'une cadence pleine dans le passe : la premiere frame
            // sonde immediatement au lieu d'attendre une seconde apres le
            // lancement.
            derniere_sonde_plein_ecran: Instant::now() - plein_ecran::CADENCE_SONDE,
            extinction: signal_extinction,
        }
    }

    /// Masque la fenetre en la deplacant hors ecran (la boucle continue de tourner,
    /// contrairement a un vrai masquage qui figerait rotation et menu tray).
    pub(crate) fn hide_to_tray(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(OFFSCREEN_POS));
        self.hidden = true;
        // Retire la fenetre d'Alt+Tab et de la barre des taches pendant qu'elle
        // est masquee (voir window::appliquer_ex_style_masquage). Position deja
        // envoyee hors ecran ci-dessus : la danse ShowWindow interne n'est donc
        // pas visible.
        if let Some(hwnd) = self.hwnd {
            window::appliquer_ex_style_masquage(hwnd, true);
        }
    }

    /// Ramene la fenetre a l'ecran (position memorisee) et lui donne le focus.
    pub(crate) fn show_from_tray(&mut self, ctx: &egui::Context) {
        // Redevient une fenetre normale (Alt+Tab, barre des taches) AVANT de
        // prendre le focus : voir window::appliquer_ex_style_masquage.
        if let Some(hwnd) = self.hwnd {
            window::appliquer_ex_style_masquage(hwnd, false);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.hidden = false;
        self.last_auto_size = None;
        // OuterPosition differe jusqu'a ce que l'auto-sizing ait stabilise la taille
        // (wants_tray_anchor = true). Si on positionnait ici, la taille courante
        // (hors-ecran) pourrait ne pas correspondre a la taille finale.
        self.wants_tray_anchor = true;
        self.tray_anchor_frames = 0;
    }

    /// Logique commune de fermeture demandee par l'utilisateur (bouton Quitter
    /// dans la fenetre ou menu tray) : coupe la rotation avant tout tick
    /// supplementaire, passe tous les ecrans au noir, tue les videos, puis
    /// ferme la fenetre. `cause` alimente le log de diagnostic pour distinguer
    /// l'origine du clic.
    pub(crate) fn action_quitter(&mut self, ctx: &egui::Context, cause: &str) {
        self.running = false;
        diag::log(&format!("running=false cause={cause}"));
        // Noircir AVANT de tuer les videos (meme ordre que Blackout) : le noir
        // se pose sous les hotes mpv encore vivants, leur destruction revele
        // alors du noir sur chaque ecran au lieu de laisser un etat depareille
        // (noir.png sur les ecrans video, derniere image sur les autres).
        self.blacken_all_screens();
        self.kill_all_videos();
        self.quitting = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Ouvre le dialogue natif de selection de dossiers (multi) et ajoute les resultats.
    fn pick_folders(&mut self) {
        if let Some(folders) = rfd::FileDialog::new().pick_folders() {
            // HashSet des chemins deja presents (cle insensible a la casse,
            // sans perte via cle_comparaison) : test O(1) au lieu d'un scan
            // lineaire par dossier ajoute.
            let mut existing: HashSet<Vec<u16>> = self
                .config
                .folders
                .iter()
                .map(|f| crate::paths::cle_comparaison(f))
                .collect();
            let mut changed = false;
            for folder in folders {
                let cle = crate::paths::cle_comparaison(&folder);
                // existing.insert renvoie false si la cle etait deja presente :
                // deduplique aussi les doublons dans la selection courante.
                if existing.insert(cle) {
                    self.config.folders.push(folder);
                    changed = true;
                }
            }
            if changed {
                crate::profil::synchroniser_actif(&mut self.config);
                self.persist();
                // Nouveau dossier visible immediatement dans la liste (0/0
                // tant que Rafraichir n'a pas scanne) : invalider le cache.
                self.folder_infos_dirty = true;
            }
        }
    }

    /// Synchronise `state.seen` depuis l'ensemble en memoire et sauvegarde
    /// l'etat. Tout echec d'ecriture est signale dans la barre de statut.
    ///
    /// Recalcule aussi l'amorce (voir `amorce::doit_recalculer`) quand une
    /// playlist est chargee : cette fonction est appelee apres chaque fond
    /// applique, donc a chaque rotation, ce qui garantit que l'amorce
    /// persistee survit a un plantage, un kill ou une extinction Windows
    /// (docs/specs/2026-08-16-amorce-persistee-premiers-fonds.md). Quand
    /// aucune playlist n'est chargee (au demarrage, et lors de la pose de
    /// l'amorce elle-meme), l'amorce persistee est laissee telle quelle.
    pub(crate) fn persist_state(&mut self) {
        let mut seen: Vec<PathBuf> = self.seen.iter().cloned().collect();
        seen.sort();
        self.state.seen = seen;
        let mut unreadable: Vec<PathBuf> = self.unreadable.iter().cloned().collect();
        unreadable.sort();
        self.state.unreadable = unreadable;
        // Meme role que les deux recopies ci-dessus, pour l'historique de la
        // source active courante (voir `App::historique` et `src/historique.rs`).
        let cle = historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
        historique::ecrire(&mut self.state.historiques, &cle, &self.historique);
        self.historique_dirty = false;
        if amorce::doit_recalculer(self.playlist.is_some()) {
            if let Some(playlist) = &self.playlist {
                self.state.amorce = amorce::calculer(playlist, self.monitor_count as usize);
            }
        }
        if let Err(e) = self.state.save(&self.state_path) {
            self.status = format!("{}{e}", tr(self.lang, TrKey::PrefixeErreurSauvegardeEtat));
        }
    }

    /// Sauvegarde la config et signale tout echec dans la barre de statut.
    fn persist(&mut self) {
        if let Err(e) = self.config.save(&self.config_path) {
            self.status = format!("{}{e}", tr(self.lang, TrKey::PrefixeErreurSauvegardeConfig));
        }
    }

    /// Bascule vers le profil de nom `nom` : point d'entree UNIQUE d'un
    /// changement de profil, appele par la page Parametres (ComboBox de
    /// selection) ET par le sous-menu tray "Profils" (sous-lot 3b). Sans
    /// effet si `nom` ne correspond a aucun profil (voir `profil::basculer`).
    ///
    /// `folder_images` est un cache PARALLELE a `config.folders` (indexe de
    /// la meme facon) : le vider est indispensable, sinon les compteurs par
    /// dossier restent calcules sur les anciens dossiers du profil
    /// precedent. `persist` doit venir APRES la bascule (elle sauvegarde le
    /// nouveau `profil_actif`), et `refresh` relance le scan asynchrone des
    /// nouveaux dossiers.
    pub(crate) fn basculer_profil(&mut self, nom: &str) {
        // Cle de l'historique de la source AVANT toute mutation de `config` :
        // `profil::basculer` change `config.profil_actif` juste apres. La
        // calculer plus tard ecraserait l'historique de la nouvelle source
        // avec celui de l'ancienne (voir `App::changer_source_historique`).
        let cle_avant =
            historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
        if profil::basculer(&mut self.config, nom).is_ok() {
            // Choisir un profil REEL doit SORTIR du mode favoris : sans ce
            // reset, l'utilisateur choisirait un profil dans l'interface et
            // rien ne changerait a l'ecran (la rotation resterait sur les
            // favoris), ce qui est le pire des defauts d'adoption. Doit
            // precede le post-traitement commun pour que `refresh` reparte
            // bien en mode normal.
            self.config.favoris_actif = false;
            self.folder_images.clear();
            self.profil_nom_input = self.config.profil_actif.clone();
            self.persist();
            self.changer_source_historique(cle_avant);
            self.folder_infos_dirty = true;
            self.refresh();
        }
    }

    /// Bascule l'activation du profil VIRTUEL "Favoris" : point d'entree
    /// UNIQUE de l'activation/desactivation du mode (voir `src/favoris.rs`
    /// pour le noyau pur du calcul de playlist, deja branche a `refresh`).
    /// Sans effet si `actif` est deja l'etat courant.
    ///
    /// Applique le MEME post-traitement que `basculer_profil`
    /// (`folder_images.clear()`, `persist()`, `folder_infos_dirty = true`,
    /// `refresh()`), avec DEUX exceptions volontaires :
    /// - ne touche SURTOUT PAS a `config.folders` : c'est tout l'interet du
    ///   profil virtuel, les dossiers du profil reel doivent survivre intacts
    ///   a un aller-retour dans le mode favoris ;
    /// - ne touche pas non plus a `profil_nom_input`, qui continue de
    ///   designer le profil reel (le mode favoris n'est pas un profil nomme,
    ///   il se superpose au profil reel sans le remplacer dans l'interface).
    pub(crate) fn basculer_favoris(&mut self, actif: bool) {
        if self.config.favoris_actif == actif {
            return;
        }
        // Meme precaution que dans `basculer_profil` : cle AVANT mutation de
        // `config.favoris_actif`.
        let cle_avant =
            historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
        self.config.favoris_actif = actif;
        self.folder_images.clear();
        self.persist();
        self.changer_source_historique(cle_avant);
        self.folder_infos_dirty = true;
        self.refresh();
    }

    /// Change la source active de l'historique : sauve `self.historique`
    /// courant sous `cle_avant` (la cle de la source qui vient d'etre
    /// quittee), persiste cet etat sur disque, puis recharge dans
    /// `self.historique` l'historique de la NOUVELLE source active (deduite
    /// de `self.config`, deja mutee par l'appelant a cet instant).
    ///
    /// Coeur du lot historique-par-profil : appelee par `basculer_profil` ET
    /// `basculer_favoris`, les deux points d'entree uniques d'un changement
    /// de source active. Ordre impose et pourquoi :
    /// 1. sauver l'ancien historique en memoire sous `cle_avant` (jamais sous
    ///    la cle courante de `config`, deja mutee -- ce serait ecrire
    ///    l'historique de l'ancienne source sous la cle de la nouvelle) ;
    /// 2. charger le nouveau, via `historique::lire` avec la cle courante
    ///    (recalculee ICI, apres la mutation de `config`) -- jamais par une
    ///    construction manuelle, pour beneficier de la mise en forme au
    ///    nombre d'ecrans courant et a `HISTORIQUE_MAX` ;
    /// 3. persister SEULEMENT MAINTENANT (`persist_state`).
    ///
    /// L'ordre des etapes 2 et 3 n'est pas cosmetique : `persist_state` ecrit
    /// `self.historique` sous la cle COURANTE, deduite de `config` deja mutee.
    /// L'appeler avant l'etape 2 ecrirait donc l'historique de l'ANCIENNE
    /// source sous la cle de la NOUVELLE, que l'etape 2 relirait aussitot --
    /// le nouveau profil afficherait l'historique de l'ancien, et sur disque.
    /// C'est precisement le defaut que ce lot corrige. L'entree de `cle_avant`
    /// ecrite a l'etape 1 est bien sauvegardee elle aussi : `persist_state`
    /// serialise tout `state.historiques`, pas la seule cle courante.
    fn changer_source_historique(&mut self, cle_avant: historique::CleHistorique) {
        let cle_apres =
            historique::cle_courante(&self.config.profil_actif, self.config.favoris_actif);
        let avant = std::mem::take(&mut self.historique);
        self.historique = historique::rebasculer(
            &mut self.state.historiques,
            &cle_avant,
            &avant,
            &cle_apres,
            self.monitor_count as usize,
            app_media::HISTORIQUE_MAX,
        );
        self.persist_state();
    }

    /// Reconstruit le cache folder_infos depuis folder_images et seen.
    /// Appelee au debut d'update() quand folder_infos_dirty est vrai.
    pub(crate) fn rebuild_folder_infos(&mut self) {
        self.folder_infos = self
            .config
            .folders
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let images = self.folder_images.get(i);
                let total = images.map(|v| v.len()).unwrap_or(0);
                let vues = images
                    .map(|v| v.iter().filter(|p| self.seen.contains(*p)).count())
                    .unwrap_or(0);
                FolderInfo {
                    chemin: f.display().to_string(),
                    vues,
                    total,
                }
            })
            .collect();
        self.folder_infos_dirty = false;
    }

    /// Arme un (re)scan des dossiers en tache de fond et retourne aussitot.
    ///
    /// Ne bloque plus le thread UI (docs/specs/2026-08-15-latence-demarrage-
    /// thread-ui.md, lot 2) : le calcul (disque + calcul sur chemins) est
    /// delegue a `refresh::lancer`, qui l'execute dans un thread separe et
    /// livre son resultat via un canal etiquete par generation. Ne touche NI
    /// `playlist`, NI `folder_images`, NI les purges : ce travail reste dans
    /// `appliquer_refresh`, appele depuis `update` a la reception. Une demande
    /// pendant un scan en cours remplace simplement le `Receiver` : le
    /// resultat de l'ancien scan sera ignore par la generation (voir
    /// `refresh::resultat_utilisable`).
    pub(crate) fn refresh(&mut self) {
        self.refresh_generation = self.refresh_generation.wrapping_add(1);
        let entrees = refresh::EntreesRefresh {
            folders: self.config.folders.clone(),
            recursive: self.config.recursive,
            banned: self.config.banned.clone(),
            seen: self.seen.clone(),
            unreadable: self.unreadable.clone(),
            favoris: self.state.favoris.clone(),
            favoris_actif: self.config.favoris_actif,
        };
        self.refresh_rx = Some(refresh::lancer(entrees, self.refresh_generation));
        self.status = tr(self.lang, TrKey::StatutScanEnCours).to_owned();
    }

    /// Applique a `App` le resultat d'un calcul de refresh (voir `refresh::calculer`).
    pub(crate) fn appliquer_refresh(&mut self, r: refresh::ResultatRefresh) {
        self.folder_images = r.folder_images;

        let banned_changed = !r.banned_purge.is_empty();
        if banned_changed {
            self.config.banned.retain(|p| !r.banned_purge.contains(p));
        }

        let seen_changed = !r.seen_purge.is_empty();
        for p in &r.seen_purge {
            self.seen.remove(p);
        }

        let unreadable_changed = !r.unreadable_purge.is_empty();
        for p in &r.unreadable_purge {
            self.unreadable.remove(p);
        }

        let t = std::time::Instant::now();
        if banned_changed {
            self.persist();
        }
        if seen_changed || unreadable_changed {
            self.persist_state();
        }
        diag::compter("persist", t);
        if seen_changed {
            self.folder_infos_dirty = true;
        }

        let total = r.total;
        // Filtre les chemins vus entre le lancement du scan (thread de fond)
        // et la reception du resultat : `r.unseen` a ete calcule sur un clone
        // de `seen` pris au lancement, une image vue entre-temps (Fond
        // suivant pendant le scan) ne doit pas revenir dans la playlist.
        // Sans objet en mode favoris : le mode ignore deliberement `seen`
        // (voir src/favoris.rs), ce filtre retirerait justement les favoris
        // deja vus qu'on veut au contraire garder.
        let unseen = if self.config.favoris_actif {
            r.unseen
        } else {
            refresh::filtrer_unseen(r.unseen, &self.seen)
        };
        let remaining = unseen.len();
        self.playlist = Some(Playlist::new(unseen));

        // Ne rien poser sur les ecrans ici : un ecran noir volontaire
        // (epuisement, Blackout) doit rester noir pendant un Rafraichir ou un
        // ajout de dossiers. Les fonds ne changent qu'au moment ou un lot est
        // reellement applique (voir apply_batch_on).

        // folder_images et seen ont pu changer : invalider le cache.
        self.folder_infos_dirty = true;

        self.status = match rotation_status(total, remaining) {
            RotationStatus::NoImages => {
                // Mode favoris avec un total de 0 : "aucune image" parlerait
                // a tort de dossiers scannes, alors que le probleme est
                // qu'aucun favori n'est marque.
                if self.config.favoris_actif {
                    tr(self.lang, TrKey::StatutAucunFavori).to_owned()
                } else {
                    tr(self.lang, TrKey::StatutAucuneImage).to_owned()
                }
            }
            RotationStatus::AllSeen => tr(self.lang, TrKey::StatutToutesVues).to_owned(),
            RotationStatus::Remaining(n) => {
                format!("{n}{}", tr(self.lang, TrKey::StatutImagesAVoirSuffixe))
            }
        };
    }

    /// Calcule les dimensions de chaque ecran (appel COM), retourne un Vec<String>
    /// de la forme "WxH" pour les n premiers ecrans. Appele une seule fois a
    /// l'ouverture de la revue ; le resultat est cache dans review_dims.
    pub(crate) fn compute_review_dims(&self, n: usize) -> Vec<String> {
        (0..n)
            .map(|i| {
                wallpaper::monitor_rect(&self.dw, i as u32)
                    .map(|r| format!("{}x{}", r.right - r.left, r.bottom - r.top))
                    .unwrap_or_default()
            })
            .collect()
    }

    /// Duree formatee d'un media pour la revue, via le cache par chemin.
    ///
    /// Lit la propriete Shell System.Media.Duration au premier passage d'un
    /// chemin (un seul appel COM par fichier, jamais par frame), puis sert le
    /// cache. Chaine vide pour les images ou si la propriete est indisponible
    /// (l'echec est aussi cache : pas de nouvel essai a chaque frame).
    pub(crate) fn review_duration(&mut self, path: &Path) -> String {
        if !scanner::is_video(path) {
            return String::new();
        }
        self.review_durations
            .entry(path.to_path_buf())
            .or_insert_with(|| {
                shellops::media_duration_secs(path)
                    .map(rotation::format_duration)
                    .unwrap_or_default()
            })
            .clone()
    }

    /// Réenregistre les raccourcis depuis la config et sauvegarde.
    pub(crate) fn reapply_hotkeys(&mut self) {
        if let Some(mgr) = self.hotkeys.as_mut() {
            self.hotkey_conflicts = mgr.apply(&self.config.hotkeys);
        }
        self.persist();
    }

    /// Traite une action issue d'un raccourci global.
    pub(crate) fn handle_hotkey(&mut self, action: hotkeys::HotkeyAction, ctx: &egui::Context) {
        use hotkeys::HotkeyAction::*;
        match action {
            ReviewCurrent => {
                self.review_dims = self.compute_review_dims(self.current_batch.len());
                self.review = Some(ReviewKind::Current);
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            ReviewPrevious => {
                self.review_dims = self.compute_review_dims(self.previous_batch.len());
                self.review = Some(ReviewKind::Previous);
            }
            Next => {
                self.action_next();
            }
            Previous => {
                self.action_previous();
            }
            Pause => {
                self.basculer_pause();
            }
            ToggleWindow => {
                if self.hidden {
                    self.show_from_tray(ctx);
                } else {
                    self.hide_to_tray(ctx);
                }
            }
        }
    }

    /// Avance la lecture de la video sur l'ecran `screen` de `secs` secondes
    /// (best effort, no-op si aucune session ne tourne sur cet ecran).
    pub(crate) fn seek_video_on(&self, screen: usize, secs: i64) {
        for v in &self.videos {
            if v.screen == screen {
                v.seek(secs);
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    // Journalise toute panique dans diagnostic.log avant l'abandon : l'appli
    // n'a pas de console, sans cela un crash au demarrage est muet.
    std::panic::set_hook(Box::new(|info| {
        diag::log(&format!("PANIQUE: {info}"));
    }));

    // Unicite : si une instance tourne deja, on la reveille et on sort sans rien
    // initialiser (ni COM, ni fenetre, ni tray).
    let primary = match instance::acquire() {
        instance::InstanceState::AlreadyRunning => return Ok(()),
        instance::InstanceState::Primary(p) => p,
    };

    // Nettoyage de l'entree Run laissee par les versions d'avant le renommage.
    // Place apres la garde d'unicite (inutile de le faire depuis une instance
    // secondaire qui va rendre la main immediatement) et avant COM, dont il ne
    // depend pas.
    startup::nettoyer_ancienne_entree();

    // COM en STA pour IDesktopWallpaper (compatible avec l'init STA de rfd).
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let start_hidden = std::env::args().any(|a| a == "--tray");

    // La fenetre n'apparait pas dans la barre des taches (ni Alt-Tab) : l'acces
    // passe par l'icone tray. Au demarrage masque (--tray), on la place hors ecran
    // plutot que de la cacher, sinon la boucle eframe ne tournerait pas (rotation
    // et menu tray inertes). Voir hide_to_tray / show_from_tray.
    // Icone de la fenetre (titre, Alt-Tab) : RGBA brut embarque, aucun decodage.
    let icon = egui::IconData {
        rgba: include_bytes!("../assets/icon-64.rgba").to_vec(),
        width: 64,
        height: 64,
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([WINDOW_MIN_W, WINDOW_MIN_H])
        .with_resizable(true)
        .with_icon(icon)
        .with_taskbar(false);
    if start_hidden {
        viewport = viewport.with_position(OFFSCREEN_POS);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let result = eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            // Fontes installees AVANT la premiere frame : ctx.set_fonts ne prend
            // effet qu'au debut de la frame suivante, or la famille "accent"
            // (libelles Ecran/Theme) est utilisee des le premier rendu — l'installer
            // dans update() paniquerait ("not bound to any fonts"). install_fonts a
            // maintenant besoin de la langue (pour charger la fonte non latine, ex.
            // devanagari en hindi), or celle-ci ne vient de la config qu'apres
            // App::new : on construit donc l'app d'abord, puis on installe les
            // fontes avec app.lang, tout en restant dans cette meme closure, donc
            // toujours avant la premiere frame.
            let mut app = App::new(start_hidden, primary);
            crate::ds::install_fonts(&cc.egui_ctx, app.lang);
            crate::ds::apply_style(&cc.egui_ctx);
            // Ecoute WM_QUERYENDSESSION/WM_ENDSESSION (extinction propre,
            // docs/specs/2026-07-26-gestion-extinction-windows.md) : demarree
            // une seule fois ici, ou le contexte egui est disponible.
            extinction::ecouter(std::sync::Arc::clone(&app.extinction), cc.egui_ctx.clone());
            // Pre-chauffage du scan (docs/specs/2026-08-15-latence-demarrage-
            // thread-ui.md) : le lot 2 a sorti refresh() du thread UI, donc le
            // clic sur Demarrer repond en 4 ms, mais le premier fond
            // n'apparaissait toujours qu'apres le scan (~2 s) puisque celui-ci
            // ne commencait qu'au clic. On l'arme des la construction : il
            // tourne pendant que l'utilisateur regarde la fenetre. Un clic
            // arrivant avant la fin s'accroche a ce scan au lieu d'en relancer
            // un second (voir refresh::decider_demarrage).
            app.refresh();
            Ok(Box::new(app))
        }),
    );

    unsafe {
        CoUninitialize();
    }
    result
}

#[cfg(test)]
mod hotkey_ui_tests {
    use super::{rotation_status, RotationStatus};

    #[test]
    fn statut_aucune_image_quand_total_nul() {
        assert_eq!(rotation_status(0, 0), RotationStatus::NoImages);
    }

    #[test]
    fn statut_toutes_vues_quand_aucune_restante() {
        assert_eq!(rotation_status(10, 0), RotationStatus::AllSeen);
    }

    #[test]
    fn statut_restantes_sinon() {
        assert_eq!(rotation_status(10, 3), RotationStatus::Remaining(3));
    }
}
