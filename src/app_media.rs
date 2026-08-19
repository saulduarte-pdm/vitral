//! Application des fonds d'ecran et gestion du cycle de vie des videos.
//!
//! Regroupe les methodes de `App` qui appliquent un media (image ou video) a
//! un ecran, gerent la mise au noir volontaire, pilotent les sessions video
//! (lancement, fin de vie, ban/recyclage) et orchestrent la rotation (lot
//! suivant, lot precedent, rearmement du timer).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::diag;
use crate::favoris;
use crate::i18n::{tr, TrKey};
use crate::mpv_integrite;
use crate::paths::black_image_path;
use crate::plein_ecran;
use crate::rotation::{
    ecrans_du_lot, format_erreurs_lot, image_recyclable, lot_precedent, plan_batch, tirer_existant,
    MAX_TENTATIVES_TIRAGE,
};
use crate::scanner;
use crate::scanner::Playlist;
use crate::shellops;
use crate::video;
use crate::wallpaper;
use crate::workerw;
use crate::{App, ReviewKind};

/// Effet du bannissement sur l'ecran concerne.
///
/// `Remplacer` : pose aussitot un autre media sur l'ecran (necessaire pour
/// une video, puisque `App::ban` tue la session mpv en cours : sans
/// remplacement l'ecran resterait noir). `Laisser` : laisse le fond banni
/// affiche jusqu'a la prochaine rotation, ce qui rend le clic annulable
/// (bannir puis debannir sans perturber l'affichage).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EffetBan {
    Remplacer,
    Laisser,
}

/// Effet a appliquer quand le bannissement est declenche depuis le menu tray,
/// selon la nature du fond courant de l'ecran.
///
/// `App::ban` tue toujours la session mpv du fichier banni : pour une video,
/// ne pas remplacer laisserait l'ecran noir jusqu'a la prochaine rotation.
/// Pour une image, rien ne force un remplacement : `Laisser` rend le
/// bannissement annulable d'un second clic ("Debannir").
pub(crate) fn effet_ban_tray(est_video: bool) -> EffetBan {
    if est_video {
        EffetBan::Remplacer
    } else {
        EffetBan::Laisser
    }
}

/// Calcule l'etat du fond courant de chaque ecran actif, pour composer les
/// libelles du menu tray "Bannir / Debannir" (`crate::tray::ban_specs`).
///
/// Fonction pure (testable sans disque ni `App`). Pour chaque ecran actif,
/// lit `courants[ecran]` : chaine vide ou index hors borne donne un `nom`
/// vide et `deja_banni` a faux. Sinon le nom de fichier est extrait
/// (`file_name`, conversion lossy) et `deja_banni` determine par
/// appartenance a `bannis`.
pub(crate) fn etats_ban_ecrans(
    actifs: &[usize],
    courants: &[PathBuf],
    bannis: &[PathBuf],
) -> Vec<crate::tray::EtatBanEcran> {
    actifs
        .iter()
        .map(|&ecran| {
            let courant = courants.get(ecran);
            let nom = courant
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let deja_banni = courant.is_some_and(|p| bannis.contains(p));
            crate::tray::EtatBanEcran {
                ecran,
                nom,
                deja_banni,
            }
        })
        .collect()
}

/// Calcule l'etat du fond courant de chaque ecran actif, pour composer les
/// libelles du menu tray "Ajouter aux favoris / Retirer des favoris"
/// (`crate::tray::favoris_specs`).
///
/// Fonction pure (testable sans disque ni `App`), calquee sur
/// `etats_ban_ecrans`. Pour chaque ecran actif, lit `courants[ecran]` :
/// chaine vide ou index hors borne donne un `nom` vide et `deja_favori` a
/// faux. Sinon le nom de fichier est extrait (`file_name`, conversion
/// lossy) et `deja_favori` determine via `crate::favoris::est_favori`.
pub(crate) fn etats_favoris_ecrans(
    actifs: &[usize],
    courants: &[PathBuf],
    favoris: &[PathBuf],
) -> Vec<crate::tray::EtatFavoriEcran> {
    actifs
        .iter()
        .map(|&ecran| {
            let courant = courants.get(ecran);
            let nom = courant
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let deja_favori = courant.is_some_and(|p| crate::favoris::est_favori(favoris, p));
            crate::tray::EtatFavoriEcran {
                ecran,
                nom,
                deja_favori,
            }
        })
        .collect()
}

/// Profondeur maximale de l'historique par ecran (lot 4, historique etendu
/// du menu tray). Persiste par source active depuis le chantier historique
/// par profil (voir `src/historique.rs`, `State::historiques`).
pub(crate) const HISTORIQUE_MAX: usize = 5;

/// Insere `chemin` en tete de `hist`, sans duplicat, borne a `max` entrees.
///
/// Fonction pure (testable). Un chemin VIDE marque un ecran noir (convention
/// du projet) et n'entre jamais dans l'historique : rien n'est fait. Si le
/// chemin est deja present ailleurs dans `hist`, il en est d'abord retire
/// (l'historique ne contient jamais de doublon) avant d'etre insere en tete.
/// `hist` est ensuite tronque a `max` entrees.
pub(crate) fn pousser_historique(hist: &mut Vec<PathBuf>, chemin: &Path, max: usize) {
    if chemin.as_os_str().is_empty() {
        return;
    }
    hist.retain(|p| p != chemin);
    hist.insert(0, chemin.to_path_buf());
    hist.truncate(max);
}

/// Decide si l'entree `chemin` doit etre retiree de l'historique d'un ecran
/// avant d'etre reposee depuis le sous-menu tray "Fond precedent" etendu
/// (`App::action_historique`).
///
/// Fonction pure (testable), acces disque injecte via `existe` -- meme style
/// que `amorce::lot_utilisable`. Vrai si le fichier n'existe plus (supprime
/// ou deplace depuis la derniere rotation) : dans ce cas l'entree ne doit pas
/// etre reposee.
pub(crate) fn historique_entree_disparue(chemin: &Path, existe: &impl Fn(&Path) -> bool) -> bool {
    !existe(chemin)
}

/// Calcule l'historique par ecran attendu pour composer les sous-menus tray
/// "Fond precedent" etendus (`crate::tray::historique_specs`).
///
/// Fonction pure (testable sans disque ni `App`), calquee sur
/// `etats_ban_ecrans`. Pour chaque ecran actif, produit une entree avec la
/// liste des medias connus dans `historique[ecran]` (vide si l'ecran n'a pas
/// encore d'historique ou depasse la longueur du vecteur). Chaque media porte
/// en plus son etat de favori (`favoris::est_favori`, sur `favoris`) et son
/// etat de bannissement (meme regle que `etats_ban_ecrans` : appartenance a
/// `bannis`) -- necessaires pour que `Tray::set_historique` compose le
/// sous-menu d'actions de chaque entree (Ajouter/Retirer des favoris,
/// Bannir/Debannir).
pub(crate) fn etats_historique(
    actifs: &[usize],
    historique: &[Vec<PathBuf>],
    favoris: &[PathBuf],
    bannis: &[PathBuf],
) -> Vec<crate::tray::EntreeHistorique> {
    actifs
        .iter()
        .map(|&ecran| {
            let medias = historique
                .get(ecran)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|chemin| {
                    let deja_favori = crate::favoris::est_favori(favoris, &chemin);
                    let deja_banni = bannis.contains(&chemin);
                    crate::tray::MediaHistorique {
                        chemin,
                        deja_favori,
                        deja_banni,
                    }
                })
                .collect();
            crate::tray::EntreeHistorique { ecran, medias }
        })
        .collect()
}

/// Decision d'action pour `App::basculer_ban_ecran`, selon l'etat du fond
/// courant de l'ecran cible.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ActionBan {
    /// Aucun fond courant sur cet ecran : rien a bannir/debannir.
    Rien,
    Bannir(EffetBan),
    Debannir,
}

/// Fonction pure (testable) : determine l'action a executer pour le clic sur
/// l'item de menu tray "Bannir / Debannir" d'un ecran.
///
/// `courant` : chemin du fond actuellement affiche sur l'ecran cible (`None`
/// ou chemin vide si l'ecran n'affiche rien). `deja_banni` : appartenance de
/// ce chemin a `config.banned`. `est_video` : nature du fichier, utilisee
/// uniquement pour choisir l'effet du bannissement via `effet_ban_tray`.
///
/// Regles : chemin absent ou vide -> `Rien` ; deja banni -> `Debannir` ;
/// sinon `Bannir(effet_ban_tray(est_video))`.
pub(crate) fn decider_action_ban(
    courant: Option<&Path>,
    deja_banni: bool,
    est_video: bool,
) -> ActionBan {
    let Some(chemin) = courant else {
        return ActionBan::Rien;
    };
    if chemin.as_os_str().is_empty() {
        return ActionBan::Rien;
    }
    if deja_banni {
        return ActionBan::Debannir;
    }
    ActionBan::Bannir(effet_ban_tray(est_video))
}

impl App {
    /// Tue toutes les sessions video actives (mpv + fenetre hote).
    /// Utilisee pour : pause, quit, Fond suivant global, ecran noir global.
    ///
    /// Deux phases pour que les ecrans basculent ensemble : TerminateProcess
    /// est d'abord envoye a TOUS les mpv (sans attendre), puis chaque session
    /// est attendue et son hote detruit. Les arrets mpv se recouvrent au lieu
    /// de s'enchainer, les hotes tombent quasi simultanement.
    pub(crate) fn kill_all_videos(&mut self) {
        for v in self.media.videos.iter_mut() {
            v.terminate();
        }
        for mut v in self.media.videos.drain(..) {
            v.kill();
        }
    }

    /// Un ecran est utilisable pour la rotation s'il est connecte/allume
    /// (verification COM du shell) ET non exclu manuellement par
    /// l'utilisateur via `config.disabled_screens`.
    pub(crate) fn ecran_utilisable(&self, i: usize) -> bool {
        wallpaper::monitor_connected(&self.media.dw, i as u32)
            && !self.config.disabled_screens.contains(&i)
    }

    /// Point d'entree UNIQUE pour marquer un media comme vu : centralise la
    /// garde du mode favoris (`favoris::doit_marquer_vu`). En mode favoris,
    /// n'inscrit rien -- jouer les favoris ne doit pas consommer la
    /// progression du profil reel (voir `src/favoris.rs`).
    pub(crate) fn marquer_vu(&mut self, chemin: &Path) {
        if favoris::doit_marquer_vu(self.config.favoris_actif) {
            self.media.seen.insert(chemin.to_path_buf());
        }
    }

    /// Tue la session video sur l'ecran `screen` si elle existe.
    /// Utilisee pour : ban et recyclage d'une video sur un ecran precis.
    /// Note : swap_remove est utilise pour l'efficacite ; l'ordre du Vec n'est
    /// pas significatif.
    pub(crate) fn kill_video_on_screen(&mut self, screen: usize) {
        if let Some(pos) = self.media.videos.iter().position(|v| v.screen == screen) {
            let mut session = self.media.videos.swap_remove(pos);
            session.kill();
        }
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
    /// pose (initiale ou rejouee) peut faire remonter un `SetError`.
    pub(crate) fn poser_fond(
        &mut self,
        ecran: u32,
        chemin: &Path,
    ) -> Result<(), wallpaper::SetError> {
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
            return Ok(());
        }

        diag::log(&format!(
            "set_wallpaper sans effet ecran {ecran}: recreation de l'instance IDesktopWallpaper"
        ));
        match wallpaper::create_desktop_wallpaper() {
            Ok((dw, monitor_count)) => {
                self.media.dw = dw;
                self.media.monitor_count = monitor_count;
                wallpaper::set_wallpaper(&self.media.dw, ecran, chemin)
            }
            Err(e) => {
                diag::log(&format!(
                    "recreation IDesktopWallpaper echouee ecran {ecran}: {e}"
                ));
                Ok(())
            }
        }
    }

    /// Enregistre `ancien` comme fond precedent de `ecran`, en tenant a jour
    /// EN MEME TEMPS `previous_batch` (pour "Fond precedent") et `historique`
    /// (pour le sous-menu tray etendu, lot 4). Point d'entree UNIQUE de ces
    /// deux ecritures : tout code qui vient d'evincer `current_batch[ecran]`
    /// doit passer par ici plutot que d'ecrire `previous_batch` directement.
    ///
    /// Meme garde de borne qu'avant l'extraction pour `previous_batch`
    /// (comportement strictement inchange) : rien n'est ecrit si `ecran` est
    /// hors des limites actuelles du vecteur.
    pub(crate) fn enregistrer_precedent(&mut self, ecran: usize, ancien: PathBuf) {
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
    pub(crate) fn blacken_screens(&mut self, ecrans: &[usize]) {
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
                let old = std::mem::replace(&mut self.media.current_batch[ecran], PathBuf::new());
                self.enregistrer_precedent(ecran, old);
            }
        }
    }

    /// Sert les ecrans affames (aucun media tirable de la playlist ce tick, par
    /// exemple pendant une longue video qui a mis `slots_video` a zero) en
    /// recyclant une image DEJA VUE de la bibliotheque, plutot que de les
    /// laisser passer au noir.
    ///
    /// Ne touche ni au tirage ni au curseur de la playlist : ce n'est pas une
    /// rotation, seulement un rattrapage visuel le temps que le cycle normal
    /// reprenne. Pour chaque ecran de `ecrans`, dans l'ordre :
    /// - les candidats sont les images de `self.media.folder_images` (aplati), hors
    ///   `config.banned` et `unreadable` ;
    /// - les exclusions sont les chemins deja affiches dans `current_batch`
    ///   (hors entrees vides qui marquent un ecran deja noir), pour ne pas
    ///   reposer ce qui est deja a l'ecran ni dupliquer une meme image sur
    ///   deux ecrans dans le meme appel ;
    /// - si une image est trouvee, elle est appliquee via `apply_media_on`
    ///   (le succes est compte uniquement si `apply_media_on` ne renvoie pas
    ///   d'erreur).
    ///
    /// Les ecrans non servis sont regroupes et passes a `blacken_screens` en
    /// dernier recours, exactement comme avant ce correctif. Renvoie le
    /// nombre d'ecrans effectivement servis par recyclage.
    fn servir_ecrans_affames(&mut self, ecrans: &[usize]) -> usize {
        // Sortie immediate sans aucun ecran a servir : c'est le cas de la
        // TRES grande majorite des ticks (lot complet). Sans cette garde, on
        // reconstruirait la liste des candidats -- des dizaines de milliers de
        // chemins clones -- et on ecrirait une ligne de journal a chaque tick
        // pour ne rien faire.
        if ecrans.is_empty() {
            return 0;
        }
        // Bannis indexes en table de hachage : la liste des candidats peut
        // compter des dizaines de milliers d'images, et une recherche
        // lineaire dans le Vec des bannis pour chacune d'elles couterait des
        // millions de comparaisons de chemins a chaque tick affame, sur le
        // thread qui peint l'interface.
        let bannis: std::collections::HashSet<&Path> =
            self.config.banned.iter().map(|p| p.as_path()).collect();
        let illisibles = &self.media.unreadable;
        let candidats: Vec<PathBuf> = self
            .media
            .folder_images
            .iter()
            .flatten()
            .filter(|p| !bannis.contains(p.as_path()) && !illisibles.contains(*p))
            .cloned()
            .collect();

        let mut deja_recycles: Vec<PathBuf> = Vec::new();
        let mut affames: Vec<usize> = Vec::new();
        let mut servis = 0usize;

        for &ecran in ecrans {
            let mut exclues: Vec<PathBuf> = self
                .media
                .current_batch
                .iter()
                .filter(|p| !p.as_os_str().is_empty())
                .cloned()
                .collect();
            exclues.extend(deja_recycles.iter().cloned());

            let mut choisir = |n: usize| rand::random_range(0..n);
            let choix = image_recyclable(&candidats, &exclues, &scanner::is_video, &mut choisir);

            match choix {
                Some(image) => {
                    if self.apply_media_on(ecran, &image).is_none() {
                        servis += 1;
                        deja_recycles.push(image);
                    } else {
                        affames.push(ecran);
                    }
                }
                None => affames.push(ecran),
            }
        }

        let noircis = affames.len();
        if !affames.is_empty() {
            self.blacken_screens(&affames);
        }
        diag::log(&format!(
            "recyclage: {servis} ecran(s) servis, {noircis} au noir"
        ));
        servis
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
        for ecran in 0..self.media.monitor_count as usize {
            if ecran < self.media.current_batch.len() {
                let old = std::mem::replace(&mut self.media.current_batch[ecran], PathBuf::new());
                self.enregistrer_precedent(ecran, old);
            }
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
        if scanner::is_video(chemin) {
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
            // Lancer la video via mpv + WorkerW.
            let mpv = video::mpv_path();
            // Verification d'integrite de mpv.exe (P4) : declenchee une seule
            // fois par execution, au premier lancement video, dans un thread
            // de fond. Ne bloque jamais le lancement de la video : le thread
            // est lance puis on continue immediatement sans attendre son
            // resultat.
            if let Some(mpv_exe) = &mpv {
                if !self.media.integrite_mpv_lancee {
                    self.media.integrite_mpv_lancee = true;
                    let partage = self.media.integrite_mpv.clone();
                    let chemin_mpv = mpv_exe.clone();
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
            }
            let t = std::time::Instant::now();
            let rect = wallpaper::monitor_rect(&self.media.dw, ecran as u32);
            diag::compter("monitor_rect", t);
            match (mpv, rect) {
                (Some(mpv_exe), Ok(rect)) => {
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
                            let spawn_res =
                                video::VideoSession::spawn(&mpv_exe, chemin, host, ecran, duree);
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
                                        self.enregistrer_precedent(ecran, old);
                                    }
                                    None
                                }
                                Err(e) => {
                                    workerw::destroy_host(host);
                                    let msg = format!(
                                        "{}{e}",
                                        tr(self.lang, TrKey::PrefixeLancementMpvEchoue)
                                    );
                                    diag::log(&format!("video echec ecran {ecran}: {msg}"));
                                    Some(msg)
                                }
                            }
                        }
                        Err(e) => {
                            let msg = format!("{}{e}", tr(self.lang, TrKey::PrefixeWorkerWEchoue));
                            diag::log(&format!("video echec ecran {ecran}: {msg}"));
                            Some(msg)
                        }
                    }
                }
                (None, _) => {
                    self.media.unreadable.insert(chemin.to_path_buf());
                    let msg = tr(self.lang, TrKey::ErreurMpvIntrouvable);
                    diag::log(&format!("video echec ecran {ecran}: {msg}"));
                    Some(msg.into())
                }
                (_, Err(e)) => {
                    let msg = format!("{}{e}", tr(self.lang, TrKey::PrefixeMonitorRectEchoue));
                    diag::log(&format!("video echec ecran {ecran}: {msg}"));
                    Some(msg)
                }
            }
        } else {
            // Appliquer une image via IDesktopWallpaper (comportement existant inchange).
            match self.poser_fond(ecran as u32, chemin) {
                Ok(()) => {
                    self.marquer_vu(chemin);
                    self.media.folder_infos_dirty = true;
                    if ecran < self.media.current_batch.len() {
                        let old = std::mem::replace(
                            &mut self.media.current_batch[ecran],
                            chemin.to_path_buf(),
                        );
                        self.enregistrer_precedent(ecran, old);
                    }
                    None
                }
                Err(wallpaper::SetError::Image(e)) => {
                    self.media.unreadable.insert(chemin.to_path_buf());
                    Some(e.to_string())
                }
                Err(wallpaper::SetError::Monitor(e)) => Some(e.to_string()),
            }
        }
    }

    /// Applique un batch de media (images et videos) immediatement, sur tous
    /// les ecrans libres.
    pub(crate) fn apply_next(&mut self) {
        self.apply_batch_on(None);
    }

    /// Redonne une duree pleine au timer de rotation (nouveau media = nouvel
    /// intervalle complet, y compris apres un "Fond suivant" manuel).
    pub(crate) fn rearm_timer(&mut self) {
        self.rotation.next_tick = Instant::now() + Duration::from_secs(self.config.interval_secs);
    }

    /// Bascule pause/reprise du menu tray et du raccourci clavier associe.
    ///
    /// Une pause n'est pas un arret : `running` reste vrai (l'application est
    /// toujours en rotation, simplement suspendue), c'est `pause_reste` qui
    /// porte l'etat. Mettre en pause quand la rotation est deja arretee n'a
    /// aucun sens : l'action est alors ignoree.
    pub(crate) fn basculer_pause(&mut self) {
        if !self.rotation.running {
            diag::log("pause ignoree: rotation arretee");
            return;
        }
        match self.rotation.pause_reste.take() {
            Some(reste) => {
                // Reprise : le minuteur repart pour le temps qui restait, pas
                // pour un intervalle complet.
                self.rotation.next_tick = Instant::now() + reste;
                // Une session dont l'ecran est gele par la pause SELECTIVE
                // plein ecran reste en pause : la degeler ici la ferait
                // repartir le temps d'une frame, jusqu'a ce que la
                // reconciliation d'`update` la regele (video qui sursaute).
                for v in &self.media.videos {
                    if !plein_ecran::doit_pauser_ecran(
                        self.config.pause_plein_ecran,
                        self.rotation.ecran_plein_ecran,
                        v.screen,
                    ) {
                        v.set_pause(false);
                    }
                }
                diag::log("pause=false cause=tray/hotkey pause");
            }
            None => {
                self.rotation.pause_reste = Some(
                    self.rotation
                        .next_tick
                        .saturating_duration_since(Instant::now()),
                );
                for v in &self.media.videos {
                    v.set_pause(true);
                }
                diag::log("pause=true cause=tray/hotkey pause");
            }
        }
    }

    /// Annule une pause en cours sans toucher au minuteur (l'appelant le
    /// rearme lui-meme). Idempotente : sans effet si aucune pause n'est en
    /// cours.
    ///
    /// A appeler avant de poser un nouveau lot (Fond suivant/precedent,
    /// Demarrer/Arreter) : ces actions rearment le minuteur elles-memes, si
    /// l'etat de pause survivait le minuteur resterait gele alors que la
    /// nouvelle video tournerait, malgre l'utilisateur qui se croit en pause.
    pub(crate) fn sortir_de_pause(&mut self) {
        if self.rotation.pause_reste.take().is_some() {
            // Seules les sessions reellement en pause recoivent la commande :
            // les autres (video lancee juste avant l'appel) sont deja en
            // lecture, leur envoyer set_pause(false) serait un aller-retour
            // IPC inutile. Meme garde que `basculer_pause` pour la pause
            // SELECTIVE plein ecran : un ecran gele le reste.
            let option_pause = self.config.pause_plein_ecran;
            let ecran_gele = self.rotation.ecran_plein_ecran;
            for v in self
                .media
                .videos
                .iter()
                .filter(|v| v.en_pause())
                .filter(|v| !plein_ecran::doit_pauser_ecran(option_pause, ecran_gele, v.screen))
            {
                v.set_pause(false);
            }
        }
    }

    /// Applique un batch de media sur les ecrans libres, eventuellement
    /// restreints a `restrict` (remplacement immediat en fin de video).
    ///
    /// P4 partiel : l'ecran portant une video encore active est exclu du lot.
    /// A la fin de la video (finished_success), l'ecran repasse a un media ;
    /// une sortie de mpv en erreur rapide marque la video unreadable.
    pub(crate) fn apply_batch_on(&mut self, restrict: Option<&[usize]>) {
        // Instrumentation de la phase 1 du chantier
        // docs/specs/2026-08-15-latence-demarrage-thread-ui.md : mesure la
        // repartition du cout du gel de l'interface au clic sur "Demarrer".
        diag::mesure_reinit();
        let t_total = std::time::Instant::now();

        // La topologie d'affichage a pu changer depuis le lancement (ecran
        // rallume/rebranche) : on relit le nombre de moniteurs a chaque rotation
        // plutot que de se fier au compte fige au demarrage.
        let t = std::time::Instant::now();
        let n_res = wallpaper::monitor_count(&self.media.dw);
        diag::compter("monitor_count", t);
        if let Ok(n) = n_res {
            self.media.monitor_count = n;
        }

        // Redimensionner current_batch, previous_batch et historique si monitor_count a change.
        let n = self.media.monitor_count as usize;
        if self.media.current_batch.len() != n {
            self.media.current_batch.resize(n, PathBuf::new());
        }
        if self.media.previous_batch.len() != n {
            self.media.previous_batch.resize(n, PathBuf::new());
        }
        if self.historique_state.historique.len() != n {
            self.historique_state.historique.resize(n, Vec::new());
        }

        // Extraire les sessions terminees SANS les detruire : leur fenetre
        // hote doit rester visible jusqu'a ce que le nouveau fond soit pose
        // derriere elle, sinon l'ancienne image de l'ecran serait revelee
        // (avec le fondu Windows) le temps du remplacement. Les hotes sont
        // detruits par le drop de `terminees` en sortie de fonction, une
        // fois le lot applique.
        let mut terminees: Vec<video::VideoSession> = Vec::new();
        let mut i = 0;
        while i < self.media.videos.len() {
            if self.media.videos[i].finished_success().is_some() {
                terminees.push(self.media.videos.swap_remove(i));
            } else {
                i += 1;
            }
        }
        let mut video_illisible: Option<String> = None;
        for v in &mut terminees {
            // try_wait met le statut en cache : ce second appel est fiable.
            let succes = v.finished_success().unwrap_or(false);
            if video::failed_fast(succes, v.elapsed()) {
                self.media.unreadable.insert(v.path.clone());
                self.persist_state();
                let nom = v
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| v.path.display().to_string());
                video_illisible = Some(format!(
                    "{}{nom}",
                    tr(self.lang, TrKey::PrefixeVideoIllisible)
                ));
            }
        }

        // Les ecrans portant une video encore active sont exclus du lot de ce tick.
        let ecrans_video: std::collections::HashSet<usize> =
            self.media.videos.iter().map(|v| v.screen).collect();
        let mut screens = ecrans_du_lot(n, &ecrans_video, restrict);
        // Les moniteurs debranches/eteints restent comptes par le shell mais
        // n'ont plus de rectangle : les sauter sans message d'erreur. Les
        // ecrans exclus manuellement (disabled_screens) sont ecartes de meme.
        screens.retain(|&e| self.ecran_utilisable(e));

        // Pause selective plein ecran (docs/specs/2026-07-25-pause-selective-
        // plein-ecran.md, lot 7b) : le filtre est ICI, et non dans
        // `ecran_utilisable`, car cette derniere a six appelants dont des
        // ACTIONS MANUELLES (reposer un fond depuis l'historique, Fond
        // precedent) et des panneaux d'interface -- y glisser la pause
        // selective empecherait l'utilisateur d'agir a la main sur un ecran
        // pendant qu'un jeu y est en plein ecran. Seule la rotation
        // AUTOMATIQUE (ce chemin) doit respecter le gel.
        //
        // `geles_avant` retient le nombre d'ecrans candidats avant ce
        // filtre : sert plus bas a distinguer un lot vide cause par un
        // vrai epuisement de playlist (qui doit arreter/noircir) d'un lot
        // vide cause uniquement par le gel d'ecran(s) en plein ecran (qui ne
        // doit ni arreter la rotation ni noircir l'ecran fige, voir plus
        // bas).
        let geles_avant = screens.len();
        screens.retain(|&e| {
            !plein_ecran::doit_pauser_ecran(
                self.config.pause_plein_ecran,
                self.rotation.ecran_plein_ecran,
                e,
            )
        });
        let geles_par_pause_selective = screens.len() < geles_avant;

        if self.media.playlist.is_none() {
            diag::log_mesures("apply_batch", t_total.elapsed().as_micros());
            return;
        }

        // Mode favoris : une playlist epuisee est rechargee depuis la liste
        // globale des favoris au lieu d'arreter la rotation (voir
        // favoris::doit_recharger). Fait AVANT le tirage plutot que dans la
        // branche "lot vide" ci-dessous : evite toute recursion, et
        // l'epuisement n'est ainsi jamais visible de l'utilisateur.
        // `recharge_favoris_vide` retient si la source rechargee etait vide,
        // seul cas ou le statut "lot vide" doit parler de favoris plutot que
        // de stock epuise (voir plus bas).
        let epuisee_avant_tirage = self
            .media
            .playlist
            .as_ref()
            .map(|p| p.is_exhausted())
            .unwrap_or(true);
        let mut recharge_favoris_vide = false;
        if favoris::doit_recharger(self.config.favoris_actif, epuisee_avant_tirage) {
            let source = favoris::source_playlist(
                &self.state.favoris,
                &self.config.banned,
                &self.media.unreadable,
                &|p: &Path| p.exists(),
            );
            recharge_favoris_vide = source.is_empty();
            diag::log(&format!(
                "mode favoris: playlist epuisee, rechargement ({} favoris retenus)",
                source.len()
            ));
            self.media.playlist = Some(Playlist::new(source));
        }

        let slots_video = if self.config.multi_videos {
            screens.len()
        } else if self.media.videos.is_empty() {
            1
        } else {
            0
        };

        let t = std::time::Instant::now();
        let lot = {
            // Emprunt mutable de la playlist limite a ce bloc.
            let playlist_ref = self.media.playlist.as_mut().unwrap();
            let mut draw = |accepte_video: bool| -> Option<PathBuf> {
                // Predicat bon marche : ne teste que le type de media, jamais
                // le disque (la playlist peut contenir des dizaines de
                // milliers d'entrees). L'existence n'est verifiee que sur le
                // seul chemin retenu, ci-dessous via tirer_existant.
                let predicat = |p: &Path| accepte_video || !scanner::is_video(p);
                let mut tirage_brut =
                    || -> Option<PathBuf> { playlist_ref.next_matching(&predicat) };
                let existe = |p: &Path| p.exists();
                let mut disparu = |p: &Path| {
                    diag::log(&format!(
                        "fichier disparu retire du tirage: {}",
                        p.display()
                    ))
                };
                tirer_existant(
                    &mut tirage_brut,
                    &existe,
                    &mut disparu,
                    MAX_TENTATIVES_TIRAGE,
                )
            };
            plan_batch(&mut draw, &scanner::is_video, &screens, slots_video)
        };
        diag::compter("plan_batch", t);

        // Lot vide :
        // - playlist epuisee et aucune video en cours -> ecran noir global + arret.
        // - video active -> les ecrans sans media passent au noir (pas de gel
        //   sur la derniere image) et la rotation continue d'attendre la fin
        //   de la video.
        if lot.is_empty() {
            let epuisee = self
                .media
                .playlist
                .as_ref()
                .map(|p| p.is_exhausted())
                .unwrap_or(true);
            let videos_actives = !self.media.videos.is_empty();
            diag::log(&format!(
                "lot vide: epuisee={epuisee} videos_actives={videos_actives} geles_par_pause_selective={geles_par_pause_selective}"
            ));
            // Un ecran gele par la pause selective plein ecran (decision B de
            // la spec) doit rester FIGE sur son fond courant, jamais noirci :
            // `blacken_all_screens` pose le noir GLOBALEMENT (tous les
            // moniteurs, identifiant NULL) et le toucherait donc aussi. Si le
            // gel a contribue a vider `screens` a ce tick, on saute la
            // branche d'arret/noircissement global meme si la playlist est
            // par ailleurs epuisee : la rotation reprendra d'elle-meme (le
            // minuteur est rearme par l'appelant quel que soit le chemin pris
            // ici) des que la sortie du plein ecran libere l'ecran gele.
            if epuisee && self.media.videos.is_empty() && !geles_par_pause_selective {
                self.blacken_all_screens();
                self.rotation.running = false;
                diag::log("running=false cause=epuisement");
                self.status = if recharge_favoris_vide {
                    tr(self.lang, TrKey::StatutAucunFavori).to_owned()
                } else {
                    tr(self.lang, TrKey::StatutStockEpuise).to_owned()
                };
            } else if !self.media.videos.is_empty() && !screens.is_empty() {
                // Des ecrans attendaient un media mais aucun n'a pu etre tire.
                // NB : si tous les ecrans portent deja une video, `screens` est
                // vide et on ne touche pas au statut (rien n'a ete demande).
                // Recyclage d'abord (rejoue une image deja vue) : le noir n'est
                // plus que le dernier recours, gere par servir_ecrans_affames.
                let servis = self.servir_ecrans_affames(&screens);
                self.status = if servis > 0 {
                    tr(self.lang, TrKey::StatutImagesRecyclees).to_owned()
                } else if epuisee {
                    tr(self.lang, TrKey::StatutPlusImagesStock).to_owned()
                } else {
                    tr(self.lang, TrKey::StatutSeulesVideosRestent).to_owned()
                };
            }
            diag::log_mesures("apply_batch", t_total.elapsed().as_micros());
            return;
        }

        // Appliquer le lot : images via IDesktopWallpaper, video via mpv+WorkerW.
        let mut last_err: Option<String> = None;
        let mut nb_echecs = 0usize;
        let seen_before = self.media.seen.len();
        let unreadable_before = self.media.unreadable.len();

        for (ecran, chemin) in &lot {
            if let Some(err) = self.apply_media_on(*ecran, chemin) {
                nb_echecs += 1;
                let nom = chemin
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| chemin.display().to_string());
                last_err = Some(format!(
                    "{}{} ({nom}) : {err}",
                    tr(self.lang, TrKey::ErreurEcranPrefixe),
                    ecran + 1
                ));
            }
        }

        // Ecrans demandes mais sans media ce tick (lot partiel a l'epuisement) :
        // recyclage d'une image deja vue d'abord, noir seulement en dernier
        // recours (voir servir_ecrans_affames).
        let sans_media: Vec<usize> = screens
            .iter()
            .copied()
            .filter(|e| !lot.iter().any(|(ecran, _)| ecran == e))
            .collect();
        let t = std::time::Instant::now();
        self.servir_ecrans_affames(&sans_media);
        diag::compter("recyclage", t);

        // Ceinture de securite APRES avoir pose le lot : si le bureau a ete
        // laisse desactive (Enable(false) d'une ancienne version ou crash),
        // le reactiver revele directement les nouvelles images. Idempotent,
        // et jamais atteint par un simple Rafraichir (qui n'applique rien).
        let t = std::time::Instant::now();
        let _ = wallpaper::restore_wallpaper(&self.media.dw);
        diag::compter("restore_wallpaper", t);

        // Re-affirmer immediatement le z-order des fenetres video : chaque
        // set_wallpaper ci-dessus peut faire recreer le WorkerW du fond
        // au-dessus d'elles (le reveil a 250 ms de update couvre le reste).
        let t = std::time::Instant::now();
        for v in &self.media.videos {
            v.raise();
        }
        diag::compter("raise", t);

        // En mode favoris, `seen` ne bouge jamais (voir `marquer_vu`) : sans le
        // troisieme terme, `persist_state` ne serait plus appelee a chaque
        // rotation et l'AMORCE persistee (les prochains medias poses au
        // demarrage sans attendre le scan, voir src/amorce.rs) resterait figee
        // sur le profil reel. Le lancement suivant poserait donc des fonds
        // etrangers aux favoris avant de les remplacer. Le quatrieme terme
        // couvre l'historique : il peut changer (recyclage d'une image deja
        // vue) sans que `seen` ni `unreadable` ne bougent.
        if self.media.seen.len() != seen_before
            || self.media.unreadable.len() != unreadable_before
            || self.config.favoris_actif
            || self.historique_state.historique_dirty
        {
            self.persist_state();
        }

        diag::log(&format!(
            "lot applique: {} ecran(s) [restrict={:?}]",
            lot.len(),
            restrict
        ));

        self.status = if let Some(dernier) = last_err {
            format_erreurs_lot(nb_echecs, &dernier, self.lang)
        } else if let Some(msg) = video_illisible {
            msg
        } else if self
            .media
            .playlist
            .as_ref()
            .map(|p| p.is_exhausted())
            .unwrap_or(true)
            && self.media.videos.is_empty()
        {
            tr(self.lang, TrKey::StatutDernieresImages).to_owned()
        } else {
            tr(self.lang, TrKey::StatutFondsAppliques).to_owned()
        };

        diag::log_mesures("apply_batch", t_total.elapsed().as_micros());
    }

    /// Tire une nouvelle image (pas une video) pour l'ecran `i` et l'applique.
    /// Les videos rencontrees sont laissees en place dans la playlist (elles
    /// restent tirables plus tard, aucun push_back). Marque l'image vue et
    /// persiste l'historique. Sans image disponible, ne fait rien.
    pub(crate) fn replace_on_screen(&mut self, i: usize) {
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
            Ok(()) => {
                // Basculer l'ancienne valeur dans previous_batch/historique
                // avant d'ecrire la nouvelle, via enregistrer_precedent
                // (meme point d'entree que apply_media_on et blacken_screens).
                if i < self.media.current_batch.len() {
                    let old = std::mem::replace(&mut self.media.current_batch[i], path.clone());
                    self.enregistrer_precedent(i, old);
                }
                self.marquer_vu(&path);
                self.media.folder_infos_dirty = true;
            }
            Err(wallpaper::SetError::Image(_)) => {
                self.media.unreadable.insert(path);
            }
            Err(wallpaper::SetError::Monitor(_)) => {
                // Topologie transitoire : l'image n'est ni vue ni exclue.
            }
        }
        self.persist_state();
    }

    /// Fond suivant : zappe aussi la video en cours (tuer mpv rend
    /// l'ecran video disponible pour le lot qui suit), puis rearme le timer.
    pub(crate) fn action_next(&mut self) {
        diag::log("action: fond suivant");
        self.sortir_de_pause();
        self.kill_all_videos();
        self.apply_next();
        self.rearm_timer();
    }

    /// Fond precedent : re-applique le lot precedent puis rearme le timer.
    pub(crate) fn action_previous(&mut self) {
        diag::log("action: fond precedent");
        self.sortir_de_pause();
        self.apply_previous();
        self.rearm_timer();
    }

    /// Re-applique le lot precedent (images et videos) sur les ecrans.
    ///
    /// La tenue current/previous par ecran dans apply_media_on rend l'action
    /// reversible : un second appui a "Fond precedent" re-applique ce qui etait
    /// affiche avant le premier appui, revenant ainsi au lot d'origine.
    pub(crate) fn apply_previous(&mut self) {
        let mut lot = lot_precedent(&self.media.previous_batch);
        // Meme filtre que la rotation : un moniteur debranche/eteint ou un
        // ecran exclu manuellement est saute sans message d'erreur.
        lot.retain(|(ecran, _)| self.ecran_utilisable(*ecran));
        if lot.is_empty() {
            self.status = tr(self.lang, TrKey::StatutAucunFondPrecedent).to_owned();
            return;
        }
        self.kill_all_videos();
        let seen_before = self.media.seen.len();
        let unreadable_before = self.media.unreadable.len();
        let mut last_err: Option<String> = None;
        let mut nb_echecs = 0usize;
        for (ecran, chemin) in lot {
            if let Some(err) = self.apply_media_on(ecran, &chemin) {
                nb_echecs += 1;
                let nom = chemin
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| chemin.display().to_string());
                last_err = Some(format!(
                    "{}{} ({nom}) : {err}",
                    tr(self.lang, TrKey::ErreurEcranPrefixe),
                    ecran + 1
                ));
            }
        }
        // Re-affirmer le z-order des fenetres video.
        for v in &self.media.videos {
            v.raise();
        }
        if self.media.seen.len() != seen_before || self.media.unreadable.len() != unreadable_before
        {
            self.persist_state();
        }
        self.status = if let Some(dernier) = last_err {
            format_erreurs_lot(nb_echecs, &dernier, self.lang)
        } else {
            tr(self.lang, TrKey::StatutFondsPrecedentsReappliques).to_owned()
        };
    }

    /// Repose un media de l'historique sur `ecran`, sur clic d'un enfant de
    /// sous-menu tray "Fond precedent" etendu
    /// (`tray::TrayAction::Historique`).
    ///
    /// Meme sortie de pause en tete qu'`action_next`/`action_previous` : une
    /// pause en cours ne doit pas laisser le minuteur gele derriere le
    /// nouveau fond. Ne fait rien si l'ecran n'est pas utilisable (connecte
    /// ET non exclu manuellement). Si `chemin` n'existe plus sur le disque
    /// (`historique_entree_disparue`), il est retire de `self.historique[ecran]`
    /// et rien n'est pose. Sinon pose le media via `apply_media_on` (qui tient
    /// deja `current_batch`/`previous_batch`/`historique` via
    /// `enregistrer_precedent`), re-affirme le z-order des fenetres video
    /// comme `apply_previous`, puis rearme le minuteur.
    pub(crate) fn action_historique(&mut self, ecran: usize, chemin: &Path) {
        diag::log(&format!(
            "action: historique ecran {ecran} chemin={}",
            chemin.display()
        ));
        self.sortir_de_pause();
        if !self.ecran_utilisable(ecran) {
            diag::log(&format!(
                "tray historique ignore: ecran {ecran} indisponible"
            ));
            self.status = tr(self.lang, TrKey::StatutHistoriqueEcranIndisponible).to_owned();
            return;
        }
        if historique_entree_disparue(chemin, &|p: &Path| p.exists()) {
            if let Some(hist) = self.historique_state.historique.get_mut(ecran) {
                hist.retain(|p| p != chemin);
            }
            let nom = chemin
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| chemin.display().to_string());
            self.status = format!(
                "{}{nom}",
                tr(self.lang, TrKey::PrefixeHistoriqueFichierDisparu)
            );
            return;
        }
        // Liberer l'ecran de sa video en cours AVANT de poser : apply_media_on
        // ne tue aucune session (c'est pour cela qu'apply_previous appelle
        // kill_all_videos avant sa boucle). Sans cela, poser une image
        // laisserait la fenetre mpv devant -- rien de visible ne changerait --
        // et poser une video superposerait deux sessions sur le meme ecran.
        // Ciblage par ecran : les videos des AUTRES ecrans ne sont pas touchees,
        // l'action ne concerne qu'un ecran.
        self.kill_video_on_screen(ecran);
        let last_err = self.apply_media_on(ecran, chemin).map(|err| {
            let nom = chemin
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| chemin.display().to_string());
            format!(
                "{}{} ({nom}) : {err}",
                tr(self.lang, TrKey::ErreurEcranPrefixe),
                ecran + 1
            )
        });
        // Re-affirmer le z-order des fenetres video, meme motif qu'apply_previous.
        for v in &self.media.videos {
            v.raise();
        }
        self.status = if let Some(err) = last_err {
            err
        } else {
            tr(self.lang, TrKey::StatutFondsAppliques).to_owned()
        };
        self.rearm_timer();
    }

    /// Bannit `path` (exclu durablement, fichier intact).
    pub(crate) fn ban(&mut self, path: PathBuf, screen: usize, effet: EffetBan) {
        // Si la video en cours de lecture est celle qu'on bannit, la tuer d'abord.
        if let Some(pos) = self.media.videos.iter().position(|v| v.path == path) {
            let ecran = self.media.videos[pos].screen;
            self.kill_video_on_screen(ecran);
        }
        if !self.config.banned.contains(&path) {
            self.config.banned.push(path.clone());
            self.persist();
        }
        self.media.seen.remove(&path);
        self.media.folder_infos_dirty = true;
        if let Some(pl) = self.media.playlist.as_mut() {
            pl.remove(&path);
        }
        if effet == EffetBan::Remplacer {
            self.replace_on_screen(screen);
        } else {
            self.persist_state();
        }
        self.status = tr(self.lang, TrKey::StatutImageBannie).to_owned();
    }

    /// Debannit `path` (le retire de la liste des bannissements) si elle y
    /// figure. Sans effet si elle n'y figure pas (pas de persist, pas de
    /// refresh). Chemin reproduit du bouton Debannir des Parametres
    /// (`src/ui_parametres.rs`), avec en plus `folder_infos_dirty` pour que
    /// le fichier redevienne eligible a la rotation des le prochain scan.
    pub(crate) fn debannir(&mut self, path: &Path) {
        if let Some(i) = self.config.banned.iter().position(|p| p == path) {
            self.config.banned.remove(i);
            self.persist();
            self.media.folder_infos_dirty = true;
            self.refresh();
            self.status = tr(self.lang, TrKey::StatutImageDebannie).to_owned();
        }
    }

    /// Bascule bannir/debannir du fond courant de l'ecran `screen`, sur clic
    /// de l'item de menu tray correspondant (`tray::TrayAction::ToggleBan`).
    ///
    /// Lit le fond courant via `current_batch`, determine `deja_banni` par
    /// appartenance a `config.banned` et `est_video` via `scanner::is_video`,
    /// puis delegue la decision a `decider_action_ban` (fonction pure,
    /// testee separement) avant d'executer l'action retenue. Journalise
    /// l'action dans tous les cas : `target/release/diagnostic.log` est la
    /// source de preuve du projet pour tout bug de comportement.
    pub(crate) fn basculer_ban_ecran(&mut self, screen: usize) {
        let courant = self.media.current_batch.get(screen).cloned();
        let deja_banni = courant
            .as_ref()
            .is_some_and(|p| self.config.banned.contains(p));
        let est_video = courant.as_deref().is_some_and(scanner::is_video);
        match decider_action_ban(courant.as_deref(), deja_banni, est_video) {
            ActionBan::Rien => {
                diag::log(&format!("tray ban ignore: ecran {screen} sans fond"));
            }
            ActionBan::Debannir => {
                diag::log(&format!("tray ban: debannir ecran {screen}"));
                // decider_action_ban ne renvoie Debannir que si `courant` est
                // Some et non vide (voir ses regles) : deplier est sur.
                if let Some(path) = courant {
                    self.debannir(&path);
                }
            }
            ActionBan::Bannir(effet) => {
                diag::log(&format!("tray ban: bannir ecran {screen} effet={effet:?}"));
                if let Some(path) = courant {
                    self.ban(path, screen, effet);
                }
            }
        }
    }

    /// Bascule ajouter/retirer des favoris du fond courant de l'ecran
    /// `screen`, sur clic de l'item de menu tray correspondant.
    ///
    /// Lit le fond courant via `current_batch`, determine `deja_favori` via
    /// `crate::favoris::est_favori`, puis delegue a `crate::favoris::basculer`
    /// (fonction pure, testee separement). Contrairement au bannissement,
    /// mettre un media en favori n'affecte jamais l'affichage : pas de
    /// remplacement de fond, pas de video tuee, c'est une pure annotation.
    /// Journalise l'action dans tous les cas, meme style que
    /// `basculer_ban_ecran`. Ne persiste que si l'action n'est pas `Rien`.
    pub(crate) fn basculer_favori_ecran(&mut self, screen: usize) {
        // Ecran hors borne et chemin vide (convention d'ecran noir) sont le
        // meme cas : `basculer` rend `Rien` sur un chemin vide.
        let courant = self
            .media
            .current_batch
            .get(screen)
            .cloned()
            .unwrap_or_default();
        match crate::favoris::basculer(&mut self.state.favoris, &courant) {
            crate::favoris::ActionFavori::Rien => {
                diag::log(&format!("tray favori ignore: ecran {screen} sans fond"));
            }
            crate::favoris::ActionFavori::Ajouter => {
                diag::log(&format!("tray favori: ajouter ecran {screen}"));
                self.persist_state();
            }
            crate::favoris::ActionFavori::Retirer => {
                diag::log(&format!("tray favori: retirer ecran {screen}"));
                self.persist_state();
            }
        }
    }

    /// Envoie `path` a la Corbeille et retire l'image de la rotation.
    pub(crate) fn recycle(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) {
        // Si la video en cours de lecture est celle qu'on envoie a la Corbeille, la tuer.
        if let Some(pos) = self.media.videos.iter().position(|v| v.path == path) {
            let ecran = self.media.videos[pos].screen;
            self.kill_video_on_screen(ecran);
        }
        match shellops::recycle(&path) {
            Ok(()) => {
                self.media.seen.remove(&path);
                self.media.folder_infos_dirty = true;
                if let Some(pl) = self.media.playlist.as_mut() {
                    pl.remove(&path);
                }
                if kind == ReviewKind::Current {
                    self.replace_on_screen(screen);
                } else {
                    self.persist_state();
                }
                self.status = tr(self.lang, TrKey::StatutImageEnvoyeeCorbeille).to_owned();
            }
            Err(e) => self.status = format!("{}{e}", tr(self.lang, TrKey::PrefixeErreurCorbeille)),
        }
    }
}

#[cfg(test)]
mod effet_ban_tray_tests {
    use super::{effet_ban_tray, EffetBan};

    #[test]
    fn video_remplace() {
        assert_eq!(effet_ban_tray(true), EffetBan::Remplacer);
    }

    #[test]
    fn image_laisse() {
        assert_eq!(effet_ban_tray(false), EffetBan::Laisser);
    }
}

#[cfg(test)]
mod pousser_historique_tests {
    use super::pousser_historique;
    use std::path::PathBuf;

    #[test]
    fn insertion_simple() {
        let mut hist: Vec<PathBuf> = Vec::new();
        pousser_historique(&mut hist, &PathBuf::from("a.jpg"), 5);
        assert_eq!(hist, vec![PathBuf::from("a.jpg")]);
    }

    #[test]
    fn chemin_vide_ignore() {
        let mut hist: Vec<PathBuf> = Vec::new();
        pousser_historique(&mut hist, &PathBuf::new(), 5);
        assert!(hist.is_empty());
    }

    #[test]
    fn doublon_consecutif_non_duplique() {
        let mut hist: Vec<PathBuf> = vec![PathBuf::from("a.jpg")];
        pousser_historique(&mut hist, &PathBuf::from("a.jpg"), 5);
        assert_eq!(hist, vec![PathBuf::from("a.jpg")]);
    }

    #[test]
    fn doublon_ancien_remonte_en_tete_sans_doubler() {
        let mut hist: Vec<PathBuf> = vec![
            PathBuf::from("c.jpg"),
            PathBuf::from("b.jpg"),
            PathBuf::from("a.jpg"),
        ];
        pousser_historique(&mut hist, &PathBuf::from("a.jpg"), 5);
        assert_eq!(
            hist,
            vec![
                PathBuf::from("a.jpg"),
                PathBuf::from("c.jpg"),
                PathBuf::from("b.jpg"),
            ]
        );
    }

    #[test]
    fn depassement_capacite_evince_le_plus_ancien() {
        let mut hist: Vec<PathBuf> = vec![
            PathBuf::from("c.jpg"),
            PathBuf::from("b.jpg"),
            PathBuf::from("a.jpg"),
        ];
        pousser_historique(&mut hist, &PathBuf::from("d.jpg"), 3);
        assert_eq!(
            hist,
            vec![
                PathBuf::from("d.jpg"),
                PathBuf::from("c.jpg"),
                PathBuf::from("b.jpg"),
            ]
        );
    }
}

#[cfg(test)]
mod historique_entree_disparue_tests {
    use super::historique_entree_disparue;
    use std::path::PathBuf;

    #[test]
    fn fichier_present_non_disparu() {
        let chemin = PathBuf::from("C:/images/a.jpg");
        assert!(!historique_entree_disparue(&chemin, &|_| true));
    }

    #[test]
    fn fichier_absent_disparu() {
        let chemin = PathBuf::from("C:/images/a.jpg");
        assert!(historique_entree_disparue(&chemin, &|_| false));
    }
}

#[cfg(test)]
mod etats_historique_tests {
    use super::etats_historique;
    use crate::tray::MediaHistorique;
    use std::path::PathBuf;

    fn media(chemin: &str) -> MediaHistorique {
        MediaHistorique {
            chemin: PathBuf::from(chemin),
            deja_favori: false,
            deja_banni: false,
        }
    }

    #[test]
    fn ecran_sans_historique() {
        let entrees = etats_historique(&[0], &[], &[], &[]);
        assert_eq!(entrees.len(), 1);
        assert_eq!(entrees[0].ecran, 0);
        assert!(entrees[0].medias.is_empty());
    }

    #[test]
    fn ecran_avec_historique() {
        let historique = vec![vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")]];
        let entrees = etats_historique(&[0], &historique, &[], &[]);
        assert_eq!(entrees.len(), 1);
        assert_eq!(entrees[0].ecran, 0);
        assert_eq!(entrees[0].medias, vec![media("a.jpg"), media("b.jpg")]);
    }

    #[test]
    fn ecrans_actifs_non_contigus() {
        let historique = vec![
            vec![PathBuf::from("a.jpg")],
            vec![PathBuf::from("x.jpg")],
            vec![PathBuf::from("c.jpg")],
        ];
        let entrees = etats_historique(&[0, 2], &historique, &[], &[]);
        assert_eq!(entrees.len(), 2);
        assert_eq!(entrees[0].ecran, 0);
        assert_eq!(entrees[0].medias, vec![media("a.jpg")]);
        assert_eq!(entrees[1].ecran, 2);
        assert_eq!(entrees[1].medias, vec![media("c.jpg")]);
    }

    #[test]
    fn media_favori_marque_deja_favori() {
        let historique = vec![vec![PathBuf::from("a.jpg")]];
        let favoris = vec![PathBuf::from("a.jpg")];
        let entrees = etats_historique(&[0], &historique, &favoris, &[]);
        assert!(entrees[0].medias[0].deja_favori);
        assert!(!entrees[0].medias[0].deja_banni);
    }

    #[test]
    fn media_banni_marque_deja_banni() {
        let historique = vec![vec![PathBuf::from("a.jpg")]];
        let bannis = vec![PathBuf::from("a.jpg")];
        let entrees = etats_historique(&[0], &historique, &[], &bannis);
        assert!(!entrees[0].medias[0].deja_favori);
        assert!(entrees[0].medias[0].deja_banni);
    }

    #[test]
    fn media_ni_favori_ni_banni() {
        let historique = vec![vec![PathBuf::from("a.jpg")]];
        let entrees = etats_historique(&[0], &historique, &[], &[]);
        assert!(!entrees[0].medias[0].deja_favori);
        assert!(!entrees[0].medias[0].deja_banni);
    }

    #[test]
    fn etats_independants_par_media() {
        let historique = vec![vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")]];
        let favoris = vec![PathBuf::from("a.jpg")];
        let bannis = vec![PathBuf::from("b.jpg")];
        let entrees = etats_historique(&[0], &historique, &favoris, &bannis);
        assert!(entrees[0].medias[0].deja_favori);
        assert!(!entrees[0].medias[0].deja_banni);
        assert!(!entrees[0].medias[1].deja_favori);
        assert!(entrees[0].medias[1].deja_banni);
    }
}

#[cfg(test)]
mod etats_ban_ecrans_tests {
    use super::etats_ban_ecrans;
    use std::path::PathBuf;

    #[test]
    fn ecran_sans_fond() {
        let courants = vec![PathBuf::new()];
        let etats = etats_ban_ecrans(&[0], &courants, &[]);
        assert_eq!(etats.len(), 1);
        assert_eq!(etats[0].ecran, 0);
        assert_eq!(etats[0].nom, "");
        assert!(!etats[0].deja_banni);
    }

    #[test]
    fn ecran_hors_borne() {
        let courants: Vec<PathBuf> = vec![];
        let etats = etats_ban_ecrans(&[3], &courants, &[]);
        assert_eq!(etats.len(), 1);
        assert_eq!(etats[0].ecran, 3);
        assert_eq!(etats[0].nom, "");
        assert!(!etats[0].deja_banni);
    }

    #[test]
    fn fond_banni() {
        let path = PathBuf::from("C:/images/photo.jpg");
        let courants = vec![path.clone()];
        let bannis = vec![path.clone()];
        let etats = etats_ban_ecrans(&[0], &courants, &bannis);
        assert_eq!(etats[0].nom, "photo.jpg");
        assert!(etats[0].deja_banni);
    }

    #[test]
    fn fond_non_banni() {
        let path = PathBuf::from("C:/images/photo.jpg");
        let courants = vec![path];
        let etats = etats_ban_ecrans(&[0], &courants, &[]);
        assert_eq!(etats[0].nom, "photo.jpg");
        assert!(!etats[0].deja_banni);
    }

    #[test]
    fn ordre_preserve() {
        let courants = vec![
            PathBuf::from("C:/images/a.jpg"),
            PathBuf::from("C:/images/b.jpg"),
            PathBuf::from("C:/images/c.jpg"),
        ];
        let etats = etats_ban_ecrans(&[2, 0, 1], &courants, &[]);
        assert_eq!(
            etats.iter().map(|e| e.ecran).collect::<Vec<_>>(),
            vec![2, 0, 1]
        );
        assert_eq!(
            etats.iter().map(|e| e.nom.clone()).collect::<Vec<_>>(),
            vec!["c.jpg".to_owned(), "a.jpg".to_owned(), "b.jpg".to_owned()]
        );
    }
}

#[cfg(test)]
mod etats_favoris_ecrans_tests {
    use super::etats_favoris_ecrans;
    use std::path::PathBuf;

    #[test]
    fn aucun_ecran_actif() {
        let etats = etats_favoris_ecrans(&[], &[], &[]);
        assert!(etats.is_empty());
    }

    #[test]
    fn ecran_sans_fond() {
        let courants = vec![PathBuf::new()];
        let etats = etats_favoris_ecrans(&[0], &courants, &[]);
        assert_eq!(etats.len(), 1);
        assert_eq!(etats[0].ecran, 0);
        assert_eq!(etats[0].nom, "");
        assert!(!etats[0].deja_favori);
    }

    #[test]
    fn deux_ecrans_un_favori() {
        let path_a = PathBuf::from("C:/images/a.jpg");
        let path_b = PathBuf::from("C:/images/b.jpg");
        let courants = vec![path_a.clone(), path_b.clone()];
        let favoris = vec![path_a.clone()];
        let etats = etats_favoris_ecrans(&[0, 1], &courants, &favoris);
        assert_eq!(etats[0].nom, "a.jpg");
        assert!(etats[0].deja_favori);
        assert_eq!(etats[1].nom, "b.jpg");
        assert!(!etats[1].deja_favori);
    }
}

#[cfg(test)]
mod decider_action_ban_tests {
    use super::{decider_action_ban, ActionBan, EffetBan};
    use std::path::PathBuf;

    #[test]
    fn chemin_absent_rien() {
        assert_eq!(decider_action_ban(None, false, false), ActionBan::Rien);
    }

    #[test]
    fn chemin_vide_rien() {
        let vide = PathBuf::new();
        assert_eq!(
            decider_action_ban(Some(&vide), false, false),
            ActionBan::Rien
        );
    }

    #[test]
    fn deja_banni_debannir() {
        let path = PathBuf::from("C:/images/photo.jpg");
        assert_eq!(
            decider_action_ban(Some(&path), true, false),
            ActionBan::Debannir
        );
    }

    #[test]
    fn deja_banni_debannir_meme_video() {
        let path = PathBuf::from("C:/videos/clip.mp4");
        assert_eq!(
            decider_action_ban(Some(&path), true, true),
            ActionBan::Debannir
        );
    }

    #[test]
    fn video_non_bannie_bannir_remplacer() {
        let path = PathBuf::from("C:/videos/clip.mp4");
        assert_eq!(
            decider_action_ban(Some(&path), false, true),
            ActionBan::Bannir(EffetBan::Remplacer)
        );
    }

    #[test]
    fn image_non_bannie_bannir_laisser() {
        let path = PathBuf::from("C:/images/photo.jpg");
        assert_eq!(
            decider_action_ban(Some(&path), false, false),
            ActionBan::Bannir(EffetBan::Laisser)
        );
    }
}
