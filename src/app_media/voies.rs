//! Voies de l'interface Moderne : ce que l'on sait de chaque ecran, et les
//! gestes manuels qui n'en touchent qu'un (jalon P de
//! docs/specs/2026-10-02-interface-moderne-v2.md).
//!
//! Deux verites sont tenues separement :
//! - `current_batch`, le dernier media ENREGISTRE : le tick, le tray et
//!   l'historique ne connaissent que lui, un echec ne le modifie pas ;
//! - `VoiesState::tentatives`, le resultat de la derniere pose TENTEE.
//!
//! Tout vit en memoire : rien n'est ajoute a `config.json` ni a `state.json`.

use std::path::{Path, PathBuf};

use crate::app_interface::NiveauStatut;
use crate::diag;
use crate::favoris;
use crate::historique::historique_session::HistoriqueSession;
use crate::i18n::{tr, TrKey};
use crate::plein_ecran;
use crate::rotation::{tirer_existant, MAX_TENTATIVES_TIRAGE};
use crate::scanner;
use crate::wallpaper;
use crate::App;

/// Resultat de la derniere tentative de pose sur un ecran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Pose demandee, pas encore executee.
    EnCours,
    /// Image : `GetWallpaper` rend le chemin pose. Confirme un chemin, pas
    /// des pixels.
    Confirme,
    /// Image acceptee par le shell, relecture impossible ou non refaite.
    NonRelu,
    /// Video : mpv a demarre. Ne dit pas qu'elle est a l'ecran.
    Lancee,
    EchecImage,
    EchecMoniteur,
    EchecVideo,
}

impl Verdict {
    pub(crate) fn est_echec(self) -> bool {
        matches!(
            self,
            Self::EchecImage | Self::EchecMoniteur | Self::EchecVideo
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tentative {
    pub(crate) chemin: PathBuf,
    pub(crate) verdict: Verdict,
}

/// Fichier choisi pour un ecran, pas encore pose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choix {
    pub(crate) chemin: PathBuf,
    /// Chemin d'appareil du moniteur vise, capture a l'ouverture du choix :
    /// un numero d'ecran peut changer de moniteur entre-temps.
    moniteur: String,
    /// Fichier pris hors des dossiers du profil (provenance affichee).
    pub(crate) hors_dossiers: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SourceChoix {
    #[default]
    Historique,
    Favoris,
}

/// Ligne de la liste de choix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LigneChoix {
    pub(crate) chemin: PathBuf,
    /// Heure de la pose de session, absente pour les favoris et pour
    /// l'historique relu au demarrage.
    pub(crate) at: Option<i64>,
}

/// Liste de choix ouverte pour un ecran. Les lignes sont composees a
/// l'ouverture : aucune relecture pendant qu'elle est affichee.
pub(crate) struct ChoixOuvert {
    pub(crate) ecran: usize,
    moniteur: String,
    pub(crate) source: SourceChoix,
    pub(crate) lignes: Vec<LigneChoix>,
}

struct PoseDemandee {
    ecran: usize,
    choix: Choix,
    /// Tentative a remettre si la pose est abandonnee avant execution.
    avant: Option<Tentative>,
    frames: u8,
}

#[derive(Default)]
pub(crate) struct VoiesState {
    tentatives: Vec<Option<Tentative>>,
    choix: Vec<Option<Choix>>,
    pub(crate) ouvert: Option<ChoixOuvert>,
    pose_demandee: Option<PoseDemandee>,
}

fn ecrire<T>(liste: &mut Vec<Option<T>>, ecran: usize, valeur: Option<T>) -> Option<T> {
    if liste.len() <= ecran {
        liste.resize_with(ecran + 1, || None);
    }
    std::mem::replace(&mut liste[ecran], valeur)
}

impl VoiesState {
    pub(crate) fn tentative(&self, ecran: usize) -> Option<&Tentative> {
        self.tentatives.get(ecran)?.as_ref()
    }

    pub(crate) fn choix(&self, ecran: usize) -> Option<&Choix> {
        self.choix.get(ecran)?.as_ref()
    }

    pub(super) fn noter(&mut self, ecran: usize, chemin: &Path, verdict: Verdict) {
        let tentative = Tentative {
            chemin: chemin.to_path_buf(),
            verdict,
        };
        ecrire(&mut self.tentatives, ecran, Some(tentative));
    }

    /// L'ecran vient de passer au noir : la derniere tentative ne dit plus rien
    /// de ce qu'il montre.
    pub(super) fn oublier(&mut self, ecran: usize) {
        ecrire(&mut self.tentatives, ecran, None);
    }

    pub(super) fn oublier_tout(&mut self) {
        self.tentatives.clear();
    }
}

/// Ce qu'une voie affiche, deduit des deux verites tenues separement.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct VueVoie {
    pub(crate) fichier: PathBuf,
    pub(crate) verdict: Option<Verdict>,
    /// Dernier media enregistre, a rappeler quand `fichier` n'est que tente.
    pub(crate) dernier: Option<PathBuf>,
}

pub(crate) fn vue_voie(courant: &Path, tentative: Option<&Tentative>) -> VueVoie {
    let enregistre = (!courant.as_os_str().is_empty()).then(|| courant.to_path_buf());
    match tentative {
        Some(t) if t.verdict.est_echec() => VueVoie {
            fichier: t.chemin.clone(),
            verdict: Some(t.verdict),
            dernier: enregistre,
        },
        Some(t) if t.verdict == Verdict::EnCours || t.chemin == courant => VueVoie {
            fichier: t.chemin.clone(),
            verdict: Some(t.verdict),
            dernier: None,
        },
        _ => VueVoie {
            fichier: courant.to_path_buf(),
            verdict: None,
            dernier: None,
        },
    }
}

/// Pourquoi un choix ne peut pas etre pose maintenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refus {
    /// Rotation arretee ou ecran noir : les voies ne commandent rien.
    Inactif,
    DejaAffiche,
    /// L'option « Plusieurs videos » est decochee et une video tourne ailleurs.
    AutreVideo,
}

pub(crate) fn refus_pose(
    actif: bool,
    vue: &VueVoie,
    choisi: &Path,
    video_permise: bool,
) -> Option<Refus> {
    if !actif || vue.verdict == Some(Verdict::EnCours) {
        Some(Refus::Inactif)
    } else if vue.fichier == choisi && !vue.verdict.is_some_and(Verdict::est_echec) {
        Some(Refus::DejaAffiche)
    } else if scanner::is_video(choisi) && !video_permise {
        Some(Refus::AutreVideo)
    } else {
        None
    }
}

/// Vrai si le scan des dossiers peut avoir livre `chemin`.
pub(super) fn dans_les_dossiers(chemin: &Path, dossiers: &[PathBuf], recursif: bool) -> bool {
    let profondeur = if recursif { usize::MAX } else { 1 };
    chemin
        .ancestors()
        .skip(1)
        .take(profondeur)
        .map(crate::paths::cle_comparaison)
        .any(|parent| {
            dossiers
                .iter()
                .any(|d| crate::paths::cle_comparaison(d) == parent)
        })
}

/// Historique d'un ecran : fond courant, poses de session, puis historique
/// persiste. Sans doublon ni banni.
fn lignes_historique(
    ecran: usize,
    courant: &Path,
    session: &HistoriqueSession,
    persiste: &[PathBuf],
    bannis: &[PathBuf],
) -> Vec<LigneChoix> {
    let ligne = |chemin: &Path, at| LigneChoix {
        chemin: chemin.to_path_buf(),
        at,
    };
    let poses = session.entrees.iter().filter(|e| e.ecran == ecran);
    let heure_courant = poses.clone().find(|e| e.path == courant).map(|e| e.at);
    let mut deja = std::collections::HashSet::new();
    std::iter::once(ligne(courant, heure_courant))
        .chain(poses.map(|e| ligne(&e.path, Some(e.at))))
        .chain(persiste.iter().map(|p| ligne(p, None)))
        .filter(|l| !l.chemin.as_os_str().is_empty() && !bannis.contains(&l.chemin))
        .filter(|l| deja.insert(l.chemin.clone()))
        .collect()
}

fn lignes_favoris(favoris: &[PathBuf], bannis: &[PathBuf]) -> Vec<LigneChoix> {
    favoris
        .iter()
        .rev()
        .filter(|p| !p.as_os_str().is_empty() && !bannis.contains(p))
        .map(|p| LigneChoix {
            chemin: p.clone(),
            at: None,
        })
        .collect()
}

impl App {
    /// Vrai si les commandes par ecran agissent : rotation lancee, sans ecran
    /// noir. Une pause ne les bloque pas.
    pub(crate) fn voies_actives(&self) -> bool {
        self.rotation.running && !self.rotation.ecran_noir
    }

    pub(crate) fn ecran_fige(&self, ecran: usize) -> bool {
        plein_ecran::doit_pauser_ecran(
            self.config.pause_plein_ecran,
            &self.rotation.ecrans_plein_ecran,
            ecran,
        )
    }

    /// Une video peut etre posee sur `ecran` : option « Plusieurs videos »
    /// cochee, ou aucune video sur un autre ecran.
    pub(crate) fn video_permise(&self, ecran: usize) -> bool {
        self.config.multi_videos || self.media.videos.iter().all(|v| v.screen == ecran)
    }

    pub(crate) fn vue_voie(&self, ecran: usize) -> VueVoie {
        let courant = self.media.current_batch.get(ecran);
        vue_voie(
            courant.map_or(Path::new(""), PathBuf::as_path),
            self.media.voies.tentative(ecran),
        )
    }

    fn composer_choix(&self, ecran: usize, source: SourceChoix) -> Vec<LigneChoix> {
        match source {
            SourceChoix::Historique => lignes_historique(
                ecran,
                self.media
                    .current_batch
                    .get(ecran)
                    .map_or(Path::new(""), PathBuf::as_path),
                &self.historique_state.session,
                self.historique_state
                    .historique
                    .get(ecran)
                    .map_or(&[], Vec::as_slice),
                &self.config.banned,
            ),
            SourceChoix::Favoris => lignes_favoris(&self.state.favoris, &self.config.banned),
        }
    }

    /// Ouvre la liste de choix de `ecran`. Ne pose rien.
    pub(crate) fn ouvrir_choix(&mut self, ecran: usize) {
        let Ok(moniteur) = wallpaper::monitor_path(&self.media.dw, ecran as u32) else {
            self.signaler_ecran_absent();
            return;
        };
        let source = SourceChoix::default();
        self.media.voies.ouvert = Some(ChoixOuvert {
            ecran,
            moniteur,
            source,
            lignes: self.composer_choix(ecran, source),
        });
    }

    pub(crate) fn changer_source_choix(&mut self, source: SourceChoix) {
        let Some(ecran) = self.media.voies.ouvert.as_ref().map(|o| o.ecran) else {
            return;
        };
        let lignes = self.composer_choix(ecran, source);
        if let Some(ouvert) = self.media.voies.ouvert.as_mut() {
            ouvert.source = source;
            ouvert.lignes = lignes;
        }
    }

    /// Retient `chemin` pour l'ecran dont la liste est ouverte, sans le poser.
    pub(crate) fn choisir(&mut self, chemin: PathBuf) {
        let Some(ouvert) = self.media.voies.ouvert.take() else {
            return;
        };
        let hors_dossiers =
            !dans_les_dossiers(&chemin, &self.config.folders, self.config.recursive);
        let choix = Choix {
            chemin,
            moniteur: ouvert.moniteur,
            hors_dossiers,
        };
        ecrire(&mut self.media.voies.choix, ouvert.ecran, Some(choix));
    }

    /// Selecteur de fichier de la liste de choix.
    pub(crate) fn parcourir_choix(&mut self) {
        let extensions: Vec<&str> = scanner::IMAGE_EXTENSIONS
            .iter()
            .chain(scanner::VIDEO_EXTENSIONS)
            .copied()
            .collect();
        let fichier = rfd::FileDialog::new()
            .add_filter(crate::APP_NAME, &extensions)
            .pick_file();
        if let Some(chemin) = fichier {
            if self.fichier_posable(&chemin) {
                self.choisir(chemin);
            } else {
                self.signaler_fichier_refuse();
            }
        }
    }

    fn fichier_posable(&self, chemin: &Path) -> bool {
        scanner::is_media(chemin)
            && !self.config.banned.iter().any(|b| b == chemin)
            && chemin.is_file()
    }

    fn signaler_fichier_refuse(&mut self) {
        self.interface.status.poser(
            tr(self.interface.lang, TrKey::StatutFichierRefuse),
            NiveauStatut::Avertissement,
        );
    }

    fn signaler_ecran_absent(&mut self) {
        self.interface.status.poser(
            tr(self.interface.lang, TrKey::StatutEcranAbsent),
            NiveauStatut::Avertissement,
        );
    }

    pub(crate) fn retirer_choix(&mut self, ecran: usize) {
        ecrire(&mut self.media.voies.choix, ecran, None);
    }

    /// Ferme la liste et oublie tous les choix en attente.
    pub(crate) fn annuler_choix(&mut self) {
        self.media.voies.ouvert = None;
        self.media.voies.choix.clear();
    }

    /// Arme la pose du fichier choisi pour `ecran`. Elle s'execute une frame
    /// plus tard, pour que « En cours » soit peint avant l'appel au shell ou
    /// le lancement de mpv, qui bloquent le fil d'interface.
    pub(crate) fn demander_pose(&mut self, ecran: usize) {
        if self.media.voies.pose_demandee.is_some() {
            return;
        }
        let Some(choix) = self.media.voies.choix(ecran).cloned() else {
            return;
        };
        let vue = self.vue_voie(ecran);
        let actif = self.voies_actives();
        if refus_pose(actif, &vue, &choix.chemin, self.video_permise(ecran)).is_some() {
            return;
        }
        self.retirer_choix(ecran);
        let avant = self.media.voies.tentative(ecran).cloned();
        self.media
            .voies
            .noter(ecran, &choix.chemin, Verdict::EnCours);
        self.media.voies.pose_demandee = Some(PoseDemandee {
            ecran,
            choix,
            avant,
            frames: 0,
        });
    }

    /// Execute la pose armee par `demander_pose` si une frame l'a montree.
    /// Rend vrai tant qu'il reste une pose a executer.
    pub(crate) fn avancer_pose_demandee(&mut self) -> bool {
        let Some(demande) = self.media.voies.pose_demandee.as_mut() else {
            return false;
        };
        if demande.frames == 0 {
            demande.frames = 1;
            return true;
        }
        if let Some(demande) = self.media.voies.pose_demandee.take() {
            self.executer_pose(demande);
        }
        false
    }

    fn executer_pose(&mut self, demande: PoseDemandee) {
        let PoseDemandee {
            ecran,
            choix,
            avant,
            ..
        } = demande;
        ecrire(&mut self.media.voies.tentatives, ecran, avant);
        if !self.voies_actives() {
            return;
        }
        let Some(cible) = wallpaper::index_moniteur(&self.media.dw, &choix.moniteur) else {
            self.signaler_ecran_absent();
            return;
        };
        if !self.fichier_posable(&choix.chemin) {
            self.signaler_fichier_refuse();
            return;
        }
        diag::log(&format!("action: poser un choix ecran {cible}"));
        self.poser_sur_ecran(cible, &choix.chemin);
    }

    /// Pose `chemin` sur ce seul ecran. Ne passe ni par le suivant global, ni
    /// par `kill_all_videos`, ni par `apply_batch_on`.
    ///
    /// La video deja en place n'est coupee qu'apres une pose reussie : en cas
    /// d'echec, elle continue. Rend vrai si le fond est pose.
    fn poser_sur_ecran(&mut self, ecran: usize, chemin: &Path) -> bool {
        let avait_video = self.media.videos.iter().any(|v| v.screen == ecran);
        let erreur = self.apply_media_on(ecran, chemin);
        let pose = erreur.is_none();
        match erreur {
            None => {
                if avait_video {
                    // La session remplacee precede la nouvelle dans la liste.
                    self.kill_video_on_screen(ecran);
                }
                // Le present a change : « Suivant » ne doit plus rejouer un
                // retour en arriere commence avant ce geste.
                if favoris::doit_marquer_vu(self.config.favoris_actif)
                    && self.media.seen.contains(chemin)
                {
                    if let Some(playlist) = self.media.playlist.as_mut() {
                        playlist.remove(chemin);
                    }
                }
                self.historique_state.recul_index = 0;
                self.historique_state.lot_avant_recul.clear();
                self.tenir_un_intervalle();
            }
            Some(e) => self.interface.status.journaliser(&e),
        }
        for v in &self.media.videos {
            v.raise();
        }
        self.persist_state();
        pose
    }

    /// Le media qui vient d'etre pose a la main tient un intervalle complet de
    /// temps actif. En pause, l'intervalle plein est mis en reserve : il ne
    /// commence a s'ecouler qu'a la reprise.
    fn tenir_un_intervalle(&mut self) {
        match self.rotation.pause_reste.as_mut() {
            Some(reste) => {
                *reste = std::time::Duration::from_secs(self.config.interval_secs);
            }
            None => self.rearm_timer(),
        }
    }

    /// Fond suivant sur un seul ecran : tire dans la playlist, laisse les
    /// autres ecrans et leur video en place, garde la pause.
    ///
    /// Sans media a tirer, l'ecran garde son fond : ce geste ne noircit rien
    /// et n'arrete pas la rotation. Rend vrai si un fond a ete pose.
    pub(crate) fn suivant_sur_ecran(&mut self, ecran: usize) -> bool {
        if !self.voies_actives() || self.ecran_fige(ecran) || !self.ecran_utilisable(ecran) {
            return false;
        }
        diag::log(&format!("action: fond suivant ecran {ecran}"));
        match self.tirer_pour_ecran(ecran) {
            Some(chemin) => self.poser_sur_ecran(ecran, &chemin),
            None => {
                self.interface.status.poser(
                    tr(self.interface.lang, TrKey::StatutRienPourCetEcran),
                    NiveauStatut::Avertissement,
                );
                false
            }
        }
    }

    /// `suivant_sur_ecran` pour le pipe local. `display` part de 1, comme M1
    /// et M2 dans l'interface. Refuse tant qu'une pose est en cours sur cet
    /// ecran, comme le bouton.
    pub(crate) fn advance_display(&mut self, display: u64) -> crate::acp::DecisionPasEcran {
        use crate::acp::DecisionPasEcran;
        let decision =
            crate::acp::decider_pas_ecran(self.voies_actives(), self.media.monitor_count, display);
        if let DecisionPasEcran::Appliquer { ecran } = decision {
            let en_cours = self.vue_voie(ecran).verdict == Some(Verdict::EnCours);
            if en_cours || !self.suivant_sur_ecran(ecran) {
                return DecisionPasEcran::Refuse;
            }
        }
        decision
    }

    fn tirer_pour_ecran(&mut self, ecran: usize) -> Option<PathBuf> {
        self.recharger_favoris_si_epuises();
        let video_permise = self.video_permise(ecran);
        let playlist = self.media.playlist.as_mut()?;
        let accepte = |p: &Path| video_permise || !scanner::is_video(p);
        tirer_existant(
            &mut || playlist.next_matching(&accepte),
            &|p: &Path| p.exists(),
            &mut |p: &Path| {
                diag::log(&format!(
                    "fichier disparu retire du tirage: {}",
                    p.display()
                ))
            },
            MAX_TENTATIVES_TIRAGE,
        )
    }

    /// Mode favoris : une playlist epuisee est rechargee depuis la liste
    /// globale au lieu d'arreter la rotation (voir `favoris::doit_recharger`).
    /// Rend vrai si la source rechargee est vide.
    pub(super) fn recharger_favoris_si_epuises(&mut self) -> bool {
        let epuisee = self
            .media
            .playlist
            .as_ref()
            .map(|p| p.is_exhausted())
            .unwrap_or(true);
        if !favoris::doit_recharger(self.config.favoris_actif, epuisee) {
            return false;
        }
        let source = favoris::source_playlist(
            &self.state.favoris,
            &self.config.banned,
            &self.media.unreadable,
            &|p: &Path| p.exists(),
        );
        let vide = source.is_empty();
        diag::log(&format!(
            "mode favoris: playlist epuisee, rechargement ({} favoris retenus)",
            source.len()
        ));
        self.media.playlist = Some(scanner::Playlist::new(source));
        vide
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_update::tests_support::fixture_test;
    use crate::video::VideoSession;
    use std::time::{Duration, Instant};

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    fn tentative(chemin: &str, verdict: Verdict) -> Tentative {
        Tentative {
            chemin: p(chemin),
            verdict,
        }
    }

    fn app_en_marche() -> App {
        let mut app = fixture_test();
        let n = 2;
        app.media.current_batch = vec![p("affiche.jpg"); n];
        app.media.previous_batch = vec![PathBuf::new(); n];
        app.historique_state.historique = vec![Vec::new(); n];
        app.rotation.running = true;
        app
    }

    /// Ouvre la liste sans passer par le shell : le resultat ne depend pas
    /// des moniteurs de la machine de test.
    fn ouvrir(app: &mut App, ecran: usize) {
        app.media.voies.ouvert = Some(ChoixOuvert {
            ecran,
            moniteur: "absent".into(),
            source: SourceChoix::default(),
            lignes: Vec::new(),
        });
    }

    #[test]
    fn un_echec_montre_la_tentative_et_rappelle_le_dernier_enregistre() {
        let t = tentative("choisi.jpg", Verdict::EchecImage);
        let vue = vue_voie(&p("affiche.jpg"), Some(&t));
        assert_eq!(vue.fichier, p("choisi.jpg"));
        assert_eq!(vue.verdict, Some(Verdict::EchecImage));
        assert_eq!(vue.dernier, Some(p("affiche.jpg")));
        assert_eq!(vue_voie(&p(""), Some(&t)).dernier, None);
    }

    #[test]
    fn un_verdict_ne_vaut_que_pour_le_fichier_tente() {
        let t = tentative("ancien.jpg", Verdict::Confirme);
        let vue = vue_voie(&p("affiche.jpg"), Some(&t));
        assert_eq!(vue.fichier, p("affiche.jpg"));
        assert_eq!(vue.verdict, None, "jamais deduit du lot interne");
        let t = tentative("affiche.jpg", Verdict::NonRelu);
        assert_eq!(
            vue_voie(&p("affiche.jpg"), Some(&t)).verdict,
            Some(Verdict::NonRelu)
        );
    }

    #[test]
    fn poser_refuse_le_fichier_deja_affiche_sauf_apres_un_echec() {
        let affiche = vue_voie(&p("a.jpg"), Some(&tentative("a.jpg", Verdict::Confirme)));
        assert_eq!(
            refus_pose(true, &affiche, &p("a.jpg"), true),
            Some(Refus::DejaAffiche)
        );
        assert_eq!(refus_pose(true, &affiche, &p("b.jpg"), true), None);
        let echec = vue_voie(&p("a.jpg"), Some(&tentative("b.jpg", Verdict::EchecImage)));
        assert_eq!(refus_pose(true, &echec, &p("b.jpg"), true), None);
        assert_eq!(refus_pose(true, &echec, &p("a.jpg"), true), None);
    }

    #[test]
    fn poser_refuse_hors_rotation_pendant_une_pose_et_une_seconde_video() {
        let vue = vue_voie(&p("a.jpg"), None);
        assert_eq!(
            refus_pose(false, &vue, &p("b.jpg"), true),
            Some(Refus::Inactif)
        );
        assert_eq!(
            refus_pose(true, &vue, &p("b.mp4"), false),
            Some(Refus::AutreVideo)
        );
        assert_eq!(refus_pose(true, &vue, &p("b.jpg"), false), None);
        let en_cours = vue_voie(&p("a.jpg"), Some(&tentative("b.jpg", Verdict::EnCours)));
        assert_eq!(
            refus_pose(true, &en_cours, &p("c.jpg"), true),
            Some(Refus::Inactif)
        );
    }

    #[test]
    fn provenance_suit_la_portee_du_scan() {
        let dossiers = [p(r"C:\Photos")];
        assert!(dans_les_dossiers(&p(r"c:\photos\a.jpg"), &dossiers, false));
        assert!(!dans_les_dossiers(
            &p(r"C:\Photos\ete\a.jpg"),
            &dossiers,
            false
        ));
        assert!(dans_les_dossiers(
            &p(r"C:\Photos\ete\a.jpg"),
            &dossiers,
            true
        ));
        assert!(!dans_les_dossiers(&p(r"C:\Photos2\a.jpg"), &dossiers, true));
    }

    #[test]
    fn historique_d_un_ecran_sans_doublon_ni_banni() {
        let mut session = HistoriqueSession::default();
        session.pousser(1, p("b.jpg"), 10);
        session.pousser(0, p("autre.jpg"), 11);
        session.pousser(1, p("banni.jpg"), 12);
        session.pousser(1, p("b.jpg"), 13);
        session.pousser(1, p("courant.jpg"), 14);
        let lignes = lignes_historique(
            1,
            &p("courant.jpg"),
            &session,
            &[p("b.jpg"), p("ancien.jpg")],
            &[p("banni.jpg")],
        );
        let vues: Vec<(&str, Option<i64>)> = lignes
            .iter()
            .map(|l| (l.chemin.to_str().unwrap(), l.at))
            .collect();
        assert_eq!(
            vues,
            vec![
                ("courant.jpg", Some(14)),
                ("b.jpg", Some(13)),
                ("ancien.jpg", None)
            ]
        );
    }

    #[test]
    fn favoris_du_plus_recent_au_plus_ancien_sans_les_bannis() {
        let lignes = lignes_favoris(&[p("a.jpg"), p("b.jpg"), p("c.jpg")], &[p("b.jpg")]);
        let chemins: Vec<PathBuf> = lignes.into_iter().map(|l| l.chemin).collect();
        assert_eq!(chemins, vec![p("c.jpg"), p("a.jpg")]);
    }

    #[test]
    fn choisir_ne_change_rien_a_l_ecran() {
        let mut app = app_en_marche();
        let _ = std::fs::remove_file(&app.state_path);
        let lot = app.media.current_batch.clone();
        let tick = app.rotation.next_tick;
        ouvrir(&mut app, 0);
        app.choisir(p(r"C:\ailleurs\choisi.jpg"));

        assert!(app.media.voies.ouvert.is_none());
        let choix = app.media.voies.choix(0).expect("choix retenu");
        assert_eq!(choix.chemin, p(r"C:\ailleurs\choisi.jpg"));
        assert!(choix.hors_dossiers);
        assert_eq!(app.media.current_batch, lot);
        assert_eq!(app.rotation.next_tick, tick);
        assert!(app.media.voies.tentative(0).is_none());
        assert!(!app.state_path.exists());
    }

    #[test]
    fn la_pose_attend_une_frame_puis_s_abandonne_si_la_rotation_s_arrete() {
        let mut app = app_en_marche();
        let avant = tentative("affiche.jpg", Verdict::Confirme);
        app.media.voies.noter(0, &avant.chemin, avant.verdict);
        ouvrir(&mut app, 0);
        app.choisir(p("choisi.jpg"));
        app.demander_pose(0);
        assert_eq!(app.vue_voie(0).verdict, Some(Verdict::EnCours));
        assert!(app.media.voies.choix(0).is_none());

        assert!(app.avancer_pose_demandee(), "une frame peint En cours");
        app.rotation.running = false;
        assert!(!app.avancer_pose_demandee());

        assert_eq!(app.media.voies.tentative(0), Some(&avant));
        assert_eq!(app.media.current_batch[0], p("affiche.jpg"));
    }

    #[test]
    fn un_moniteur_disparu_n_est_pas_remplace_par_un_autre() {
        let mut app = app_en_marche();
        ouvrir(&mut app, 0);
        app.choisir(p("choisi.jpg"));
        app.demander_pose(0);
        app.avancer_pose_demandee();
        app.avancer_pose_demandee();
        assert_eq!(app.media.current_batch[0], p("affiche.jpg"));
        assert!(app.media.voies.tentative(0).is_none());
    }

    #[test]
    fn un_echec_video_garde_l_enregistre_l_ancienne_video_et_le_minuteur() {
        // mpv.exe est absent a cote du binaire de test : la video echoue.
        let mut app = app_en_marche();
        app.historique_state.recul_index = 2;
        app.media
            .videos
            .push(VideoSession::factice(&p("ancienne.mp4"), 0));
        let tick = app.rotation.next_tick;

        app.poser_sur_ecran(0, &p("nouvelle.mp4"));

        assert_eq!(
            app.media.voies.tentative(0),
            Some(&tentative("nouvelle.mp4", Verdict::EchecVideo))
        );
        assert_eq!(app.media.current_batch[0], p("affiche.jpg"));
        assert_eq!(app.media.videos.len(), 1);
        assert_eq!(app.media.videos[0].path, p("ancienne.mp4"));
        assert_eq!(app.rotation.next_tick, tick);
        assert_eq!(app.historique_state.recul_index, 2);
        let _ = std::fs::remove_file(&app.state_path);
    }

    #[test]
    fn la_retenue_est_un_intervalle_plein_en_marche_comme_en_pause() {
        let mut app = app_en_marche();
        app.config.interval_secs = 100;
        app.tenir_un_intervalle();
        let restant = app
            .rotation
            .next_tick
            .saturating_duration_since(Instant::now());
        assert!(restant > Duration::from_secs(95));

        app.rotation.pause_reste = Some(Duration::from_secs(3));
        let tick = app.rotation.next_tick;
        app.tenir_un_intervalle();
        assert_eq!(app.rotation.pause_reste, Some(Duration::from_secs(100)));
        assert_eq!(app.rotation.next_tick, tick, "gele pendant la pause");
    }

    #[test]
    fn suivant_par_ecran_sans_stock_ne_noircit_rien() {
        let mut app = app_en_marche();
        app.media.playlist = Some(scanner::Playlist::new(Vec::new()));
        app.media
            .videos
            .push(VideoSession::factice(&p("autre.mp4"), 99));
        let lot = app.media.current_batch.clone();

        assert!(!app.suivant_sur_ecran(0));

        assert!(app.rotation.running);
        assert_eq!(app.media.current_batch, lot);
        assert_eq!(app.media.videos.len(), 1, "l'autre ecran garde sa video");
    }

    #[test]
    fn le_pipe_refuse_un_ecran_sans_rien_poser() {
        use crate::acp::DecisionPasEcran;
        let mut app = app_en_marche();
        app.media.monitor_count = 2;
        app.media.playlist = Some(scanner::Playlist::new(Vec::new()));
        let lot = app.media.current_batch.clone();
        assert_eq!(app.advance_display(3), DecisionPasEcran::EcranInconnu);
        assert_eq!(app.advance_display(0), DecisionPasEcran::EcranInconnu);
        assert_eq!(app.advance_display(1), DecisionPasEcran::Refuse, "vide");
        app.rotation.ecran_noir = true;
        assert_eq!(app.advance_display(1), DecisionPasEcran::Refuse, "STOP");
        assert_eq!(app.media.current_batch, lot);
    }

    #[test]
    fn suivant_par_ecran_ne_tire_pas_une_seconde_video() {
        let mut app = app_en_marche();
        app.media
            .videos
            .push(VideoSession::factice(&p("autre.mp4"), 99));
        assert!(!app.video_permise(0));
        assert!(app.video_permise(99));
        app.config.multi_videos = true;
        assert!(app.video_permise(0));
    }

    #[test]
    fn suivant_par_ecran_ignore_l_arret_et_l_ecran_noir() {
        let mut app = app_en_marche();
        app.rotation.ecran_noir = true;
        app.suivant_sur_ecran(0);
        app.rotation.ecran_noir = false;
        app.rotation.running = false;
        app.suivant_sur_ecran(0);
        assert!(app.interface.status.visible_a(Instant::now()).is_none());
    }
}
