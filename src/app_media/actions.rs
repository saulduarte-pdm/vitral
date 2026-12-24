use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::app_interface::NiveauStatut;
use crate::diag;
use crate::i18n::{tr, TrKey};
use crate::scanner;
use crate::shellops;
use crate::{App, ReviewKind};

use super::decisions::{decider_action_ban, ActionBan, EffetBan};

fn nom_fichier(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl App {
    /// Fond suivant : zappe aussi la video en cours (tuer mpv rend
    /// l'ecran video disponible pour le lot qui suit), puis rearme le timer.
    pub(crate) fn action_next(&mut self) {
        if self.rotation.ecran_noir {
            return;
        }
        diag::log("action: fond suivant");
        self.rotation.zap_visuel = Some((
            true,
            Instant::now() + crate::app_rotation::TRANSPORT_ZAP_MARQUE,
        ));
        self.sortir_de_pause();
        // Pendant un recul, `reposer_lot_historique` ne coupe que les ecrans
        // qu'il repose. Le mode hors favoris peut quitter le recul pour un
        // tirage complet : il garde la coupure globale.
        if self.historique_state.recul_index == 0 || self.config.hors_favoris_actif {
            self.kill_all_videos();
        }
        self.apply_next();
        self.rearm_timer();
    }

    /// Fond precedent : re-applique le lot precedent puis rearme le timer.
    pub(crate) fn action_previous(&mut self) {
        if self.rotation.ecran_noir {
            return;
        }
        diag::log("action: fond precedent");
        self.rotation.zap_visuel = Some((
            false,
            Instant::now() + crate::app_rotation::TRANSPORT_ZAP_MARQUE,
        ));
        self.sortir_de_pause();
        self.apply_previous();
        self.rearm_timer();
    }

    pub(crate) fn advance(&mut self) -> crate::acp::DecisionPas {
        use crate::acp::DecisionPas;
        match crate::acp::decider_pas(self.rotation.running, self.rotation.ecran_noir) {
            DecisionPas::RotationArretee => DecisionPas::RotationArretee,
            DecisionPas::Appliquer => {
                self.action_next();
                DecisionPas::Appliquer
            }
        }
    }

    pub(crate) fn previous(&mut self) -> crate::acp::DecisionPas {
        use crate::acp::DecisionPas;
        match crate::acp::decider_pas(self.rotation.running, self.rotation.ecran_noir) {
            DecisionPas::RotationArretee => DecisionPas::RotationArretee,
            DecisionPas::Appliquer => {
                self.action_previous();
                DecisionPas::Appliquer
            }
        }
    }

    /// Bannit `path` (exclu durablement, fichier intact).
    pub(crate) fn ban(&mut self, path: PathBuf, screen: usize, effet: EffetBan) {
        if self.rotation.ecran_noir {
            return;
        }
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
            self.rearm_timer();
        } else {
            self.persist_state();
        }
        let libelle = tr(self.interface.lang, TrKey::StatutImageBannie);
        self.interface.status.poser_detaille(
            libelle,
            format!("{libelle} : {}", nom_fichier(&path)),
            NiveauStatut::Info,
        );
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
            let libelle = tr(self.interface.lang, TrKey::StatutImageDebannie);
            self.interface.status.poser_detaille(
                libelle,
                format!("{libelle} : {}", nom_fichier(path)),
                NiveauStatut::Info,
            );
        }
    }

    /// Bascule bannir/debannir du fond courant de l'ecran `screen`, sur clic
    /// du bouton fenetre ⊘.
    ///
    /// Lit le fond courant via `current_batch`, determine `deja_banni` par
    /// appartenance a `config.banned` et `est_video` via `scanner::is_video`,
    /// puis delegue la decision a `decider_action_ban` (fonction pure,
    /// testee separement) avant d'executer l'action retenue. Journalise
    /// l'action dans tous les cas : `target/release/diagnostic.log` est la
    /// source de preuve du projet pour tout bug de comportement.
    pub(crate) fn basculer_ban_ecran(&mut self, screen: usize) {
        if self.rotation.ecran_noir {
            return;
        }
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
        if self.rotation.ecran_noir {
            return;
        }
        // Ecran hors borne et chemin vide (convention d'ecran noir) sont le
        // meme cas : `basculer` rend `Rien` sur un chemin vide.
        let courant = self
            .media
            .current_batch
            .get(screen)
            .cloned()
            .unwrap_or_default();
        match self.basculer_favori(&courant) {
            crate::favoris::ActionFavori::Rien => {
                diag::log(&format!("tray favori ignore: ecran {screen} sans fond"));
            }
            crate::favoris::ActionFavori::Ajouter => {
                diag::log(&format!("tray favori: ajouter ecran {screen}"));
            }
            crate::favoris::ActionFavori::Retirer => {
                diag::log(&format!("tray favori: retirer ecran {screen}"));
            }
        }
    }

    /// Bascule favori pour un chemin (table etendue, Parametres, ecran/tray).
    /// Persiste et pose le statut metier ; `Rien` est un no-op.
    pub(crate) fn basculer_favori(&mut self, path: &Path) -> crate::favoris::ActionFavori {
        let action = crate::favoris::basculer(&mut self.state.favoris, path);
        match action {
            crate::favoris::ActionFavori::Rien => {}
            crate::favoris::ActionFavori::Ajouter | crate::favoris::ActionFavori::Retirer => {
                self.persist_state();
                self.poser_detaille_favori(action, path);
                if self.config.hors_favoris_actif {
                    self.refresh();
                }
            }
        }
        action
    }

    fn poser_detaille_favori(&mut self, action: crate::favoris::ActionFavori, path: &Path) {
        let cle = match action {
            crate::favoris::ActionFavori::Ajouter => TrKey::TrayActionFavoriAjouter,
            crate::favoris::ActionFavori::Retirer => TrKey::TrayActionFavoriRetirer,
            crate::favoris::ActionFavori::Rien => return,
        };
        let libelle = tr(self.interface.lang, cle);
        self.interface.status.poser_detaille(
            libelle,
            format!("{libelle} : {}", nom_fichier(path)),
            NiveauStatut::Info,
        );
    }

    /// Envoie `path` a la Corbeille et retire l'image de la rotation.
    /// Retourne `true` si le fichier a bien ete envoye a la Corbeille.
    pub(crate) fn recycle(&mut self, path: PathBuf, screen: usize, kind: ReviewKind) -> bool {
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
                    // Même règle que ban+remplacer : l'image posée à la place
                    // du fond jeté tient un intervalle complet. Sans ça, elle
                    // ne vit que le reliquat du tick déjà armé (souvent ~1 s
                    // quand une vidéo occupait l'écran).
                    self.rearm_timer();
                } else {
                    self.persist_state();
                }
                let libelle = tr(self.interface.lang, TrKey::StatutImageEnvoyeeCorbeille);
                self.interface.status.poser_detaille(
                    libelle,
                    format!("{libelle} : {}", nom_fichier(&path)),
                    NiveauStatut::Info,
                );
                true
            }
            Err(e) => {
                let prefixe = tr(self.interface.lang, TrKey::PrefixeErreurCorbeille);
                self.interface.status.poser_detaille(
                    format!("{prefixe}{e}"),
                    format!("{prefixe}{} : {e}", nom_fichier(&path)),
                    NiveauStatut::Erreur,
                );
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    use crate::app_update::tests_support::fixture_test;

    #[test]
    fn ban_remplacer_rearme_un_intervalle_complet() {
        let mut app = fixture_test();
        app.config.interval_secs = 10;
        app.rotation.next_tick = Instant::now() + Duration::from_secs(1);

        app.ban(PathBuf::from("image.jpg"), 0, EffetBan::Remplacer);

        let restant = app
            .rotation
            .next_tick
            .saturating_duration_since(Instant::now());
        assert!(
            restant >= Duration::from_secs(8),
            "après ban+remplacer le tick restant doit être un intervalle plein, pas le reliquat; restant={restant:?}"
        );
        assert!(restant <= Duration::from_secs(10));
    }

    #[test]
    fn corbeille_courante_rearme_un_intervalle_complet() {
        let mut app = fixture_test();
        app.config.interval_secs = 10;
        app.rotation.next_tick = Instant::now() + Duration::from_secs(1);

        let path =
            std::env::temp_dir().join(format!("vitral-recycle-test-{}.txt", std::process::id()));
        std::fs::write(&path, b"x").unwrap();
        assert!(app.recycle(path, 0, ReviewKind::Current));

        let restant = app
            .rotation
            .next_tick
            .saturating_duration_since(Instant::now());
        assert!(
            restant >= Duration::from_secs(8),
            "après corbeille du fond courant le tick restant doit être un intervalle plein, pas le reliquat; restant={restant:?}"
        );
        assert!(restant <= Duration::from_secs(10));
    }

    #[test]
    fn ban_sous_noir_est_noop() {
        let mut app = fixture_test();
        app.rotation.running = true;
        app.rotation.ecran_noir = true;
        let tick = app.rotation.next_tick;
        app.ban(PathBuf::from("image.jpg"), 0, EffetBan::Remplacer);
        assert!(app.config.banned.is_empty());
        assert_eq!(app.rotation.next_tick, tick);
        assert!(app.rotation.ecran_noir);
    }
}
