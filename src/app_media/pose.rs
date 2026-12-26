use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::diag;
use crate::favoris;
use crate::i18n::{tr, TrKey};
use crate::mpv_integrite;
use crate::paths::black_image_path;
use crate::rotation::{tirer_existant, MAX_TENTATIVES_TIRAGE};
use crate::scanner;
use crate::shellops;
use crate::video;
use crate::wallpaper;
use crate::workerw;
use crate::App;

use super::decisions::{pousser_historique, HISTORIQUE_MAX};
use super::voies::Verdict;

impl App {
    /// Un ecran est utilisable pour la rotation s'il est connecte/allume
    /// (verification COM du shell) ET non exclu manuellement par
    /// l'utilisateur via `config.disabled_screens`.
    pub(crate) fn ecran_utilisable(&self, i: usize) -> bool {
        wallpaper::monitor_connected(&self.media.dw, i as u32)
            && !self.config.disabled_screens.contains(&i)
    }

    /// Recalcule si necessaire la liste des ecrans actifs
    /// (`self.media.ecrans_actifs`).
    ///
    /// `ecran_utilisable` interroge le shell par COM (deux appels par ecran) :
    /// l'appeler pour chaque ecran a chaque frame, depuis le panneau du bas,
    /// coutait un balayage COM complet par frame -- jusqu'a plusieurs
    /// centaines d'appels bloquants par seconde sur le fil de rendu quand la
    /// souris survole la fenetre ou qu'une video tourne. La topologie
    /// d'affichage, elle, ne bouge qu'au branchement d'un ecran : un cache
    /// rafraichi au plus une fois par `TOPOLOGIE_TTL` suffit, et tout
    /// changement du nombre de moniteurs ou de la liste d'exclusion force un
    /// recalcul immediat.
    pub(crate) fn rafraichir_ecrans_actifs(&mut self) {
        const TOPOLOGIE_TTL: Duration = Duration::from_millis(500);
        let cle = (
            self.media.monitor_count,
            self.config.disabled_screens.clone(),
        );
        let perime = self.media.ecrans_actifs_cle.as_ref() != Some(&cle)
            || self
                .media
                .ecrans_actifs_maj
                .is_none_or(|t| t.elapsed() >= TOPOLOGIE_TTL);
        if !perime {
            return;
        }
        self.media.ecrans_actifs =
            crate::rotation::indices_ecrans_actifs(self.media.monitor_count as usize, |i| {
                self.ecran_utilisable(i)
            });
        self.media.ecrans_actifs_maj = Some(Instant::now());
        self.media.ecrans_actifs_cle = Some(cle);
    }

    /// Calcule l'etat courant de chaque ecran actif, pour les sous-menus tray
    /// par ecran (lot 2). Un ecran a `chemin` absent ou vide (convention
    /// d'ecran noir) donne `deja_banni=false, deja_favori=false,
    /// est_video=false` -- voir `etat_ecran_pour`.
    pub(crate) fn etats_ecrans(&self) -> Vec<crate::tray::EtatEcran> {
        self.media
            .ecrans_actifs
            .iter()
            .map(|&ecran| {
                let courant = self.media.current_batch.get(ecran).map(PathBuf::as_path);
                let banni =
                    courant.is_some_and(|p| self.config.banned.iter().any(|b| b.as_path() == p));
                let favori = courant.is_some_and(|p| favoris::est_favori(&self.state.favoris, p));
                let mut etat = etat_ecran_pour(ecran, courant, banni, favori);
                if let Some(v) = self.media.videos.iter().find(|v| v.screen == ecran) {
                    etat.plus10_possible =
                        crate::video::seek_possible(v.position_secs(), 600, v.duration_secs());
                }
                etat
            })
            .collect()
    }

    /// Point d'entree UNIQUE pour marquer un media comme vu : centralise la
    /// garde du mode favoris (`favoris::doit_marquer_vu`). En mode favoris,
    /// n'inscrit rien -- jouer les favoris ne doit pas consommer la
    /// progression du profil reel (voir `src/favoris.rs`).
    fn marquer_vu(&mut self, chemin: &Path) {
        // Un fichier pose a la main hors des dossiers ne fait pas partie du
        // cycle : il n'entre pas dans `seen`.
        let du_cycle =
            super::voies::dans_les_dossiers(chemin, &self.config.folders, self.config.recursive);
        if du_cycle && favoris::doit_marquer_vu(self.config.favoris_actif) {
            self.media.seen.insert(chemin.to_path_buf());
        }
    }

    /// Journalise une pose reussie dans l'historique de session (memoire seule).
    fn noter_pose_session(&mut self, ecran: usize, chemin: &Path) {
        if chemin.as_os_str().is_empty() {
            return;
        }
        let at = crate::historique::maintenant_unix();
        self.historique_state
            .session
            .pousser(ecran, chemin.to_path_buf(), at);
    }

    /// Pose `chemin` sur `ecran` puis verifie aupres du shell que la pose a
    /// reellement pris effet.
    ///
    /// Contexte : une instance `IDesktopWallpaper` peut devenir orpheline
    /// apres plusieurs heures d'execution -- `SetWallpaper` renvoie alors
    /// S_OK sans que Windows n'applique quoi que ce soit. Sans cette
    /// verification, l'ecran concerne resterait fige indefiniment (par
    /// exemple sur l'image noire) sans que rien ne le signale. Si la
    /// verification detecte un chemin different (ou GetWallpaper en echec),
    /// l'instance COM est recreee et la pose rejouee une seule fois : pas de
    /// boucle, pas de deuxieme verification.
    ///
    /// Un echec de VERIFICATION n'est jamais transforme en erreur : seule la
    /// pose (initiale ou rejouee) peut faire remonter un `SetError`. Le booleen
    /// rendu dit si la pose a ete relue : faux apres une pose rejouee.
    fn poser_fond(&mut self, ecran: u32, chemin: &Path) -> Result<bool, wallpaper::SetError> {
        let t = std::time::Instant::now();
        let pose_res = wallpaper::set_wallpaper(&self.media.dw, ecran, chemin);
        diag::compter("set_wallpaper", t);
        pose_res?;

        let chemin_pose = chemin.to_string_lossy().into_owned();
        let t = std::time::Instant::now();
        let relu_res = wallpaper::get_wallpaper(&self.media.dw, ecran);
        diag::compter("get_wallpaper", t);
        let verifie = match relu_res {
            Ok(relu) => wallpaper::meme_chemin(&relu, &chemin_pose),
            Err(_) => false,
        };
        if verifie {
            return Ok(true);
        }

        diag::log(&format!(
            "set_wallpaper sans effet ecran {ecran}: recreation de l'instance IDesktopWallpaper"
        ));
        match wallpaper::create_desktop_wallpaper() {
            Ok((dw, monitor_count)) => {
                self.media.dw = dw;
                self.media.monitor_count = monitor_count;
                wallpaper::set_wallpaper(&self.media.dw, ecran, chemin).map(|()| false)
            }
            Err(e) => {
                diag::log(&format!(
                    "recreation IDesktopWallpaper echouee ecran {ecran}: {e}"
                ));
                Ok(false)
            }
        }
    }

    /// Enregistre `ancien` comme fond precedent de `ecran`, en tenant a jour
    /// EN MEME TEMPS `previous_batch` (revue « precedentes ») et `historique`
    /// (sous-menu tray etendu, lot 4). Point d'entree UNIQUE de ces
    /// deux ecritures : tout code qui vient d'evincer `current_batch[ecran]`
    /// doit passer par ici plutot que d'ecrire `previous_batch` directement.
    /// Fond precedent ne passe plus par ici (`poser_media(..., false)`).
    ///
    /// Meme garde de borne qu'avant l'extraction pour `previous_batch`
    /// (comportement strictement inchange) : rien n'est ecrit si `ecran` est
    /// hors des limites actuelles du vecteur.
    fn enregistrer_precedent(&mut self, ecran: usize, ancien: PathBuf) {
        if let Some(hist) = self.historique_state.historique.get_mut(ecran) {
            // Meme garde que `pousser_historique` (chemin vide = ecran noir,
            // jamais pousse) : ne pas marquer `historique_dirty` pour rien.
            if !ancien.as_os_str().is_empty() {
                pousser_historique(hist, &ancien, HISTORIQUE_MAX);
                self.historique_state.historique_dirty = true;
            }
        }
        if ecran < self.media.previous_batch.len() {
            self.media.previous_batch[ecran] = ancien;
        }
    }

    /// Passe au noir chaque ecran de `ecrans` qui affiche encore un media.
    ///
    /// Utilise quand le stock est epuise pour ces ecrans (typiquement pendant
    /// une longue video) : l'ecran ne doit pas rester fige sur sa derniere
    /// image. Le chemin vide dans current_batch marque un ecran deja noir
    /// (meme convention qu'au demarrage), ce qui rend l'appel idempotent et
    /// evite de re-poser le noir a chaque tick.
    pub(super) fn blacken_screens(&mut self, ecrans: &[usize]) {
        let Some(noir) = black_image_path() else {
            return;
        };
        for &ecran in ecrans {
            if ecran >= self.media.current_batch.len()
                || self.media.current_batch[ecran].as_os_str().is_empty()
            {
                continue;
            }
            if self.poser_fond(ecran as u32, &noir).is_ok() {
                self.media.voies.oublier(ecran);
                let old = std::mem::replace(&mut self.media.current_batch[ecran], PathBuf::new());
                self.enregistrer_precedent(ecran, old);
            }
        }
    }

    /// Passe TOUS les ecrans au noir en posant l'image noire sur chacun.
    ///
    /// Contrairement a Enable(false) -- un etat volatil que Windows annule
    /// (nouvelle instance IDesktopWallpaper au lancement suivant, transitions)
    /// en re-affichant les dernieres images memorisees -- une image noire
    /// posee comme fond est un etat persistant : l'ecran reste noir apres
    /// redemarrage de l'app comme de la session.
    pub(crate) fn blacken_all_screens(&mut self) {
        let Some(noir) = black_image_path() else {
            return;
        };
        let n = self.media.monitor_count as usize;
        if self.media.current_batch.len() < n {
            self.media.current_batch.resize(n, PathBuf::new());
        }
        if self.media.previous_batch.len() < n {
            self.media.previous_batch.resize(n, PathBuf::new());
        }
        if self.historique_state.historique.len() < n {
            self.historique_state.historique.resize(n, Vec::new());
        }
        // Pose GLOBALE (identifiant de moniteur NULL) : tous les ecrans
        // recoivent le noir en un seul appel shell, fondus DWM simultanes,
        // au lieu d'une boucle par ecran qui les echelonne visiblement.
        // Meme garde-fou que poser_fond : si le shell n'a pas applique la
        // pose (instance IDesktopWallpaper orpheline, verifiee sur l'ecran
        // 0), l'instance est recreee et la pose rejouee une seule fois.
        if wallpaper::set_wallpaper_all(&self.media.dw, &noir).is_err() {
            return;
        }
        // Verifier via GetWallpaper(NULL), le miroir de la pose globale :
        // relire le slot d'un moniteur precis juste apres une pose NULL peut
        // encore renvoyer l'ancien chemin et declencher a tort la recreation
        // COM + re-pose (latence et fondu relance constates au Quitter).
        let noir_str = noir.to_string_lossy().into_owned();
        let verifie = match wallpaper::get_wallpaper_all(&self.media.dw) {
            Ok(relu) => wallpaper::meme_chemin(&relu, &noir_str),
            Err(_) => false,
        };
        if !verifie {
            diag::log("set_wallpaper_all sans effet: recreation de l'instance IDesktopWallpaper");
            match wallpaper::create_desktop_wallpaper() {
                Ok((dw, monitor_count)) => {
                    self.media.dw = dw;
                    self.media.monitor_count = monitor_count;
                    if wallpaper::set_wallpaper_all(&self.media.dw, &noir).is_err() {
                        return;
                    }
                }
                Err(e) => {
                    diag::log(&format!("recreation IDesktopWallpaper echouee: {e}"));
                }
            }
        }
        self.media.voies.oublier_tout();
        for ecran in 0..self.media.monitor_count as usize {
            if ecran < self.media.current_batch.len() {
                let old = std::mem::replace(&mut self.media.current_batch[ecran], PathBuf::new());
                self.enregistrer_precedent(ecran, old);
            }
        }
    }

    /// Pose le noir sur tous les ecrans SANS oublier `current_batch`, puis
    /// tue les sessions video (les hotes mpv recouvriraient le fond noir).
    /// Utilise par le bouton NOIR : le lot reste en memoire pour la reprise.
    pub(crate) fn couvrir_ecrans_noir_reversible(&mut self) {
        self.media.voies.oublier_tout();
        if let Some(noir) = black_image_path() {
            if wallpaper::set_wallpaper_all(&self.media.dw, &noir).is_ok() {
                let noir_str = noir.to_string_lossy().into_owned();
                let verifie = match wallpaper::get_wallpaper_all(&self.media.dw) {
                    Ok(relu) => wallpaper::meme_chemin(&relu, &noir_str),
                    Err(_) => false,
                };
                if !verifie {
                    diag::log(
                        "set_wallpaper_all sans effet (NOIR): recreation de l'instance IDesktopWallpaper",
                    );
                    match wallpaper::create_desktop_wallpaper() {
                        Ok((dw, monitor_count)) => {
                            self.media.dw = dw;
                            self.media.monitor_count = monitor_count;
                            let _ = wallpaper::set_wallpaper_all(&self.media.dw, &noir);
                        }
                        Err(e) => {
                            diag::log(&format!("recreation IDesktopWallpaper echouee (NOIR): {e}"));
                        }
                    }
                }
            }
        }
        self.kill_all_videos();
    }

    /// Repose le lot conserve dans `current_batch` apres un ecran noir. Sans
    /// l'enregistrer : le fond courant n'a pas change, il ne doit pas devenir
    /// son propre « Fond precedent ».
    pub(crate) fn restaurer_apres_noir(&mut self) {
        let lot = self.media.current_batch.clone();
        for (ecran, chemin) in lot.iter().enumerate() {
            if chemin.as_os_str().is_empty() {
                continue;
            }
            // La pause posee par l'ecran noir est levee juste apres : une video
            // demarre donc en lecture.
            let _ = self.poser_media(ecran, chemin, false, false);
        }
    }

    /// Applique un media (image ou video) sur l'ecran `ecran`.
    ///
    /// Gere les deux branches (video via mpv+WorkerW, image via IDesktopWallpaper)
    /// avec la meme tenue de seen/current_batch/previous_batch/unreadable
    /// qu'avant l'extraction. Renvoie Some(message) en cas d'echec, None si succes.
    pub(crate) fn apply_media_on(
        &mut self,
        ecran: usize,
        chemin: &std::path::Path,
    ) -> Option<String> {
        let en_pause = self.rotation.pause_reste.is_some();
        self.poser_media(ecran, chemin, true, en_pause)
    }

    /// Comme `apply_media_on`, avec choix d'appeler `enregistrer_precedent`.
    ///
    /// `enregistrer == false` : pose de recul (Fond precedent) ou reprise apres
    /// un ecran noir. La pile
    /// `historique` et `previous_batch` ne bougent pas.
    ///
    /// `en_pause` : une video demarre figee sur sa premiere image. Passe a mpv
    /// en argument, car son pipe n'existe pas encore quand la pause serait
    /// demandee.
    ///
    /// Le resultat est aussi note comme derniere tentative de l'ecran (voir
    /// `app_media::voies`), sans appel supplementaire au shell.
    pub(crate) fn poser_media(
        &mut self,
        ecran: usize,
        chemin: &std::path::Path,
        enregistrer: bool,
        en_pause: bool,
    ) -> Option<String> {
        let (verdict, erreur) = match self.tenter_pose(ecran, chemin, enregistrer, en_pause) {
            Ok(verdict) => (verdict, None),
            Err((verdict, message)) => (verdict, Some(message)),
        };
        self.media.voies.noter(ecran, chemin, verdict);
        erreur
    }

    fn tenter_pose(
        &mut self,
        ecran: usize,
        chemin: &std::path::Path,
        enregistrer: bool,
        en_pause: bool,
    ) -> Result<Verdict, (Verdict, String)> {
        if scanner::is_video(chemin) {
            // Calculer d'abord la presence de mpv.exe : sans lui, rien n'est
            // tentable, et poser le noir statique ou interroger le rectangle
            // du moniteur serait un travail (et un ecran noirci) pour rien.
            let Some(mpv) = video::mpv_path() else {
                // mpv.exe absent : le fichier n'a rien d'illisible, c'est le
                // lecteur qui manque. Ne PAS l'inserer dans `unreadable`
                // (persiste dans state.json) sous peine d'exclure la video
                // DEFINITIVEMENT de la rotation, meme apres avoir remis
                // mpv.exe. La video reste donc tirable : chaque rotation la
                // retente, ce qui repose le statut Erreur a chaque lot tant
                // que mpv manque, et la fait repartir des le lot suivant des
                // que mpv.exe est remis, sans redemarrer l'application.
                self.media.mpv_absent = true;
                let msg = tr(self.interface.lang, TrKey::ErreurMpvIntrouvable);
                diag::log(&format!("video echec ecran {ecran}: {msg}"));
                return Err((Verdict::EchecVideo, msg.into()));
            };
            self.media.mpv_absent = false;

            // Poser le noir comme fond STATIQUE de l'ecran avant de creer
            // l'hote : explorer recree le WorkerW du fond de facon
            // asynchrone (chaque set_wallpaper, creation d'hote) et le
            // reinsere au-dessus des hotes ; le hook re-raise en quelques
            // ms mais une ou deux frames passent. Avec un fond statique
            // noir, ces revelations transitoires sont invisibles au lieu
            // de flasher l'ancienne image restee sous la video.
            if let Some(noir) = black_image_path() {
                let _ = self.poser_fond(ecran as u32, &noir);
            }
            // Verification d'integrite de mpv.exe (P4) : declenchee une seule
            // fois par execution, au premier lancement video, dans un thread
            // de fond. Ne bloque jamais le lancement de la video : le thread
            // est lance puis on continue immediatement sans attendre son
            // resultat.
            if !self.media.integrite_mpv_lancee {
                self.media.integrite_mpv_lancee = true;
                let partage = self.media.integrite_mpv.clone();
                let chemin_mpv = mpv.clone();
                std::thread::spawn(move || {
                    let calcule = mpv_integrite::calculer_sha256(&chemin_mpv);
                    let etat = mpv_integrite::evaluer(
                        mpv_integrite::empreinte_attendue(),
                        calcule.as_deref(),
                    );
                    match etat {
                        mpv_integrite::EtatIntegriteMpv::Conforme => {
                            diag::log("integrite mpv.exe: conforme a l'empreinte de reference");
                        }
                        mpv_integrite::EtatIntegriteMpv::NonConforme => {
                            diag::log(
                                "ALERTE integrite mpv.exe: empreinte differente de la reference (fichier remplace) ; video lancee quand meme",
                            );
                        }
                        mpv_integrite::EtatIntegriteMpv::Inconnu => {
                            diag::log("integrite mpv.exe: aucune empreinte de reference (build depuis les sources)");
                        }
                        mpv_integrite::EtatIntegriteMpv::Indisponible => {
                            diag::log("integrite mpv.exe: verification indisponible (echec de lecture/hachage)");
                        }
                    }
                    if let Ok(mut guard) = partage.lock() {
                        *guard = Some((etat, calcule));
                    }
                });
            }
            let t = std::time::Instant::now();
            let rect = wallpaper::monitor_rect(&self.media.dw, ecran as u32);
            diag::compter("monitor_rect", t);
            match rect {
                Ok(rect) => {
                    let t = std::time::Instant::now();
                    let host_res = workerw::create_host(rect);
                    diag::compter("create_host", t);
                    match host_res {
                        Ok(host) => {
                            // Un appel COM par lancement de video, cout marginal.
                            let t = std::time::Instant::now();
                            let duree = shellops::media_duration_secs(chemin);
                            diag::compter("duree_shell", t);
                            let t = std::time::Instant::now();
                            let spawn_res = video::VideoSession::spawn(
                                &mpv, chemin, host, ecran, duree, en_pause,
                            );
                            diag::compter("spawn_mpv", t);
                            match spawn_res {
                                Ok(session) => {
                                    let nom = chemin
                                        .file_name()
                                        .map(|n| n.to_string_lossy().into_owned())
                                        .unwrap_or_default();
                                    diag::log(&format!(
                                        "video lancee ecran {ecran}: {nom} duree={duree:?}s"
                                    ));
                                    self.media.videos.push(session);
                                    self.marquer_vu(chemin);
                                    self.media.folder_infos_dirty = true;
                                    if ecran < self.media.current_batch.len() {
                                        let old = std::mem::replace(
                                            &mut self.media.current_batch[ecran],
                                            chemin.to_path_buf(),
                                        );
                                        if enregistrer {
                                            self.enregistrer_precedent(ecran, old);
                                        }
                                        crate::historique::noter_pose(
                                            &mut self.state.poses,
                                            chemin,
                                        );
                                        self.noter_pose_session(ecran, chemin);
                                    }
                                    Ok(Verdict::Lancee)
                                }
                                Err(e) => {
                                    workerw::destroy_host(host);
                                    let msg = format!(
                                        "{}{e}",
                                        tr(self.interface.lang, TrKey::PrefixeLancementMpvEchoue)
                                    );
                                    diag::log(&format!("video echec ecran {ecran}: {msg}"));
                                    Err((Verdict::EchecVideo, msg))
                                }
                            }
                        }
                        Err(e) => {
                            let msg = format!(
                                "{}{e}",
                                tr(self.interface.lang, TrKey::PrefixeWorkerWEchoue)
                            );
                            diag::log(&format!("video echec ecran {ecran}: {msg}"));
                            Err((Verdict::EchecVideo, msg))
                        }
                    }
                }
                Err(e) => {
                    let msg = format!(
                        "{}{e}",
                        tr(self.interface.lang, TrKey::PrefixeMonitorRectEchoue)
                    );
                    diag::log(&format!("video echec ecran {ecran}: {msg}"));
                    Err((Verdict::EchecMoniteur, msg))
                }
            }
        } else {
            // Appliquer une image via IDesktopWallpaper (comportement existant inchange).
            match self.poser_fond(ecran as u32, chemin) {
                Ok(relu) => {
                    self.marquer_vu(chemin);
                    self.media.folder_infos_dirty = true;
                    if ecran < self.media.current_batch.len() {
                        let old = std::mem::replace(
                            &mut self.media.current_batch[ecran],
                            chemin.to_path_buf(),
                        );
                        if enregistrer {
                            self.enregistrer_precedent(ecran, old);
                        }
                        crate::historique::noter_pose(&mut self.state.poses, chemin);
                        self.noter_pose_session(ecran, chemin);
                    }
                    Ok(if relu {
                        Verdict::Confirme
                    } else {
                        Verdict::NonRelu
                    })
                }
                Err(wallpaper::SetError::Image(e)) => {
                    self.media.unreadable.insert(chemin.to_path_buf());
                    Err((Verdict::EchecImage, e.to_string()))
                }
                Err(wallpaper::SetError::Monitor(e)) => {
                    Err((Verdict::EchecMoniteur, e.to_string()))
                }
            }
        }
    }

    /// Tire une nouvelle image (pas une video) pour l'ecran `i` et l'applique.
    /// Les videos rencontrees sont laissees en place dans la playlist (elles
    /// restent tirables plus tard, aucun push_back). Marque l'image vue et
    /// persiste l'historique. Sans image disponible, ne fait rien.
    pub(super) fn replace_on_screen(&mut self, i: usize) {
        let Some(pl) = self.media.playlist.as_mut() else {
            return;
        };

        // Predicat bon marche : ne teste que le type de media, jamais le
        // disque. L'existence n'est verifiee que sur le seul chemin retenu.
        let predicat = |p: &Path| !scanner::is_video(p);
        let mut tirage_brut = || -> Option<PathBuf> { pl.next_matching(&predicat) };
        let existe = |p: &Path| p.exists();
        let mut disparu = |p: &Path| {
            diag::log(&format!(
                "fichier disparu retire du tirage: {}",
                p.display()
            ))
        };
        let chemin_retenu = tirer_existant(
            &mut tirage_brut,
            &existe,
            &mut disparu,
            MAX_TENTATIVES_TIRAGE,
        );

        let Some(path) = chemin_retenu else {
            return;
        };

        match self.poser_fond(i as u32, &path) {
            Ok(relu) => {
                let verdict = if relu {
                    Verdict::Confirme
                } else {
                    Verdict::NonRelu
                };
                self.media.voies.noter(i, &path, verdict);
                // Basculer l'ancienne valeur dans previous_batch/historique
                // avant d'ecrire la nouvelle, via enregistrer_precedent
                // (meme point d'entree que apply_media_on et blacken_screens).
                if i < self.media.current_batch.len() {
                    let old = std::mem::replace(&mut self.media.current_batch[i], path.clone());
                    self.enregistrer_precedent(i, old);
                    crate::historique::noter_pose(&mut self.state.poses, &path);
                    self.noter_pose_session(i, &path);
                }
                self.marquer_vu(&path);
                self.media.folder_infos_dirty = true;
            }
            Err(wallpaper::SetError::Image(_)) => {
                self.media.voies.noter(i, &path, Verdict::EchecImage);
                self.media.unreadable.insert(path);
            }
            Err(wallpaper::SetError::Monitor(_)) => {
                self.media.voies.noter(i, &path, Verdict::EchecMoniteur);
                // Topologie transitoire : l'image n'est ni vue ni exclue.
            }
        }
        self.persist_state();
    }
}

/// Partie pure du calcul d'`EtatEcran` (extraite d'`App::etats_ecrans` pour
/// rester testable sans instancier `App`, qui porte un handle COM).
///
/// `nom` est le nom de FICHIER SEUL (`file_name`), chaine vide si `courant`
/// est `None`, si le chemin est vide (convention d'ecran noir du projet) ou
/// si `file_name` rend `None`. Ne tronque pas : `specs_sous_menus_ecrans`
/// s'en charge deja.
pub(crate) fn etat_ecran_pour(
    ecran: usize,
    courant: Option<&Path>,
    banni: bool,
    favori: bool,
) -> crate::tray::EtatEcran {
    let nom = courant
        .filter(|p| !p.as_os_str().is_empty())
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let est_video = courant.is_some_and(scanner::is_video);
    crate::tray::EtatEcran {
        ecran,
        nom,
        deja_banni: banni,
        deja_favori: favori,
        est_video,
        plus10_possible: true,
    }
}

#[cfg(test)]
mod etat_ecran_pour_tests {
    use super::etat_ecran_pour;
    use std::path::Path;

    #[test]
    fn chemin_normal_donne_le_nom_de_fichier_seul() {
        let etat = etat_ecran_pour(0, Some(Path::new("C:/photos/photo.jpg")), false, false);
        assert_eq!(etat.nom, "photo.jpg");
        assert!(!etat.est_video);
        assert!(!etat.deja_banni);
        assert!(!etat.deja_favori);
    }

    #[test]
    fn chemin_vide_convention_ecran_noir_donne_nom_vide() {
        let etat = etat_ecran_pour(1, Some(Path::new("")), false, false);
        assert_eq!(etat.nom, "");
        assert!(!etat.est_video);
    }

    #[test]
    fn aucun_chemin_donne_nom_vide() {
        let etat = etat_ecran_pour(2, None, false, false);
        assert_eq!(etat.nom, "");
        assert!(!etat.est_video);
    }

    #[test]
    fn chemin_video_leve_est_video() {
        let etat = etat_ecran_pour(0, Some(Path::new("C:/vids/clip.mp4")), false, false);
        assert_eq!(etat.nom, "clip.mp4");
        assert!(etat.est_video);
    }

    #[test]
    fn chemin_image_ne_leve_pas_est_video() {
        let etat = etat_ecran_pour(0, Some(Path::new("C:/photos/photo.jpg")), false, false);
        assert!(!etat.est_video);
    }

    #[test]
    fn nom_de_fichier_non_ascii_preserve() {
        let etat = etat_ecran_pour(0, Some(Path::new("C:/photos/été_ça.jpg")), true, true);
        assert_eq!(etat.nom, "été_ça.jpg");
        assert!(etat.deja_banni);
        assert!(etat.deja_favori);
    }
}

#[cfg(test)]
mod tests {
    use crate::app_update::tests_support::fixture_test;

    #[test]
    fn apply_media_on_video_sans_mpv_ne_marque_pas_illisible() {
        // Point 1 (lot P1-5) : avant ce correctif, une video tentee sans
        // mpv.exe etait inseree dans `unreadable` -- persiste dans
        // state.json, donc exclue DEFINITIVEMENT de la rotation meme apres
        // avoir remis mpv.exe. Le fichier n'a rien d'illisible, c'est le
        // lecteur qui manque : ce test echouait avant le correctif.
        let mut app = fixture_test();
        let chemin = std::path::PathBuf::from("une_video_test_p1_5_point1.mp4");

        let resultat = app.apply_media_on(0, &chemin);

        assert!(
            resultat.is_some(),
            "mpv.exe absent doit renvoyer un message d'erreur"
        );
        assert!(
            !app.media.unreadable.contains(&chemin),
            "une video sans mpv ne doit pas etre marquee illisible"
        );
    }

    #[test]
    fn apply_media_on_video_sans_mpv_leve_le_drapeau_mpv_absent() {
        // Point 3 (lot P1-5) : le drapeau de session `mpv_absent` (nouveau
        // champ, absent avant ce lot) doit passer a vrai des qu'une
        // tentative de lancement video echoue faute de mpv.exe, pour que
        // l'onglet Parametres -> Avance affiche un etat coherent au lieu de
        // "verification pas encore effectuee".
        let mut app = fixture_test();
        assert!(
            !app.media.mpv_absent,
            "faux par defaut avant tout lancement video"
        );
        let chemin = std::path::PathBuf::from("une_video_test_p1_5_point3.mkv");

        let _ = app.apply_media_on(0, &chemin);

        assert!(app.media.mpv_absent);
    }

    #[test]
    fn poser_media_sans_enregistrer_ne_pousse_pas_l_historique() {
        let mut app = fixture_test();
        let n = app.media.monitor_count as usize;
        app.media.current_batch.resize(n, std::path::PathBuf::new());
        app.media
            .previous_batch
            .resize(n, std::path::PathBuf::new());
        app.historique_state.historique.resize(n, Vec::new());
        if n > 0 {
            app.media.current_batch[0] = std::path::PathBuf::from("deja_affiche.jpg");
            app.historique_state.historique[0] =
                vec![std::path::PathBuf::from("deja_dans_pile.jpg")];
        }
        let pile_avant = app.historique_state.historique.clone();
        let previous_avant = app.media.previous_batch.clone();

        let _ = app.poser_media(
            0,
            std::path::Path::new("inconnu_recul_test.jpg"),
            false,
            false,
        );

        assert_eq!(
            app.historique_state.historique, pile_avant,
            "recul: la pile RAM ne doit pas etre poussee"
        );
        assert_eq!(
            app.media.previous_batch, previous_avant,
            "recul: previous_batch reste le lot de la derniere rotation"
        );
    }
}
