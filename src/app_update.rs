//! Boucle de rendu egui de l'application (`eframe::App::update`).
//!
//! Regroupe l'implementation du trait `eframe::App` pour `App` : dispatch des
//! raccourcis globaux et actions du menu tray, timer de rotation, watchdogs
//! des sessions video, mise a jour du tray, et auto-sizing/ancrage de la
//! fenetre. Ainsi que `heure_locale_dans`, utilisee uniquement par cette
//! boucle pour le tooltip du tray.
use std::time::{Duration, Instant};

use crate::diag;
use crate::ds::{
    COMPACT_PADDING_H, COMPACT_W, PARAMS_MIN_W, REVIEW_W, TRAY_MARGIN, WINDOW_MIN_H, WINDOW_MIN_W,
};
use crate::hotkeys;
use crate::plein_ecran;
use crate::rotation::indices_ecrans_actifs;
use crate::sonde_plein_ecran;
use crate::tray;
use crate::wallpaper;
use crate::window::{
    ancrage_atteint, centre_physique, clamp_pos_to_work_area, compensation_ancrage,
    pos_preserving_bottom_right, predicted_outer_size, rect_en_logique, tray_anchor_pos,
    tray_anchor_pos_from_rect, work_area_rect, work_area_rect_pour_point, work_area_rect_tray,
    TRAY_ANCHOR_MAX_FRAMES,
};
use crate::{App, ReviewKind};
/// Delai de grace pendant lequel le bouton Demarrer/Arreter reste inerte
/// APRES l'execution d'une bascule.
///
/// Le travail lourd gele le thread UI environ deux secondes ; Windows met en
/// file les clics emis pendant ce gel et les delivre a la reprise. Sans ce
/// delai, ces clics d'insistance rebasculent aussitot l'etat que l'utilisateur
/// venait d'obtenir.
const BASCULE_GRACE: Duration = Duration::from_millis(600);

/// Vrai quand l'action lourde armee doit s'executer a cette frame.
///
/// Faux a la frame de l'armement : celle-ci sert a peindre ET presenter le
/// bouton dans son nouvel etat. Fonction pure (testable) qui porte le contrat
/// "au moins une frame presentee avant le gel".
pub(crate) fn bascule_prete(frames_depuis_armement: u8) -> bool {
    frames_depuis_armement >= 1
}

/// Vrai quand le timer de rotation doit tirer a cette frame.
///
/// Fonction pure (testable) qui porte les quatre gardes : la rotation doit
/// etre active, ne pas etre en pause, l'application ne doit pas etre en train
/// de se fermer, et l'instant prevu doit etre depasse.
pub(crate) fn timer_doit_tirer(running: bool, en_pause: bool, quitting: bool, echu: bool) -> bool {
    running && !en_pause && !quitting && echu
}
impl App {
    /// Vrai quand le bouton Demarrer/Arreter accepte un clic : aucune bascule
    /// en attente et delai de grace ecoule.
    pub(crate) fn bascule_disponible(&self) -> bool {
        self.rotation.pending_bascule.is_none()
            && self
                .rotation
                .bascule_inerte_jusqu_a
                .is_none_or(|fin| Instant::now() >= fin)
    }

    /// Execute le travail lourd d'une bascule. `demarrer` vrai = mise en
    /// route, faux = arret. Partage par le bouton et par le menu tray.
    ///
    /// Au premier demarrage (playlist vide), `refresh()` ne bloque plus : elle
    /// arme un scan de fond et retourne aussitot (docs/specs/2026-08-15-
    /// latence-demarrage-thread-ui.md, lot 2). `executer_bascule` pose alors
    /// `demarrage_apres_refresh` et rend la main sans `apply_next`/`rearm_timer` ;
    /// c'est `update` qui enchainera ces deux appels des que le resultat du
    /// scan sera recu (voir plus bas dans ce fichier).
    pub(crate) fn executer_bascule(&mut self, demarrer: bool) {
        // Demarrer/Arreter pose un nouveau lot et rearme le minuteur : une
        // pause en cours doit ceder la place, sinon le minuteur resterait
        // gele derriere le nouvel etat.
        self.sortir_de_pause();
        if demarrer {
            let t_bascule = Instant::now();
            let decision = crate::refresh::decider_demarrage(
                self.playlist.is_some(),
                self.refresh_rx.is_some(),
            );
            if !matches!(decision, crate::refresh::DemarrageBascule::Immediat) {
                // Amorce persistee (docs/specs/2026-08-16-amorce-persistee-
                // premiers-fonds.md) : playlist vide, mais les derniers
                // chemins que la rotation precedente allait poser ont pu
                // etre persistes a la derniere rotation. Les poser tout de
                // suite evite d'attendre le scan pour le tout premier fond.
                let n_res = wallpaper::monitor_count(&self.dw);
                if let Ok(n) = n_res {
                    self.monitor_count = n;
                }
                let ecrans: Vec<usize> = (0..self.monitor_count as usize)
                    .filter(|i| self.ecran_utilisable(*i))
                    .collect();
                let lot =
                    crate::amorce::lot_utilisable(&self.state.amorce, &ecrans, &|p| p.exists());
                // Compte les poses REUSSIES, et non la taille du lot : un lot
                // integralement en echec (shell qui refuse la pose) ne doit pas
                // passer pour une amorce posee, sinon le premier tick serait
                // consomme pour rien et les ecrans resteraient sans fond
                // pendant tout un intervalle de rotation.
                let mut poses = 0usize;
                if !lot.is_empty() {
                    // apply_media_on indexe current_batch[ecran] directement :
                    // redimensionner AVANT toute pose, meme resize que celui
                    // fait par apply_batch_on.
                    let n = self.monitor_count as usize;
                    if self.current_batch.len() != n {
                        self.current_batch.resize(n, std::path::PathBuf::new());
                    }
                    if self.previous_batch.len() != n {
                        self.previous_batch.resize(n, std::path::PathBuf::new());
                    }
                    if self.historique_state.historique.len() != n {
                        self.historique_state.historique.resize(n, Vec::new());
                    }
                    for (ecran, chemin) in &lot {
                        if self.apply_media_on(*ecran, chemin).is_none() {
                            poses += 1;
                        }
                    }
                    self.persist_state();
                    self.rearm_timer();
                }
                let amorce_posee = poses > 0;
                // refresh() ne bloque plus : elle arme le scan de fond et
                // retourne aussitot. Le cout du scan lui-meme est journalise a
                // part, a la reception (voir `refresh_lance_a` et le bloc de
                // reception dans update ci-dessous).
                //
                // AttendreScanEnCours : un scan est deja en vol (pre-chauffage
                // du lancement, le plus souvent). On se contente de s'y
                // accrocher ; en relancer un ici ferait attendre deux scans
                // complets au lieu d'un.
                if matches!(decision, crate::refresh::DemarrageBascule::LancerScan) {
                    self.refresh();
                }
                // Poser l'amorce consomme le premier tick de rotation : sans
                // desarmer demarrage_apres_refresh dans ce cas, la reception
                // du scan remplacerait aussitot les fonds qui viennent
                // d'apparaitre (voir amorce::demarrage_apres_scan).
                self.rotation.demarrage_apres_refresh =
                    crate::amorce::demarrage_apres_scan(amorce_posee);
                self.rotation.refresh_lance_a = Some(t_bascule);
                // Ce qui reste a la charge du thread UI dans cette branche
                // n'est PAS nul : `refresh()` clone `seen` (des dizaines de
                // milliers d'entrees) avant de partir en tache de fond. C'est
                // ce residu, et non l'attente du scan, que le critere des
                // 200 ms de la spec vise ; sans cette ligne il n'apparaitrait
                // dans aucun journal.
                diag::log(&format!(
                    "profil bascule total={}ms ({}{})",
                    t_bascule.elapsed().as_micros() / 1000,
                    if matches!(decision, crate::refresh::DemarrageBascule::LancerScan) {
                        "scan de fond arme"
                    } else {
                        "accroche a un scan deja en vol"
                    },
                    if amorce_posee {
                        format!(", amorce posee sur {poses} ecran(s)")
                    } else {
                        String::new()
                    }
                ));
                return;
            }
            self.apply_next();
            self.rearm_timer();
            diag::log(&format!(
                "profil bascule total={}ms",
                t_bascule.elapsed().as_micros() / 1000
            ));
        } else {
            // Desarme un demarrage en attente : un Arreter pendant le scan de
            // fond doit gagner. Sans cela, le resultat du scan arriverait apres
            // et lancerait la rotation alors que l'utilisateur vient de
            // l'arreter (running faux, ecrans noircis juste en dessous).
            self.rotation.demarrage_apres_refresh = false;
            self.rotation.refresh_lance_a = None;
            // Arreter = ecrans au noir, images statiques comprises ; noircir
            // AVANT de tuer les videos (meme ordre que Blackout).
            self.blacken_all_screens();
            self.kill_all_videos();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Extinction Windows demandee (voir extinction.rs) : place tout en
        // tete d'update, avant tout autre travail, pour nettoyer (noircir
        // les ecrans, tuer mpv) au plus tot. Garde `!self.quitting` : ne pas
        // relancer action_quitter si une fermeture est deja en cours (Quitter
        // depuis le tray, par exemple). Le signal ne part qu'APRES le
        // nettoyage complet : la procedure de fenetre d'ecoute attend ce
        // signal (ou son propre delai maximum) avant de repondre a Windows,
        // sans quoi Windows pourrait tuer le process au milieu du nettoyage.
        if self.rotation.extinction.est_demandee() && !self.quitting {
            self.action_quitter(ctx, "extinction windows");
            self.rotation.extinction.signaler_nettoyage_termine();
        }

        // Reception du resultat d'un scan de fond (refresh::lancer, lot 2 de
        // docs/specs/2026-08-15-latence-demarrage-thread-ui.md) : place AVANT
        // le bloc pending_bascule pour que la playlist soit a jour avant tout
        // travail declenche cette meme frame. try_recv() : ne bloque jamais le
        // thread UI, le canal est simplement vide tant que le thread "refresh"
        // n'a pas fini.
        if let Some(rx) = self.refresh_rx.as_ref() {
            if let Ok((generation, resultat)) = rx.try_recv() {
                self.refresh_rx = None;
                if crate::refresh::resultat_utilisable(generation, self.refresh_generation) {
                    self.appliquer_refresh(resultat);
                    if let Some(lance_a) = self.rotation.refresh_lance_a.take() {
                        diag::log(&format!(
                            "refresh asynchrone: attente={}ms",
                            lance_a.elapsed().as_millis()
                        ));
                    }
                    if self.rotation.demarrage_apres_refresh {
                        self.rotation.demarrage_apres_refresh = false;
                        self.apply_next();
                        self.rearm_timer();
                    }
                } else {
                    // Resultat perime (une demande plus recente a remplace le
                    // Receiver) : rien a appliquer, l'etat courant reflete deja
                    // le scan le plus recent en cours ou termine.
                    self.rotation.refresh_lance_a = None;
                }
            } else {
                // Scan toujours en cours : sans ce reveil, egui ne repeint pas
                // tant qu'aucune autre entree n'arrive et le resultat ne
                // serait jamais recu.
                ctx.request_repaint_after(Duration::from_millis(30));
            }
        }

        // Bascule Demarrer/Arreter armee par le bouton : on laisse passer une
        // frame complete (peinte ET presentee) avec le nouveau libelle avant
        // de lancer le travail lourd, qui gele l'interface le temps de poser
        // les fonds et de lancer mpv.
        if let Some(demarrer) = self.rotation.pending_bascule {
            if bascule_prete(self.rotation.pending_frames) {
                self.rotation.pending_bascule = None;
                self.rotation.pending_frames = 0;
                self.executer_bascule(demarrer);
                self.rotation.bascule_inerte_jusqu_a = Some(Instant::now() + BASCULE_GRACE);
                ctx.request_repaint_after(BASCULE_GRACE);
            } else {
                self.rotation.pending_frames = self.rotation.pending_frames.saturating_add(1);
                ctx.request_repaint();
            }
        }

        // Resolution du HWND Win32, une seule fois : degrade silencieusement
        // (reste a None) si le backend ne fournit pas de RawWindowHandle::Win32
        // (voir App::hwnd). Des que connu, applique l'etat masque/visible
        // courant : au demarrage --tray la fenetre nait masquee sans passer
        // par hide_to_tray, il faut donc appliquer le style ici.
        if self.hwnd.is_none() {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = frame.window_handle() {
                if let RawWindowHandle::Win32(h) = handle.as_raw() {
                    let hwnd_raw = h.hwnd.get();
                    self.hwnd = Some(hwnd_raw);
                    crate::window::appliquer_ex_style_masquage(hwnd_raw, self.hidden);
                }
            }
        }

        // Auto-play au lancement : consomme le drapeau une seule fois, a la
        // premiere frame, en repliquant exactement l'action du bouton
        // Demarrer/Arreter (voir ui_panneau_bas).
        if self.rotation.wants_autoplay {
            self.rotation.wants_autoplay = false;
            self.rotation.running = true;
            diag::log("running=true cause=autoplay");
            self.executer_bascule(true);
        }

        // Applique la préférence de thème (clair / sombre / suivi système).
        ctx.set_theme(egui::ThemePreference::from(self.config.theme));

        // Installe les handlers une seule fois (OnceCell interne).
        // NB : fontes et style sont installes dans la closure de run_native,
        // avant la premiere frame (voir main).
        if !self.hotkey_handler_set {
            if let Some(mgr) = self.hotkeys.as_ref() {
                mgr.install_handler(ctx.clone());
            }
            if let Some(t) = self.tray.as_ref() {
                t.install_handler(ctx.clone());
            }
            self.instance.install_waker(ctx.clone());
            self.hotkey_handler_set = true;
        }

        // Draine les raccourcis en attente et dispatch.
        let actions: Vec<hotkeys::HotkeyAction> =
            self.hotkeys.as_ref().map(|m| m.poll()).unwrap_or_default();
        for action in actions {
            self.handle_hotkey(action, ctx);
        }

        // Draine et dispatch les actions du menu tray.
        let tray_actions: Vec<tray::TrayAction> =
            self.tray.as_ref().map(|t| t.poll()).unwrap_or_default();
        for action in tray_actions {
            match action {
                tray::TrayAction::Next => {
                    self.action_next();
                }
                tray::TrayAction::Previous => {
                    self.action_previous();
                }
                tray::TrayAction::Seek { screen, secs } => {
                    self.seek_video_on(screen, secs);
                }
                tray::TrayAction::StartStop => {
                    self.rotation.running = !self.rotation.running;
                    diag::log(&format!(
                        "running={} cause=tray startstop",
                        self.rotation.running
                    ));
                    // Execution immediate : le menu tray est un menu Win32, il
                    // se ferme de lui-meme au clic et n'a donc pas le probleme
                    // d'absence de retour visuel du bouton de la fenetre.
                    self.executer_bascule(self.rotation.running);
                }
                tray::TrayAction::Pause => {
                    self.basculer_pause();
                }
                tray::TrayAction::ReviewCurrent => {
                    self.review_state.review_dims =
                        self.compute_review_dims(self.current_batch.len());
                    self.review_state.review = Some(ReviewKind::Current);
                    self.show_from_tray(ctx);
                }
                tray::TrayAction::Show => {
                    self.show_from_tray(ctx);
                }
                tray::TrayAction::Blackout => {
                    // Arreter la rotation AVANT la mise au noir : sinon un
                    // tick du au meme moment re-applique un lot dans cette
                    // meme frame (le bloc timer tourne apres ce dispatch) et
                    // annule l'ecran noir juste avant de quitter.
                    self.rotation.running = false;
                    diag::log("running=false cause=blackout");
                    // Noircir AVANT de tuer les videos : le noir se pose
                    // derriere les fenetres hotes encore visibles, leur
                    // destruction revele alors du noir (pas l'ancienne image).
                    self.blacken_all_screens();
                    self.kill_all_videos();
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                tray::TrayAction::Quit => {
                    // Meme protection que Blackout : plus aucun tick ne doit
                    // s'appliquer une fois la fermeture demandee.
                    self.action_quitter(ctx, "quit");
                }
                tray::TrayAction::ToggleBan { screen } => {
                    self.basculer_ban_ecran(screen);
                }
                tray::TrayAction::Historique {
                    screen,
                    chemin,
                    action,
                } => match action {
                    tray::ActionHistorique::Afficher => {
                        self.action_historique(screen, &chemin);
                    }
                    tray::ActionHistorique::Favori => {
                        crate::favoris::basculer(&mut self.state.favoris, &chemin);
                        self.persist_state();
                    }
                    tray::ActionHistorique::Ban => {
                        let deja_banni = self.config.banned.contains(&chemin);
                        // Une video EN COURS DE LECTURE est la seule qui doit
                        // etre remplacee a l'ecran : la bannir tue sa session
                        // mpv (App::ban), un fond banni juste affiche (image,
                        // ou video pas encore/plus jouee) reste visible sans
                        // remplacement (clic annulable, voir EffetBan).
                        let ecran_video = self
                            .videos
                            .iter()
                            .find(|v| v.path == chemin)
                            .map(|v| v.screen);
                        let est_video_en_cours = ecran_video.is_some();
                        match crate::app_media::decider_action_ban(
                            Some(chemin.as_path()),
                            deja_banni,
                            est_video_en_cours,
                        ) {
                            crate::app_media::ActionBan::Rien => {
                                diag::log("tray historique ban ignore: chemin vide");
                            }
                            crate::app_media::ActionBan::Debannir => {
                                self.debannir(&chemin);
                            }
                            crate::app_media::ActionBan::Bannir(effet) => {
                                let ecran_cible = ecran_video.unwrap_or(0);
                                self.ban(chemin.clone(), ecran_cible, effet);
                            }
                        }
                    }
                    tray::ActionHistorique::OuvrirEmplacement => {
                        if crate::app_media::historique_entree_disparue(
                            &chemin,
                            &|p: &std::path::Path| p.exists(),
                        ) {
                            diag::log(&format!(
                                "tray historique ouvrir emplacement ignore: fichier disparu {}",
                                chemin.display()
                            ));
                        } else {
                            crate::shellops::reveal_in_explorer(&chemin);
                        }
                    }
                },
                tray::TrayAction::Favori { ecran } => {
                    self.basculer_favori_ecran(ecran);
                }
                tray::TrayAction::Profil { cible } => {
                    match cible {
                        tray::CibleProfil::Reel(nom) => self.basculer_profil(&nom),
                        tray::CibleProfil::Favoris => {
                            self.basculer_favoris(!self.config.favoris_actif)
                        }
                    }
                    // Piege muda/Windows : un CheckMenuItem coche/decoche SA
                    // PROPRE case au clic, sans rien demander a l'appli. Si
                    // l'utilisateur clique sur une cible DEJA active (profil
                    // reel deja actif, ou Favoris deja actif), notre etat ne
                    // change pas -> le cache tray_profils_envoye reste
                    // identique -> set_profils ne serait pas rappele -> l'item
                    // resterait decoche alors qu'il est actif. Invalidation
                    // inconditionnelle du cache (valable pour les DEUX cibles)
                    // pour forcer le bloc de mise a jour de cette meme frame a
                    // recocher l'etat correct.
                    self.profils_state.tray_profils_envoye = None;
                }
            }
        }

        // Reveil demande par une seconde instance : ramener la fenetre.
        if self.instance.take_show_request() {
            self.show_from_tray(ctx);
        }

        // Fermeture (X) ou minimisation -> masquer dans le tray (sauf si on quitte).
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
        }
        if !self.hidden && ctx.input(|i| i.viewport().minimized == Some(true)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            self.hide_to_tray(ctx);
        }

        // Capture de touche pour redéfinir un raccourci : lit la prochaine
        // Event::Key pressée et construit la chaîne combo.
        if self.capturing.is_some() {
            let pressed_code: Option<&'static str> = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key {
                        key, pressed: true, ..
                    } => hotkeys::egui_key_to_code(*key),
                    _ => None,
                })
            });
            if let Some(code) = pressed_code {
                let combo = hotkeys::build_combo_str(
                    self.capture_ctrl,
                    self.capture_alt,
                    self.capture_shift,
                    self.capture_win,
                    code,
                );
                if let Some(action) = self.capturing.take() {
                    match action {
                        hotkeys::HotkeyAction::ReviewCurrent => {
                            self.config.hotkeys.review_current = combo;
                        }
                        hotkeys::HotkeyAction::ReviewPrevious => {
                            self.config.hotkeys.review_previous = combo;
                        }
                        hotkeys::HotkeyAction::Next => {
                            self.config.hotkeys.next = combo;
                        }
                        hotkeys::HotkeyAction::Previous => {
                            self.config.hotkeys.previous = combo;
                        }
                        hotkeys::HotkeyAction::Pause => {
                            self.config.hotkeys.pause = combo;
                        }
                        hotkeys::HotkeyAction::ToggleWindow => {
                            self.config.hotkeys.window = combo;
                        }
                    }
                    self.reapply_hotkeys();
                }
            }
        }

        // Pause selective plein ecran (docs/specs/2026-07-25-pause-selective-
        // plein-ecran.md, lot 7b) : sonde Win32 au plus une fois par seconde
        // (machine de MAO, voir en-tete de src/main.rs : aucune activite
        // inutile pendant l'attente). Tourne INCONDITIONNELLEMENT, meme
        // rotation arretee ou en pause globale : une fenetre tierce peut
        // passer en plein ecran/en sortir a tout moment independamment de
        // l'etat de la rotation, et la reconciliation des sessions video
        // ci-dessous (regle C de la spec) doit rester a jour dans tous les cas.
        if !self.config.pause_plein_ecran {
            // Option desactivee : ne jamais sonder, et oublier tout etat
            // memorise -- sinon un ecran resterait fige indefiniment apres
            // que l'utilisateur a decoche l'option.
            if self.rotation.ecran_plein_ecran.is_some() {
                diag::log("plein ecran: option desactivee, sortie de pause selective");
            }
            self.rotation.ecran_plein_ecran = None;
        } else {
            let ecoule = Instant::now().duration_since(self.rotation.derniere_sonde_plein_ecran);
            if plein_ecran::doit_sonder(self.config.pause_plein_ecran, ecoule) {
                self.rotation.derniere_sonde_plein_ecran = Instant::now();
                let n = self.monitor_count as usize;
                let nouveau = sonde_plein_ecran::ecran_en_plein_ecran(&self.dw, n);
                if nouveau != self.rotation.ecran_plein_ecran {
                    // Journalise uniquement les TRANSITIONS (jamais l'etat a
                    // chaque sonde) : target/release/diagnostic.log est la
                    // principale source de preuve du projet et doit rester
                    // lisible.
                    match (self.rotation.ecran_plein_ecran, nouveau) {
                        (None, Some(e)) => {
                            diag::log(&format!("plein ecran: entree en pause selective ecran {e}"))
                        }
                        (Some(e), None) => {
                            diag::log(&format!("plein ecran: sortie de pause selective ecran {e}"))
                        }
                        (Some(a), Some(b)) => diag::log(&format!(
                            "plein ecran: pause selective bascule ecran {a} -> {b}"
                        )),
                        (None, None) => {}
                    }
                    self.rotation.ecran_plein_ecran = nouveau;
                }
            }
        }

        // Applique aux sessions video l'etat de pause voulu : pause GLOBALE
        // (menu tray, `pause_reste`) OU pause SELECTIVE de leur ecran (voir
        // `plein_ecran::doit_pauser_ecran`), recalcule et applique de facon
        // IDEMPOTENTE (n'envoie la commande que si l'etat voulu differe de
        // `v.en_pause()`, evite un aller-retour IPC a chaque frame). Ne
        // touche JAMAIS `self.rotation.pause_reste` ici : c'est l'inverse, la pause
        // globale entre dans le calcul de l'etat voulu, pas le contraire
        // (etats independants, decision C de la spec).
        for v in &self.videos {
            let voulu = self.rotation.pause_reste.is_some()
                || plein_ecran::doit_pauser_ecran(
                    self.config.pause_plein_ecran,
                    self.rotation.ecran_plein_ecran,
                    v.screen,
                );
            if voulu != v.en_pause() {
                v.set_pause(voulu);
            }
        }

        // Timer : on n'agit que si l'instant prévu est dépassé. Jamais quand
        // la fermeture est engagée (ceinture : running est deja remis a false
        // par Blackout/Quit, mais aucun lot ne doit partir apres un ecran noir
        // de sortie), ni pendant une pause (le minuteur est gele, voir
        // `pause_reste`).
        if timer_doit_tirer(
            self.rotation.running,
            self.rotation.pause_reste.is_some(),
            self.quitting,
            Instant::now() >= self.rotation.next_tick,
        ) {
            self.apply_next();
            self.rearm_timer();
        }

        // Mise a jour des items de seek du menu tray : ne doivent lister que
        // les ecrans actifs (connectes ET non exclus par l'utilisateur), et
        // se mettre a jour quand cette liste change (case "Utiliser l'ecran N"
        // dans les Parametres, branchement/debranchement d'ecran).
        let actifs =
            indices_ecrans_actifs(self.monitor_count as usize, |i| self.ecran_utilisable(i));
        if self.tray_ecrans_envoyes.as_deref() != Some(actifs.as_slice()) {
            if let Some(t) = self.tray.as_mut() {
                t.set_ecrans_actifs(&actifs);
            }
            self.tray_ecrans_envoyes = Some(actifs.clone());
        }

        // Mise a jour de la langue du menu tray si elle a change (selecteur de
        // langue) : retexte tous les items conserves et reconstruit les items
        // de seek dans la nouvelle langue (Tray::set_lang). Le cache ne
        // connait pas le prochain fond exact (donnee qui vit dans App, pas
        // dans Tray) : on invalide tray_state_envoye pour forcer le
        // set_state qui suit a rafraichir le tooltip avec la bonne heure.
        if self.tray_lang_envoyee != Some(self.lang) {
            if let Some(t) = self.tray.as_mut() {
                t.set_lang(self.lang);
            }
            self.tray_lang_envoyee = Some(self.lang);
            self.tray_state_envoye = None;
            // Idem pour les libelles ban : ils portent des mots traduits
            // (TrayBanSuffixe/TrayDebanSuffixe), sinon ils resteraient dans
            // l'ancienne langue jusqu'a la prochaine rotation.
            self.tray_ban_envoye = None;
            // Idem pour les libelles des sous-menus historique
            // (TrayHistoriqueSuffixe), meme motif.
            self.historique_state.tray_hist_envoye = None;
            // Idem pour le sous-menu Profils : le libelle du profil par
            // defaut est traduit (TrKey::ProfilDefaut), il resterait sinon
            // dans l'ancienne langue.
            self.profils_state.tray_profils_envoye = None;
            // Idem pour les libelles favoris : ils portent des mots traduits
            // (TrayFavoriSuffixe/TrayRetirerFavoriSuffixe), meme motif.
            self.profils_state.tray_favoris_envoye = None;
        }

        // Mise a jour de l'icone et du tooltip tray si l'etat a change.
        // On compare (running, next_tick, en_pause) : tout changement de
        // bascule, de rearmement du timer ou de pause est couvert sans
        // toucher aux blocs individuels.
        let en_pause = self.rotation.pause_reste.is_some();
        if self.tray_state_envoye
            != Some((self.rotation.running, self.rotation.next_tick, en_pause))
        {
            if let Some(t) = self.tray.as_mut() {
                let prochain = if self.rotation.running && !en_pause {
                    let remaining = self
                        .rotation
                        .next_tick
                        .saturating_duration_since(Instant::now());
                    Some(heure_locale_dans(remaining.as_secs()))
                } else {
                    None
                };
                t.set_state(self.rotation.running, prochain, self.lang);
                t.set_pause(en_pause, self.lang);
            }
            self.tray_state_envoye =
                Some((self.rotation.running, self.rotation.next_tick, en_pause));
        }

        // Mise a jour des libelles/icones ban du menu tray (fond courant de
        // chaque ecran actif). Tourne a chaque frame : le calcul des etats et
        // la comparaison au cache sont bon marche (une poignee d'ecrans), et
        // c'est la seule facon de detecter un changement de fond courant sans
        // dependre d'un appel explicite depuis apply_batch_on/replace_on_screen/
        // ban/debannir (nombreux points d'ecriture de current_batch). Aucun
        // appel au menu natif tant que rien n'a change.
        let etats_ban =
            crate::app_media::etats_ban_ecrans(&actifs, &self.current_batch, &self.config.banned);
        let cache_ban: Vec<(usize, String, bool)> = etats_ban
            .iter()
            .map(|e| (e.ecran, e.nom.clone(), e.deja_banni))
            .collect();
        if self.tray_ban_envoye.as_ref() != Some(&cache_ban) {
            if let Some(t) = self.tray.as_mut() {
                t.set_ban_etats(self.lang, &etats_ban);
            }
            self.tray_ban_envoye = Some(cache_ban);
        }

        // Mise a jour des sous-menus historique du menu tray (5 derniers
        // medias affiches par ecran actif, lot 4 du chantier tray). Meme
        // motif exact que le bloc ban ci-dessus : recalcul bon marche a
        // chaque frame, comparaison au cache avant tout appel au menu natif.
        let entrees_hist = crate::app_media::etats_historique(
            &actifs,
            &self.historique_state.historique,
            &self.state.favoris,
            &self.config.banned,
        );
        let cache_hist: Vec<(usize, Vec<tray::MediaHistorique>)> = entrees_hist
            .iter()
            .map(|e| (e.ecran, e.medias.clone()))
            .collect();
        if self.historique_state.tray_hist_envoye.as_ref() != Some(&cache_hist) {
            if let Some(t) = self.tray.as_mut() {
                t.set_historique(self.lang, &entrees_hist);
            }
            self.historique_state.tray_hist_envoye = Some(cache_hist);
        }

        // Mise a jour des libelles/icones favoris du menu tray (fond courant
        // de chaque ecran actif). Meme motif exact que le bloc ban ci-dessus :
        // recalcul bon marche a chaque frame, comparaison au cache avant tout
        // appel au menu natif.
        let etats_favoris = crate::app_media::etats_favoris_ecrans(
            &actifs,
            &self.current_batch,
            &self.state.favoris,
        );
        if self.profils_state.tray_favoris_envoye.as_ref() != Some(&etats_favoris) {
            if let Some(t) = self.tray.as_mut() {
                t.set_favoris_etats(self.lang, &etats_favoris);
            }
            self.profils_state.tray_favoris_envoye = Some(etats_favoris);
        }

        // Mise a jour du sous-menu Profils (sous-lot 3b). Meme motif exact
        // que le bloc historique ci-dessus : recalcul bon marche a chaque
        // frame, comparaison au cache avant tout appel au menu natif.
        // Contrairement aux blocs seek/ban/historique, ce sous-menu ne
        // depend pas des ecrans actifs.
        let profils_specs = tray::profil_specs(
            self.lang,
            &self.config.profils,
            &self.config.profil_actif,
            self.config.favoris_actif,
        );
        if self.profils_state.tray_profils_envoye.as_ref() != Some(&profils_specs) {
            if let Some(t) = self.tray.as_mut() {
                t.set_profils(
                    self.lang,
                    &self.config.profils,
                    &self.config.profil_actif,
                    self.config.favoris_actif,
                );
            }
            self.profils_state.tray_profils_envoye = Some(profils_specs);
        }

        // Sommeil réel : egui est event-driven. En rotation, on programme un
        // unique réveil a l'instant exact du prochain tick (et non un réveil par
        // seconde) : la boucle dort entièrement entre deux changements de fond.
        // Les raccourcis et le menu tray réveillent la boucle en cross-thread,
        // donc la réactivité reste intacte malgré l'absence de réveil périodique.
        // Pendant une pause, le minuteur est gele : aucun reveil a programmer.
        if self.rotation.running && self.rotation.pause_reste.is_none() {
            let remaining = self
                .rotation
                .next_tick
                .saturating_duration_since(Instant::now());
            ctx.request_repaint_after(remaining);
        }

        // Fin de video detectee entre deux ticks : remplacer immediatement
        // les seuls ecrans liberes, sans attendre le prochain tick ni faire
        // tourner les autres ecrans en avance (leur cadence est inchangee).
        // MEME rotation arretee : un "Fond suivant" manuel peut lancer des
        // videos avec running=false ; sans ce nettoyage, la session terminee
        // resterait dans self.videos et son hote (pinceau noir, mpv sorti)
        // couvrirait l'ecran en noir indefiniment.
        if !self.videos.is_empty() {
            let mut liberes: Vec<usize> = Vec::new();
            let mut unreadable_ajoute = false;
            for v in self.videos.iter_mut() {
                // Watchdog de fenetre : mpv reste vivant sans jamais creer sa
                // fenetre enfant dans l'hote (I/O bloquee sur un fichier
                // devenu illisible, dossier supprime pendant la lecture). Le
                // watchdog de duree (is_overdue ci-dessous) ne peut pas tirer
                // dans ce cas car la duree Shell est inconnue (None). Le
                // fichier n'a jamais rien affiche : il est exclu de la
                // rotation.
                if v.is_fenetre_manquante() {
                    let nom = v
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    diag::log(&format!(
                        "watchdog fenetre: kill {nom} ecran {} elapsed={}s (aucune fenetre mpv dans l'hote)",
                        v.screen,
                        v.elapsed().as_secs()
                    ));
                    self.unreadable.insert(v.path.clone());
                    unreadable_ajoute = true;
                    v.kill();
                }
                // Watchdog : mpv depassant la duree connue du fichier + marge est
                // repute bloque (fichier aux metadonnees cassees, demuxer qui ne
                // sort jamais) : on le tue, ce qui rend finished_success Some et
                // libere l'ecran ci-dessous. elapsed > marge (30 s) > seuil
                // failed_fast (10 s) : la video n'est PAS marquee unreadable.
                if v.is_overdue() {
                    let nom = v
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    diag::log(&format!(
                        "watchdog: kill {nom} ecran {} elapsed={}s duree={:?}s",
                        v.screen,
                        v.elapsed().as_secs(),
                        v.duration_secs()
                    ));
                    v.kill();
                }
                if v.finished_success().is_some() {
                    diag::log(&format!("video terminee ecran {}", v.screen));
                    liberes.push(v.screen);
                }
            }
            if !liberes.is_empty() {
                self.apply_batch_on(Some(&liberes));
                // Course etroite mais reelle : une video peut se terminer
                // pendant une pause (elle etait deja en fin de lecture au
                // moment du clic). Le lot de remplacement peut alors lancer
                // une video, qui demarrerait en lecture alors que
                // l'utilisateur se croit en pause. On fige les sessions
                // nouvellement lancees ; celles deja en pause sont ignorees
                // pour eviter un aller-retour IPC inutile.
                if self.rotation.pause_reste.is_some() {
                    for v in self.videos.iter().filter(|v| !v.en_pause()) {
                        v.set_pause(true);
                    }
                }
            }
            if unreadable_ajoute {
                self.persist_state();
            }
        }

        // Pendant une video : filet de securite du z-order de la fenetre hote.
        // Le mecanisme principal est le hook WinEvent installe par VideoSession
        // (re-raise en quelques ms des que explorer recree le WorkerW du fond,
        // Windows 11 24H2+). Ce reveil a 250 ms couvre les cas ou le hook n'a
        // pas pu s'installer ou raterait un evenement ; raise() est desormais
        // no-op si l'hote est deja bien place, le cout est marginal. Il sert
        // aussi de scrutation des fins de video pour le bloc ci-dessus.
        if !self.videos.is_empty() {
            for v in &self.videos {
                v.raise();
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        // Barre de titre : outer - inner. Fallback 32 px si viewports pas encore remplis.
        let title_bar_h = ctx.input(|i| {
            i.viewport()
                .outer_rect
                .zip(i.viewport().inner_rect)
                .map(|(o, r)| (o.height() - r.height()).max(0.0))
                .unwrap_or(32.0)
        });

        // Mise a jour du cache des compteurs vues/total si necessaire.
        // Fait avant les panneaux pour eviter un emprunt mutable pendant les closures UI.
        if self.folder_infos_dirty {
            self.rebuild_folder_infos();
        }

        // Zone de travail de l'ecran qui porte la FENETRE (pas forcement le
        // primaire) : recherchee via le centre physique du rectangle outer
        // courant, pour que la fenetre deplacee par l'utilisateur sur un
        // ecran secondaire y reste lors des auto-resize (list_max_h et
        // clamp). Sans outer_rect mesure (viewport pas encore rempli), on
        // retombe sur la zone de travail primaire.
        let ppp_courant = ctx.pixels_per_point();
        let work_area =
            ctx.input(|i| i.viewport().outer_rect)
                .map_or_else(work_area_rect, |outer| {
                    let (x, y) = centre_physique(outer, ppp_courant);
                    work_area_rect_pour_point(x, y)
                });

        if self.show_settings {
            self.ui_page_parametres(ctx);
        } else {
            self.ui_panneau_bas(ctx);
            self.ui_panneau_central(ctx, work_area, title_bar_h);
        }

        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if !self.hidden && !is_maximized {
            let ppp = ctx.pixels_per_point();
            let bordure = compensation_ancrage(ppp);
            let (work_left, work_top, work_right, work_bottom) = rect_en_logique(work_area, ppp);
            let work_h = (work_bottom - work_top) as f32;
            // max_h = zone de travail - barre de titre - marges : garantit que la
            // fenetre (inner + title_bar) tient dans la zone et que l'ancrage tray
            // ne produit pas de position negative.
            let max_h = (work_h - title_bar_h - TRAY_MARGIN * 2.0).max(WINDOW_MIN_H);
            // Revue ouverte : la fenetre s'ajuste a la ligne la plus longue de
            // la revue (review_needed_w, mesuree au rendu), entre la largeur du
            // mode et REVIEW_W bornee a la zone de travail -- lisible sans
            // redimensionnement manuel ni espace vide superflu.
            let work_w = (work_right - work_left) as f32;
            let largeur = |base: f32| {
                if self.review_state.review.is_some() {
                    let cap = REVIEW_W.min(work_w - TRAY_MARGIN * 2.0).max(base);
                    self.review_state
                        .review_needed_w
                        .map_or(cap, |w| w.clamp(base, cap))
                } else {
                    base
                }
            };
            // Largeur contextuelle de la page Parametres (Phase 9, audit du
            // 2026-08-17) : carte Profils et lignes Raccourcis ont besoin de
            // plus de largeur que COMPACT_W/WINDOW_MIN_W ne leur en laissent.
            // Plancher applique uniquement sur la largeur, jamais sur la
            // hauteur ni sur COMPACT_W/WINDOW_MIN_W eux-memes.
            let base_compact = if self.show_settings {
                COMPACT_W.max(PARAMS_MIN_W)
            } else {
                COMPACT_W
            };
            let base_etendu = if self.show_settings {
                WINDOW_MIN_W.max(PARAMS_MIN_W)
            } else {
                WINDOW_MIN_W
            };
            let desired = if self.config.compact {
                // Mode compact : la fenetre se retracte a la hauteur reellement
                // occupee par les deux panels (central + bas) plus les marges.
                let compact_h = (self.central_used_h + self.bottom_used_h + COMPACT_PADDING_H)
                    .min(max_h)
                    .max(WINDOW_MIN_H);
                egui::vec2(largeur(base_compact), compact_h)
            } else {
                // Mode etendu : du HAUT au BAS de la zone de travail (retour
                // utilisateur 2026-07-19), quel que soit le nombre de dossiers.
                // inner = zone - barre de titre + compensation de bordure :
                // l'ancrage bas-droite (bas visible 2-3 px en dedans, valide au
                // point 11) remonte alors la barre de titre exactement au bord
                // haut. `desired` etant constant d'une frame a l'autre, un
                // redimensionnement manuel n'est pas combattu.
                let etendu_h = (work_h - title_bar_h + bordure).max(WINDOW_MIN_H);
                egui::vec2(largeur(base_etendu), etendu_h)
            };
            let size_stable = Some(desired) == self.last_auto_size;
            if !size_stable {
                let (outer, inner) =
                    ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));
                if !self.wants_clamp {
                    // Debut d'une sequence de resize : memorise le coin
                    // bas-droit actuel, il sera restitue une fois la taille
                    // stabilisee.
                    self.clamp_anchor_br = outer.map(|r| r.max);
                    self.wants_clamp = true;
                }
                // Position PREDITE envoyee dans la MEME frame que le resize
                // (taille outer estimee = inner desiree + decorations
                // mesurees) : la fenetre bouge en un seul mouvement au lieu
                // de deux (resize a la frame N, repositionnement a la frame
                // N+1, visiblement saccade). Les branches de stabilisation
                // ci-dessous restent comme correctif si la prediction differe
                // du resultat reel (arrondi DPI, contraintes de l'OS).
                let predicted = predicted_outer_size(desired, outer, inner, title_bar_h);
                let pos = if self.wants_tray_anchor {
                    // Rectangle d'ancrage tray calcule seulement ici : c'est le
                    // seul chemin (avec `tray_anchor_pos` plus bas) qui en a
                    // besoin, pas question de faire cet appel systeme a
                    // chaque frame de la boucle idle.
                    let (_, _, tray_right, tray_bottom) =
                        rect_en_logique(work_area_rect_tray(), ppp);
                    Some(tray_anchor_pos_from_rect(
                        tray_right,
                        tray_bottom,
                        predicted,
                        bordure,
                    ))
                } else {
                    outer.map(|o| {
                        clamp_pos_to_work_area(
                            work_left,
                            work_top,
                            work_right,
                            work_bottom,
                            predicted,
                            pos_preserving_bottom_right(
                                egui::Rect::from_min_size(o.min, predicted),
                                self.clamp_anchor_br,
                            ),
                            bordure,
                        )
                    })
                };
                if let Some(pos) = pos {
                    if outer.is_none_or(|o| pos != o.min) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                    }
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(desired));
                self.last_auto_size = Some(desired);
            } else if self.wants_tray_anchor {
                // Taille stabilisee : outer_rect reflete la vraie hauteur finale.
                // On peut maintenant placer la fenetre avec precision. Le flag
                // n'est rendu que lorsque la position OBSERVEE atteint la cible
                // (voir `ancrage_atteint`) : le consommer des le premier envoi
                // laissait une course ou un changement tardif de `desired`
                // (mesure reelle de la barre de titre remplacant le fallback,
                // hauteurs compactes ou logo stabilises apres coup) re-entrait
                // dans la branche clamp avec un outer_rect encore a la position
                // d'avant l'ancrage, et la restaurait -- la fenetre repartait
                // la ou l'utilisateur l'avait laissee au lieu du coin bas-droit.
                let pos = tray_anchor_pos(ctx);
                let outer_min = ctx.input(|i| i.viewport().outer_rect).map(|r| r.min);
                if ancrage_atteint(outer_min, pos)
                    || self.tray_anchor_frames >= TRAY_ANCHOR_MAX_FRAMES
                {
                    self.wants_tray_anchor = false;
                    self.wants_clamp = false;
                    self.clamp_anchor_br = None;
                    self.tray_anchor_frames = 0;
                } else {
                    self.tray_anchor_frames = self.tray_anchor_frames.saturating_add(1);
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                    // Une frame supplementaire pour verifier que la position a pris.
                    ctx.request_repaint();
                }
            } else if self.wants_clamp {
                // Auto-resize stabilise (ex : section depliee ou repliee en
                // mode compact, revue ouverte ou fermee) : restitue le coin
                // bas-droit memorise (la fenetre grandit et retrecit par le
                // haut et par la gauche) puis clampe dans la zone de travail.
                self.wants_clamp = false;
                if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                    let pos = clamp_pos_to_work_area(
                        work_left,
                        work_top,
                        work_right,
                        work_bottom,
                        outer.size(),
                        pos_preserving_bottom_right(outer, self.clamp_anchor_br),
                        bordure,
                    );
                    if pos != outer.min {
                        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                    }
                }
                self.clamp_anchor_br = None;
            }
        }
    }
}

/// Calcule l'heure locale dans `secs` secondes a partir de maintenant.
///
/// Utilise GetLocalTime (Win32) pour obtenir l'heure locale courante, ajoute
/// `secs` secondes, et renvoie (heures, minutes) modulo 24h.
fn heure_locale_dans(secs: u64) -> (u32, u32) {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY : GetLocalTime n'a aucune precondition et renvoie la valeur directement.
    let st = unsafe { GetLocalTime() };
    let secondes_jour = (st.wHour as u64) * 3600 + (st.wMinute as u64) * 60 + (st.wSecond as u64);
    let total = (secondes_jour + secs) % 86400;
    ((total / 3600) as u32, ((total % 3600) / 60) as u32)
}

#[cfg(test)]
mod tests_bascule {
    use super::{bascule_prete, BASCULE_GRACE};

    #[test]
    fn pas_executee_a_la_frame_de_l_armement() {
        // C'est tout l'objet du differe : cette frame-la sert a peindre le
        // bouton dans son nouvel etat. Executer ici reproduirait le bug.
        assert!(!bascule_prete(0));
    }

    #[test]
    fn executee_des_la_frame_suivante() {
        // Une seule frame d'attente : le retour visuel doit etre immediat, on
        // ne s'autorise pas a retarder davantage le demarrage de la rotation.
        assert!(bascule_prete(1));
    }

    #[test]
    fn reste_prete_si_des_frames_supplementaires_passent() {
        // Frames supplementaires possibles (fenetre masquee, repaint retarde) :
        // l'action ne doit jamais rester coincee en attente.
        assert!(bascule_prete(2));
        assert!(bascule_prete(u8::MAX));
    }

    #[test]
    fn delai_de_grace_couvre_le_gel_mesure() {
        // Le gel mesure au journal est d'environ deux secondes, mais les clics
        // d'insistance sont delivres des la reprise : la grace doit couvrir
        // cette remise en file sans bloquer l'utilisateur longtemps.
        assert!(BASCULE_GRACE.as_millis() >= 300);
        assert!(BASCULE_GRACE.as_millis() <= 1000);
    }
}

#[cfg(test)]
mod tests_timer_doit_tirer {
    use super::timer_doit_tirer;

    #[test]
    fn cas_nominal_vrai() {
        assert!(timer_doit_tirer(true, false, false, true));
    }

    #[test]
    fn faux_car_en_pause() {
        assert!(!timer_doit_tirer(true, true, false, true));
    }

    #[test]
    fn faux_car_arrete() {
        assert!(!timer_doit_tirer(false, false, false, true));
    }

    #[test]
    fn faux_car_en_fermeture() {
        assert!(!timer_doit_tirer(true, false, true, true));
    }

    #[test]
    fn faux_car_pas_encore_echu() {
        assert!(!timer_doit_tirer(true, false, false, false));
    }
}
