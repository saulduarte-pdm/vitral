use std::path::{Path, PathBuf};

use crate::diag;
use crate::i18n::{tr, TrKey};
use crate::scanner;
use crate::shellops;
use crate::{App, ReviewKind};

use super::decisions::{decider_action_ban, historique_entree_disparue, ActionBan, EffetBan};

impl App {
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
            self.interface.status = tr(
                self.interface.lang,
                TrKey::StatutHistoriqueEcranIndisponible,
            )
            .to_owned();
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
            self.interface.status = format!(
                "{}{nom}",
                tr(self.interface.lang, TrKey::PrefixeHistoriqueFichierDisparu)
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
                tr(self.interface.lang, TrKey::ErreurEcranPrefixe),
                ecran + 1
            )
        });
        // Re-affirmer le z-order des fenetres video, meme motif qu'apply_previous.
        for v in &self.media.videos {
            v.raise();
        }
        self.interface.status = if let Some(err) = last_err {
            err
        } else {
            tr(self.interface.lang, TrKey::StatutFondsAppliques).to_owned()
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
        self.interface.status = tr(self.interface.lang, TrKey::StatutImageBannie).to_owned();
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
            self.interface.status = tr(self.interface.lang, TrKey::StatutImageDebannie).to_owned();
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
                self.interface.status =
                    tr(self.interface.lang, TrKey::StatutImageEnvoyeeCorbeille).to_owned();
            }
            Err(e) => {
                self.interface.status = format!(
                    "{}{e}",
                    tr(self.interface.lang, TrKey::PrefixeErreurCorbeille)
                )
            }
        }
    }
}
