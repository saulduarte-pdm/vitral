use std::path::{Path, PathBuf};

use crate::app_interface::NiveauStatut;
use crate::diag;
use crate::favoris;
use crate::i18n::{tr, Lang, TrKey};
use crate::plein_ecran;
use crate::rotation::{
    ecrans_du_lot, format_erreurs_lot, image_recyclable, lot_depuis_historique, lot_precedent,
    plan_batch, tirer_existant, MAX_TENTATIVES_TIRAGE,
};
use crate::scanner;
use crate::scanner::Playlist;
use crate::video;
use crate::wallpaper;
use crate::App;

/// En mode hors favoris, retire du lot les chemins deja dans `favoris`
/// (historique partage avec le profil reel).
fn ecarter_favoris_du_lot(
    hors_favoris_actif: bool,
    favoris: &[PathBuf],
    lot: &mut Vec<(usize, PathBuf)>,
) {
    if hors_favoris_actif {
        lot.retain(|(_, chemin)| !favoris::est_favori(favoris, chemin));
    }
}

/// Retire du lot les ecrans dont la video demandee est deja en lecture : la
/// relancer la ferait repartir du debut pour rien.
fn ecarter_videos_en_cours(
    mut lot: Vec<(usize, PathBuf)>,
    en_lecture: &[(usize, PathBuf)],
) -> Vec<(usize, PathBuf)> {
    lot.retain(|entree| !en_lecture.contains(entree));
    lot
}

impl App {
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

    /// Applique un batch de media (images et videos) immediatement, sur tous
    /// les ecrans libres. Tant que recul_index > 0, reprend l'historique
    /// jusqu'au present.
    pub(crate) fn apply_next(&mut self) {
        if self.historique_state.recul_index == 0 {
            self.apply_batch_on(None);
            return;
        }
        loop {
            self.historique_state.recul_index -= 1;
            let mut lot = if self.historique_state.recul_index == 0 {
                lot_precedent(&self.historique_state.lot_avant_recul)
            } else {
                lot_depuis_historique(
                    &self.historique_state.historique,
                    self.historique_state.recul_index - 1,
                )
            };
            lot.retain(|(ecran, _)| self.ecran_utilisable(*ecran));
            ecarter_favoris_du_lot(
                self.config.hors_favoris_actif,
                &self.state.favoris,
                &mut lot,
            );
            if !lot.is_empty() {
                self.reposer_lot_historique(lot);
                return;
            }
            if self.config.hors_favoris_actif {
                if self.historique_state.recul_index == 0 {
                    self.apply_batch_on(None);
                    return;
                }
                continue;
            }
            self.historique_state.recul_index += 1;
            self.interface.status.poser(
                tr(self.interface.lang, TrKey::StatutAucunFondPrecedent),
                NiveauStatut::Avertissement,
            );
            return;
        }
    }

    /// Applique un batch de media sur les ecrans libres, eventuellement
    /// restreints a `restrict` (remplacement immediat en fin de video).
    ///
    /// P4 partiel : l'ecran portant une video encore active est exclu du lot.
    /// A la fin de la video (finished_success), l'ecran repasse a un media ;
    /// une sortie de mpv en erreur rapide marque la video unreadable.
    pub(crate) fn apply_batch_on(&mut self, restrict: Option<&[usize]>) {
        self.historique_state.recul_index = 0;
        self.historique_state.lot_avant_recul.clear();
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
                    tr(self.interface.lang, TrKey::PrefixeVideoIllisible)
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
                &self.rotation.ecrans_plein_ecran,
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
                self.interface.status.poser(
                    if recharge_favoris_vide {
                        tr(self.interface.lang, TrKey::StatutAucunFavori)
                    } else {
                        tr(self.interface.lang, TrKey::StatutStockEpuise)
                    },
                    NiveauStatut::Avertissement,
                );
            } else if !self.media.videos.is_empty() && !screens.is_empty() {
                // Des ecrans attendaient un media mais aucun n'a pu etre tire.
                // NB : si tous les ecrans portent deja une video, `screens` est
                // vide et on ne touche pas au statut (rien n'a ete demande).
                // Recyclage d'abord (rejoue une image deja vue) : le noir n'est
                // plus que le dernier recours, gere par servir_ecrans_affames.
                let servis = self.servir_ecrans_affames(&screens);
                if servis > 0 {
                    self.interface
                        .status
                        .journaliser(tr(self.interface.lang, TrKey::StatutImagesRecyclees));
                } else if epuisee {
                    self.interface.status.poser(
                        tr(self.interface.lang, TrKey::StatutPlusImagesStock),
                        NiveauStatut::Avertissement,
                    );
                } else {
                    self.interface
                        .status
                        .journaliser(tr(self.interface.lang, TrKey::StatutSeulesVideosRestent));
                }
            }
            diag::log_mesures("apply_batch", t_total.elapsed().as_micros());
            return;
        }

        // Appliquer le lot : images via IDesktopWallpaper, video via mpv+WorkerW.
        let mpv_deja_signale = self.media.mpv_absent;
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
                    tr(self.interface.lang, TrKey::ErreurEcranPrefixe),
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
        let recycles = self.servir_ecrans_affames(&sans_media);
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

        let playlist_epuisee = self
            .media
            .playlist
            .as_ref()
            .map(|p| p.is_exhausted())
            .unwrap_or(true);
        let videos_vides = self.media.videos.is_empty();
        match statut_lot_applique(
            self.interface.lang,
            last_err,
            nb_echecs,
            video_illisible,
            recycles,
            playlist_epuisee,
            videos_vides,
        ) {
            IssueStatutLot::Afficher(texte, NiveauStatut::Erreur) => {
                self.emettre_erreur_pose(texte, mpv_deja_signale);
            }
            IssueStatutLot::Afficher(texte, niveau) => self.interface.status.poser(texte, niveau),
            IssueStatutLot::Journal(texte) => self.interface.status.journaliser(&texte),
        }

        diag::log_mesures("apply_batch", t_total.elapsed().as_micros());
    }

    /// Pose le fond suivant dans la pile RAM `historique`, sans bascule.
    ///
    /// `recul_index` avance d'un cran si au moins un ecran utilisable a une
    /// entree a cet index. Un sixieme appui (pile epuisee) ne change rien et
    /// reprend le message existant « Aucun fond precedent ». Reculer ne
    /// pousse pas la pile (`poser_media(..., false)`).
    pub(super) fn apply_previous(&mut self) {
        let mut profondeur = self.historique_state.recul_index;
        loop {
            let mut lot = lot_depuis_historique(&self.historique_state.historique, profondeur);
            if lot.is_empty() {
                self.interface.status.poser(
                    tr(self.interface.lang, TrKey::StatutAucunFondPrecedent),
                    NiveauStatut::Avertissement,
                );
                return;
            }
            // Meme filtre que la rotation : un moniteur debranche/eteint ou un
            // ecran exclu manuellement est saute sans message d'erreur.
            lot.retain(|(ecran, _)| self.ecran_utilisable(*ecran));
            if lot.is_empty() {
                self.interface.status.poser(
                    tr(self.interface.lang, TrKey::StatutAucunFondPrecedent),
                    NiveauStatut::Avertissement,
                );
                return;
            }
            ecarter_favoris_du_lot(
                self.config.hors_favoris_actif,
                &self.state.favoris,
                &mut lot,
            );
            if lot.is_empty() {
                profondeur += 1;
                continue;
            }
            if self.historique_state.recul_index == 0 {
                self.historique_state.lot_avant_recul = self.media.current_batch.clone();
            }
            self.reposer_lot_historique(lot);
            self.historique_state.recul_index = profondeur + 1;
            return;
        }
    }

    /// Repose un lot issu de l'historique, sans toucher aux ecrans absents de
    /// ce lot : un ecran dont la pile est vide garde sa video, faute de quoi
    /// il resterait noir (rien ne lui serait repose).
    fn reposer_lot_historique(&mut self, lot: Vec<(usize, PathBuf)>) {
        let en_lecture: Vec<(usize, PathBuf)> = self
            .media
            .videos
            .iter()
            .map(|v| (v.screen, v.path.clone()))
            .collect();
        let lot = ecarter_videos_en_cours(lot, &en_lecture);
        for (ecran, _) in &lot {
            self.kill_video_on_screen(*ecran);
        }
        let mpv_deja_signale = self.media.mpv_absent;
        let seen_before = self.media.seen.len();
        let unreadable_before = self.media.unreadable.len();
        let mut last_err: Option<String> = None;
        let mut nb_echecs = 0usize;
        for (ecran, chemin) in lot {
            if let Some(err) = self.poser_media(ecran, &chemin, false) {
                nb_echecs += 1;
                let nom = chemin
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| chemin.display().to_string());
                last_err = Some(format!(
                    "{}{} ({nom}) : {err}",
                    tr(self.interface.lang, TrKey::ErreurEcranPrefixe),
                    ecran + 1
                ));
            }
        }
        for v in &self.media.videos {
            v.raise();
        }
        if self.media.seen.len() != seen_before || self.media.unreadable.len() != unreadable_before
        {
            self.persist_state();
        }
        if let Some(dernier) = last_err {
            let msg = format_erreurs_lot(nb_echecs, &dernier, self.interface.lang);
            self.emettre_erreur_pose(msg, mpv_deja_signale);
        } else {
            self.interface.status.poser(
                tr(self.interface.lang, TrKey::StatutFondsPrecedentsReappliques),
                NiveauStatut::Info,
            );
        }
    }

    /// mpv manquant : une Erreur a l'ecran par session, les lots suivants au JOURNAL.
    /// Le nom de fichier change d'un tick a l'autre, donc une dedup par texte
    /// identique dans `Statut` ne suffirait pas ; `mpv_absent` est le bon signal.
    fn emettre_erreur_pose(&mut self, texte: String, mpv_deja_signale: bool) {
        let marqueur = tr(self.interface.lang, TrKey::ErreurMpvIntrouvable);
        if mpv_deja_signale && texte.contains(marqueur) {
            diag::log(&texte);
            self.interface.status.journaliser(&texte);
        } else {
            self.interface.status.poser(texte, NiveauStatut::Erreur);
        }
    }
}

#[derive(Debug, PartialEq)]
enum IssueStatutLot {
    Afficher(String, NiveauStatut),
    Journal(String),
}

/// Calcule le statut final apres `apply_batch_on`, dans l'ordre de priorite
/// existant : une erreur de pose prime sur tout, puis une video illisible
/// (affichage), puis un recyclage d'images deja vues (journal session), puis
/// les dernieres images (journal session). Le succes nominal ("Fond applique")
/// n'est **pas** affiche : il ferait apparaitre puis disparaitre la ligne de
/// statut a chaque tick ; il est journalise en session.
///
/// Fonction extraite de `apply_batch_on` pour rester testable sans
/// environnement Windows : seule la composition des issues est couverte
/// ici, pas leur calcul (qui reste dans `apply_batch_on`).
fn statut_lot_applique(
    lang: Lang,
    last_err: Option<String>,
    nb_echecs: usize,
    video_illisible: Option<String>,
    recycles: usize,
    playlist_epuisee: bool,
    videos_vides: bool,
) -> IssueStatutLot {
    if let Some(dernier) = last_err {
        let msg = format_erreurs_lot(nb_echecs, &dernier, lang);
        IssueStatutLot::Afficher(msg, NiveauStatut::Erreur)
    } else if let Some(msg) = video_illisible {
        IssueStatutLot::Afficher(msg, NiveauStatut::Avertissement)
    } else if recycles > 0 {
        IssueStatutLot::Journal(tr(lang, TrKey::StatutImagesRecyclees).to_owned())
    } else if playlist_epuisee && videos_vides {
        IssueStatutLot::Journal(tr(lang, TrKey::StatutDernieresImages).to_owned())
    } else {
        IssueStatutLot::Journal(tr(lang, TrKey::StatutFondsAppliques).to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statut_lot_applique_recycles_donne_info() {
        // Coeur du point 5 (lot P1-5) : un recyclage sans erreur ni video
        // illisible doit journaliser StatutImagesRecyclees, jamais afficher.
        assert_eq!(
            statut_lot_applique(Lang::Fr, None, 0, None, 3, false, false),
            IssueStatutLot::Journal(tr(Lang::Fr, TrKey::StatutImagesRecyclees).to_owned())
        );
    }

    #[test]
    fn statut_lot_applique_erreur_prime_sur_recyclage() {
        let IssueStatutLot::Afficher(texte, niveau) = statut_lot_applique(
            Lang::Fr,
            Some("ecran 1: boum".to_string()),
            1,
            None,
            2,
            false,
            false,
        ) else {
            panic!("erreur attendue en affichage");
        };
        assert_eq!(niveau, NiveauStatut::Erreur);
        assert!(texte.contains("boum"));
    }

    #[test]
    fn statut_lot_applique_video_illisible_prime_sur_recyclage() {
        let IssueStatutLot::Afficher(texte, niveau) = statut_lot_applique(
            Lang::Fr,
            None,
            0,
            Some("video.mp4 illisible".to_string()),
            5,
            false,
            false,
        ) else {
            panic!("video illisible attendue en affichage");
        };
        assert_eq!(texte, "video.mp4 illisible");
        assert_eq!(niveau, NiveauStatut::Avertissement);
    }

    #[test]
    fn statut_lot_applique_sans_recyclage_playlist_epuisee_donne_dernieres_images() {
        assert_eq!(
            statut_lot_applique(Lang::Fr, None, 0, None, 0, true, true),
            IssueStatutLot::Journal(tr(Lang::Fr, TrKey::StatutDernieresImages).to_owned())
        );
    }

    #[test]
    fn statut_lot_applique_nominal_ne_pose_pas_d_affichage() {
        // Le succes de rotation n'a rien a dire a l'ecran : la ligne de
        // statut apparaitrait puis disparaitrait a chaque tick et ferait
        // bouger la console. Le message reste dans le journal session.
        assert_eq!(
            statut_lot_applique(Lang::Fr, None, 0, None, 0, false, true),
            IssueStatutLot::Journal(tr(Lang::Fr, TrKey::StatutFondsAppliques).to_owned())
        );
    }

    use crate::app_update::tests_support::fixture_test;
    use std::time::Instant;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    fn preparer_piles(app: &mut App, piles: Vec<Vec<PathBuf>>) {
        let n = app.media.monitor_count as usize;
        app.media.current_batch.resize(n, PathBuf::new());
        app.media.previous_batch.resize(n, PathBuf::new());
        app.historique_state.historique.resize(n, Vec::new());
        for (i, pile) in piles.into_iter().enumerate() {
            if i < n {
                app.historique_state.historique[i] = pile;
            }
        }
        app.historique_state.recul_index = 0;
        app.historique_state.lot_avant_recul.clear();
    }

    #[test]
    fn apply_previous_pile_vide_avertit_sans_avancer_le_curseur() {
        let mut app = fixture_test();
        preparer_piles(&mut app, vec![vec![]]);
        app.media.previous_batch.fill(p("ne_pas_lire.jpg"));

        app.apply_previous();

        assert_eq!(app.historique_state.recul_index, 0);
        assert!(
            app.historique_state.lot_avant_recul.is_empty(),
            "pile vide: pas de snapshot"
        );
        let (texte, niveau) = app
            .interface
            .status
            .visible_a(Instant::now())
            .expect("statut pose");
        assert_eq!(
            texte,
            tr(app.interface.lang, TrKey::StatutAucunFondPrecedent)
        );
        assert_eq!(niveau, NiveauStatut::Avertissement);
    }

    #[test]
    fn apply_previous_cinq_appuis_puis_stop() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(
            &mut app,
            vec![vec![p("m1"), p("m2"), p("m3"), p("m4"), p("m5")]],
        );
        let pile_avant = app.historique_state.historique.clone();

        for attendu in 1..=5 {
            app.apply_previous();
            assert_eq!(app.historique_state.recul_index, attendu);
            assert_eq!(
                app.historique_state.historique, pile_avant,
                "recul ne pousse pas la pile"
            );
        }

        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 5);
        let (texte, niveau) = app
            .interface
            .status
            .visible_a(Instant::now())
            .expect("statut pose");
        assert_eq!(
            texte,
            tr(app.interface.lang, TrKey::StatutAucunFondPrecedent)
        );
        assert_eq!(niveau, NiveauStatut::Avertissement);
        assert_eq!(app.historique_state.historique, pile_avant);
    }

    #[test]
    fn apply_previous_deux_ecrans_un_appui_recule_les_deux_piles() {
        let mut app = fixture_test();
        if (app.media.monitor_count as usize) < 2 {
            return;
        }
        preparer_piles(
            &mut app,
            vec![vec![p("a1"), p("a2")], vec![p("b1"), p("b2")]],
        );

        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 1);
        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 2);
        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 2);
        let (texte, niveau) = app
            .interface
            .status
            .visible_a(Instant::now())
            .expect("statut pose");
        assert_eq!(
            texte,
            tr(app.interface.lang, TrKey::StatutAucunFondPrecedent)
        );
        assert_eq!(niveau, NiveauStatut::Avertissement);
    }

    #[test]
    fn apply_previous_premier_clone_current_batch_dans_lot_avant_recul() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("b.jpg"), p("a.jpg")]]);
        let present = p("c.jpg");
        app.media.current_batch[0] = present.clone();

        app.apply_previous();

        assert_eq!(app.historique_state.recul_index, 1);
        assert_eq!(app.historique_state.lot_avant_recul[0], present);
    }

    #[test]
    fn apply_previous_deuxieme_ne_ecrase_pas_lot_avant_recul() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("b.jpg"), p("a.jpg")]]);
        app.media.current_batch[0] = p("c.jpg");

        app.apply_previous();
        let snap = app.historique_state.lot_avant_recul.clone();
        assert_eq!(snap[0], p("c.jpg"));

        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 2);
        assert_eq!(app.historique_state.lot_avant_recul, snap);
    }

    #[test]
    fn apply_previous_deux_puis_apply_next_un_laisse_recul_a_un() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("b.jpg"), p("a.jpg")]]);
        app.media.current_batch[0] = p("c.jpg");

        app.apply_previous();
        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 2);

        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 1);
        assert_eq!(app.historique_state.lot_avant_recul[0], p("c.jpg"));
    }

    #[test]
    fn apply_previous_trois_puis_apply_next_trois_revient_au_present() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("m1.jpg"), p("m2.jpg"), p("m3.jpg")]]);
        app.media.current_batch[0] = p("present.jpg");

        app.apply_previous();
        app.apply_previous();
        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 3);

        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 2);
        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 1);
        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 0);
        assert_eq!(app.historique_state.lot_avant_recul[0], p("present.jpg"));
    }

    #[test]
    fn apply_next_sans_recul_laisse_recul_a_zero() {
        let mut app = fixture_test();
        assert_eq!(app.historique_state.recul_index, 0);
        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 0);
    }

    #[test]
    fn apply_batch_on_remet_recul_index_a_zero() {
        let mut app = fixture_test();
        app.historique_state.recul_index = 3;
        app.historique_state.lot_avant_recul = vec![p("c.jpg")];

        app.apply_batch_on(None);

        assert_eq!(app.historique_state.recul_index, 0);
        assert!(app.historique_state.lot_avant_recul.is_empty());
    }

    #[test]
    fn apply_next_au_present_vide_lot_avant_recul() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        preparer_piles(&mut app, vec![vec![p("b.jpg")]]);
        app.media.current_batch[0] = p("c.jpg");

        app.apply_previous();
        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 0);
        assert_eq!(app.historique_state.lot_avant_recul[0], p("c.jpg"));

        app.apply_next();
        assert_eq!(app.historique_state.recul_index, 0);
        assert!(app.historique_state.lot_avant_recul.is_empty());
    }

    #[test]
    fn ecarter_favoris_du_lot_sans_mode_ne_change_rien() {
        let fav = p("fav.jpg");
        let mut lot = vec![(0, fav.clone()), (1, p("ok.jpg"))];
        ecarter_favoris_du_lot(false, &[fav], &mut lot);
        assert_eq!(lot.len(), 2);
    }

    #[test]
    fn ecarter_favoris_du_lot_en_hors_favoris_retire_les_etoiles() {
        let fav = p("fav.jpg");
        let ok = p("ok.jpg");
        let mut lot = vec![(0, fav.clone()), (1, ok.clone())];
        ecarter_favoris_du_lot(true, &[fav], &mut lot);
        assert_eq!(lot, vec![(1, ok)]);
    }

    #[test]
    fn apply_previous_hors_favoris_saute_un_cran_deja_favori() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        app.config.hors_favoris_actif = true;
        app.state.favoris = vec![p("fav.jpg")];
        preparer_piles(&mut app, vec![vec![p("fav.jpg"), p("ok.jpg")]]);
        app.media.current_batch[0] = p("present.jpg");

        app.apply_previous();

        assert_eq!(
            app.historique_state.recul_index, 2,
            "le cran favori est saute, recul sur ok.jpg"
        );
        assert_eq!(app.historique_state.lot_avant_recul[0], p("present.jpg"));
    }

    #[test]
    fn apply_next_hors_favoris_ne_repose_pas_le_favori_du_present() {
        let mut app = fixture_test();
        if app.media.monitor_count == 0 {
            return;
        }
        app.config.hors_favoris_actif = true;
        app.state.favoris = vec![p("fav.mp4")];
        preparer_piles(&mut app, vec![vec![p("ok.jpg")]]);
        app.media.current_batch[0] = p("fav.mp4");

        app.apply_previous();
        assert_eq!(app.historique_state.recul_index, 1);
        app.apply_next();

        assert_eq!(app.historique_state.recul_index, 0);
        assert!(
            app.historique_state.lot_avant_recul.is_empty()
                || app.media.current_batch.first() != Some(&p("fav.mp4")),
            "retour au present sans reposer le mp4 devenu favori"
        );
    }

    /// Ecran virtuel ajoute au-dela des moniteurs reels : aucun fond n'y est
    /// pose, la session factice suffit a constater qui a ete coupe.
    fn poser_session_factice(app: &mut App, ecran: usize, chemin: &str) {
        app.media
            .videos
            .push(video::VideoSession::factice(&p(chemin), ecran));
    }

    #[test]
    fn precedent_laisse_la_video_d_un_ecran_sans_historique() {
        let mut app = fixture_test();
        preparer_piles(&mut app, vec![vec![p("absente.jpg")]]);
        let sans_pile = app.media.monitor_count as usize;
        poser_session_factice(&mut app, 0, "a.mp4");
        poser_session_factice(&mut app, sans_pile, "b.mp4");

        app.apply_previous();

        let restantes: Vec<usize> = app.media.videos.iter().map(|v| v.screen).collect();
        assert_eq!(
            restantes,
            vec![sans_pile],
            "seul l'ecran du lot est coupe, l'autre garde sa video"
        );
    }

    #[test]
    fn suivant_pendant_un_recul_ne_coupe_pas_les_autres_ecrans() {
        let mut app = fixture_test();
        preparer_piles(&mut app, vec![vec![p("b.jpg"), p("a.jpg")]]);
        let sans_pile = app.media.monitor_count as usize;
        app.historique_state.recul_index = 2;
        poser_session_factice(&mut app, sans_pile, "b.mp4");

        app.action_next();

        assert_eq!(app.historique_state.recul_index, 1);
        assert_eq!(app.media.videos.len(), 1);
    }

    #[test]
    fn suivant_hors_recul_coupe_toutes_les_videos() {
        let mut app = fixture_test();
        preparer_piles(&mut app, vec![vec![]]);
        poser_session_factice(&mut app, 0, "a.mp4");

        app.action_next();

        assert!(app.media.videos.is_empty());
    }

    #[test]
    fn video_deja_en_lecture_n_est_pas_relancee() {
        let lot = vec![(0, p("a.mp4")), (1, p("b.jpg"))];
        assert_eq!(
            ecarter_videos_en_cours(lot, &[(0, p("a.mp4"))]),
            vec![(1, p("b.jpg"))]
        );
        let lot = vec![(0, p("a.mp4"))];
        assert_eq!(
            ecarter_videos_en_cours(lot.clone(), &[(0, p("z.mp4")), (1, p("a.mp4"))]),
            lot
        );
    }
}
