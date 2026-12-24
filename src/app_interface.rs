//! Bloc de domaine interface : langue, fenetre, mise en page, panneaux, zone
//! de notification, raccourcis globaux et garde mono-instance.
//!
//! Frontiere explicite avec les champs et blocs voisins : `App` ne porte
//! plus de champ d'interface a plat, la frontiere se resume desormais a la
//! racine persistee (`config`, `state`, qui restent sur `App`) et aux cinq
//! autres blocs de domaine (revue, historique, profils, rotation, media).
//! `InterfaceState` porte la langue effective (`lang`) ; la fenetre, la mise
//! en page et les panneaux : statut (`status`), demarrage automatique
//! (`launch_at_startup`), écran de veille Windows (`screen_saver_enabled`),
//! filtre et confirmation de la liste des dossiers
//! (`filter_input`, `confirm_remove_all`), visibilite des panneaux
//! (`show_filter`, `show_settings`), fermeture (`quitting`), masquage
//! (`hidden`) et surface a retrouver au reveil (`mode_avant_masquage`),
//! ancrage tray (`wants_tray_anchor`, `tray_anchor_frames`,
//! `wants_foreground_apres_tray`),
//! auto-resize (`wants_clamp`, `clamp_anchor_br`, `last_auto_size`,
//! `bottom_used_h`, `central_used_h`), textures (`stitch_tex`) et handle
//! Win32 de la fenetre principale (`hwnd`) ; la zone de notification
//! (`tray`, `tray_state_envoye`, `tray_lang_envoyee`, `tray_ecrans_envoye`) ;
//! les raccourcis globaux (`hotkeys`,
//! `hotkey_conflicts`, `hotkey_handler_set`, `capturing`) ; et la garde
//! mono-instance (`instance`).

/// Etat en memoire de la fenetre, de la mise en page et des panneaux,
/// regroupe hors de la racine plate de `App`.
pub(crate) struct InterfaceState {
    /// Langue effective de l'interface : config.language si deja choisie,
    /// sinon locale systeme detectee au demarrage. Source unique pour l'UI et
    /// le tray, mise a jour par le selecteur de langue.
    pub(crate) lang: crate::i18n::Lang,
    /// Interface effectivement peinte : `config.coquille`, ou le forcage de
    /// session `--legacy` / `--moderne` (voir `src/coquille.rs`).
    pub(crate) coquille: crate::config::Coquille,
    pub(crate) status: Statut,
    pub(crate) launch_at_startup: bool,
    /// Case « écran de veille », relue depuis Windows à l'ouverture des
    /// paramètres. Non persistée dans `config.json`.
    pub(crate) screen_saver_enabled: bool,
    /// Filtre textuel de la liste des dossiers (non persiste).
    pub(crate) filter_input: String,
    /// Confirmation en attente pour "Tout retirer" (les dossiers).
    pub(crate) confirm_remove_all: bool,
    /// Confirmation en attente pour « Tout recommencer » (onglet Dossiers).
    /// Non persisté. Exclusif de `confirm_remove_all`.
    pub(crate) confirm_reset_all: bool,
    /// Confirmation en attente pour l'activation de "historique memoire
    /// seule" (bande HISTORIQUE de l'onglet Avance) : passer la case a vrai
    /// vide l'historique persiste, donc la confirmation se pose avant
    /// d'ecrire la config, in-place dans la bande, sans fenetre modale (meme
    /// motif que `confirm_remove_all`).
    pub(crate) confirm_historique_memoire: bool,
    /// Confirmation in-place « Effacer l'historique de session » (vue étendue, filtre TOUT).
    /// Non persisté. N'écrit pas `state.json`.
    pub(crate) confirm_effacer_session: bool,
    /// Clic sur `N s` dans le pied : le TextEdit d'intervalle a le focus.
    /// Non persisté. Échap / blur / Entrée le remet à false.
    pub(crate) saisie_intervalle: bool,
    /// Panneau tri+filtre visible (bascule par le bouton Filtrer, non persiste).
    pub(crate) show_filter: bool,
    /// Page Parametres affichee a la place des panneaux habituels (non persiste,
    /// toujours false a l'ouverture de l'application).
    pub(crate) show_settings: bool,
    /// Editeur de couleurs deplie sous la bande THEME (non persiste : la page
    /// Parametres se rouvre toujours repliee).
    pub(crate) jetons_ouverts: bool,
    /// Onglet de la page Paramètres (non persiste, défaut Général).
    pub(crate) onglet_parametres: OngletParametres,
    /// Onglet de la table d'historique (vue etendue). Non persiste.
    pub(crate) filtre_etendu: FiltreEtendu,
    /// Vrai quand l'utilisateur a demande a quitter (autorise la fermeture).
    pub(crate) quitting: bool,
    /// Vrai quand la fenetre est "masquee" (deplacee hors ecran). eframe ne tourne
    /// pas la boucle d'une fenetre reellement cachee (Visible(false)) : on garde
    /// donc la fenetre visible mais hors ecran pour que rotation et menu tray
    /// continuent de fonctionner en arriere-plan.
    pub(crate) hidden: bool,
    /// Surface affichee au moment du dernier masquage, restituee telle quelle
    /// par `show_from_tray` (double-clic tray, en-tete du menu, reveil d'une
    /// seconde instance, raccourci Afficher/masquer). None tant que la fenetre
    /// n'a jamais ete masquee dans cette session -- notamment au lancement
    /// `--tray`, ou la fenetre nait masquee sans passer par `hide_to_tray` :
    /// le premier reveil ouvre alors le compact, comme avant ce lot.
    /// Non persiste : voir `ModeFenetre`.
    pub(crate) mode_avant_masquage: Option<ModeFenetre>,
    pub(crate) wants_tray_anchor: bool,
    /// Frames passees a attendre que l'ancrage tray soit effectivement
    /// observe (voir `ancrage_atteint`). Garde-fou : au-dela de
    /// TRAY_ANCHOR_MAX_FRAMES, on rend la main meme si l'OS n'a pas applique
    /// la position demandee.
    pub(crate) tray_anchor_frames: u8,
    /// Vrai apres un reveil explicite (`show_from_tray` : double-clic tray,
    /// raccourci Afficher/masquer). Le foreground Win32 n'est demande qu'une
    /// fois l'ancrage tray observe ; desarme par `hide_to_tray` ou apres
    /// activation. Jamais arme par la rotation, le flyout ou le demarrage.
    pub(crate) wants_foreground_apres_tray: bool,
    /// Vrai apres un auto-resize : une fois la taille stabilisee, replace la
    /// fenetre dans la zone de travail (une section depliee en mode compact
    /// agrandit la fenetre vers le bas, qui sortirait sinon sous la barre des
    /// taches).
    pub(crate) wants_clamp: bool,
    /// Coin bas-droit (outer, points logiques) memorise au debut d'un
    /// auto-resize, restitue une fois la taille stabilisee : la fenetre
    /// grandit et retrecit par le haut et par la gauche, son coin bas-droit
    /// restant pose au meme endroit (au-dessus de la barre des taches, cote
    /// tray).
    pub(crate) clamp_anchor_br: Option<egui::Pos2>,
    pub(crate) last_auto_size: Option<egui::Vec2>,
    /// Dernier centre physique (pixels) observé, pour journaliser un changement
    /// d'écran sans micro-arrondi DPI. Non persisté. Défaut `None`.
    pub(crate) dernier_centre_physique: Option<(i32, i32)>,
    pub(crate) bottom_used_h: f32,
    pub(crate) central_used_h: f32,
    /// Derniere palette appliquee par `apply_style` ; evite de reposer le
    /// theme egui a chaque frame quand rien n'a change.
    pub(crate) cached_palette: Option<crate::ds::Palette>,
    /// Textures bitmap stitch (icone appli + icones +1/+10 min). None avant le premier
    /// rendu (egui::Context requis pour creer les textures).
    pub(crate) stitch_tex: Option<crate::ui::StitchTextures>,
    /// HWND Win32 de la fenetre principale, resolu une seule fois a partir du
    /// `raw_window_handle` fourni par eframe (voir `update`). Stocke en isize
    /// (meme convention que `hwnd_raw` dans video.rs/workerw.rs) pour rester
    /// Send-neutre. None tant que non resolu, ou si le backend ne fournit pas
    /// un handle Win32 (degrade silencieusement : voir `appliquer_ex_style_masquage`).
    pub(crate) hwnd: Option<isize>,
    // --- Zone de notification ---
    /// Icone de zone de notification (None si creation echoue).
    pub(crate) tray: Option<crate::tray::Tray>,
    /// Dernier etat envoye au tray (running, next_tick, en_pause). Evite les
    /// appels set_icon/set_tooltip a chaque frame quand rien n'a change.
    pub(crate) tray_state_envoye: Option<(bool, std::time::Instant, bool)>,
    /// Derniere langue envoyee au tray (via `Tray::set_lang`). Evite de
    /// retexter le menu tray a chaque frame quand la langue n'a pas change.
    pub(crate) tray_lang_envoyee: Option<crate::i18n::Lang>,
    /// Dernier etat des sous-menus tray par ecran envoye (lot 2). Evite de
    /// reconstruire ces sous-menus natifs a chaque frame quand rien n'a
    /// change. Invalide au changement de langue (voir `sync_langue`).
    pub(crate) tray_ecrans_envoye: Option<Vec<crate::tray::EtatEcran>>,
    /// Derniere interface cochee dans le menu tray. Invalidee a chaque clic
    /// (Windows bascule la coche de lui-meme) et au changement de langue.
    pub(crate) tray_coquille_envoyee: Option<crate::config::Coquille>,
    /// Flyout egui au clic gauche tray (P2-5).
    pub(crate) flyout_tray_ouvert: bool,
    /// Ancrage physique (pixels ecran) du dernier clic gauche sur l'icone tray.
    pub(crate) flyout_tray_ancre: (i32, i32),
    /// Frames depuis l'ouverture du flyout (perte de focus ignoree frame 1).
    pub(crate) flyout_tray_frames: u8,
    // --- Fontes ---
    /// Vrai quand les fontes des SIX ecritures sont chargees, au lieu de la
    /// seule ecriture de `lang`. Elargissement temporaire, le temps que le
    /// selecteur de langue de Parametres > General soit a l'ecran : ces
    /// fontes pesent 25 Mo a elles deux (voir `app_update::fontes`).
    pub(crate) fontes_toutes_ecritures: bool,
    // --- Raccourcis globaux ---
    /// Gestionnaire de raccourcis globaux (None si init échoue).
    pub(crate) hotkeys: Option<crate::hotkeys::HotkeyManager>,
    /// Actions dont l'enregistrement a échoué (conflit ou combo invalide).
    pub(crate) hotkey_conflicts: Vec<crate::hotkeys::HotkeyAction>,
    /// Vrai une fois le handler GlobalHotKeyEvent installé (OnceCell).
    pub(crate) hotkey_handler_set: bool,
    /// Action en cours de capture (attend la prochaine touche pressée).
    pub(crate) capturing: Option<crate::hotkeys::HotkeyAction>,
    /// Etat (pas un evenement) : vrai quand la rotation est arretee faute de
    /// stock non vu (P0-5). Recalcule a chaque `appliquer_refresh` depuis
    /// `rotation::cycle_epuise`, retombe a `false` immediatement dans
    /// `action_reset_cycle` (avant meme la fin du `refresh` asynchrone).
    /// Pilote la persistance de la ligne message : tant qu'il est vrai, le
    /// message d'epuisement et son bouton de relance restent affiches sans
    /// TTL, au lieu de s'effacer avec un AFFICHER sans offrir d'action.
    pub(crate) cycle_epuise: bool,
    // --- Garde mono-instance ---
    /// Garde mono-instance : conserve les handles vivants et reveille la fenetre
    /// quand une seconde instance est lancee.
    pub(crate) instance: crate::instance::Primary,
    /// Écoute du signal de veille. N'ouvre le pipe qu'après `install`.
    pub(crate) veille: crate::screensaver::Host,
}

impl InterfaceState {
    /// Ferme le flyout tray s'il est ouvert.
    pub(crate) fn fermer_flyout_tray(&mut self) {
        self.flyout_tray_ouvert = false;
        self.flyout_tray_frames = 0;
    }

    /// Bascule le flyout tray a l'ancrage physique donne.
    pub(crate) fn basculer_flyout_tray(&mut self, x_physique: i32, y_physique: i32) {
        if self.flyout_tray_ouvert {
            self.fermer_flyout_tray();
        } else {
            self.flyout_tray_ouvert = true;
            self.flyout_tray_ancre = (x_physique, y_physique);
            self.flyout_tray_frames = 0;
        }
    }

    /// Ouvre Paramètres sans changer l'onglet (engrenage, tray, hotkey).
    pub(crate) fn ouvrir_parametres(&mut self) {
        self.show_settings = true;
        self.screen_saver_enabled = crate::screensaver::is_enabled();
    }

    /// CTA Paramètres de l'état vide (0 dossier) : atterrit sur Dossiers.
    pub(crate) fn ouvrir_parametres_onglet_dossiers(&mut self) {
        self.show_settings = true;
        self.onglet_parametres = OngletParametres::Dossiers;
    }

    pub(crate) fn armer_confirm_tout_recommencer(&mut self) {
        self.confirm_reset_all = true;
        self.confirm_remove_all = false;
    }

    pub(crate) fn armer_confirm_tout_retirer(&mut self) {
        self.confirm_remove_all = true;
        self.confirm_reset_all = false;
    }
}

/// Severite d'un message de la ligne de statut (P0-1). Determine la couleur
/// du temoin 7 px et la duree de vie du message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum NiveauStatut {
    /// Information courante (resultat d'un geste : ban, cycle, dossiers
    /// retires) : encre attenuee, effacement automatique. Les evenements de
    /// routine (scan, rotation) passent par `journaliser`, pas par cette ligne.
    #[default]
    Info,
    /// Avertissement (stock epuise, aucun fond precedent, dernier profil) :
    /// ambre, effacement automatique plus lent.
    Avertissement,
    /// Erreur (sauvegarde, corbeille, demarrage auto, lot en echec) :
    /// oxide_label, effacement automatique le plus lent. Elle disparait donc
    /// seule ; la trace durable est le journal de diagnostic, ou `poser_a`
    /// ecrit toute erreur.
    Erreur,
}

/// Duree de vie d'un message d'information (geste). 3 s : assez pour lire
/// une phrase courte dans la bande compacte, sans masquer les compteurs trop longtemps.
pub(crate) const STATUT_TTL_INFO: std::time::Duration = std::time::Duration::from_secs(3);
/// Duree de vie d'un avertissement : un cran au-dessus de l'info, assez
/// pour lire une phrase inattendue sans coller 10 s sur la bande.
pub(crate) const STATUT_TTL_AVERTISSEMENT: std::time::Duration = std::time::Duration::from_secs(5);
/// Duree de vie d'une erreur : la plus longue des trois, mais FINIE. Une
/// erreur qui restait affichee jusqu'au message suivant figeait la ligne de
/// statut de la vue compacte pour toute la session (un seul fichier illisible
/// suffisait). Le journal de diagnostic en garde la trace.
pub(crate) const STATUT_TTL_ERREUR: std::time::Duration = std::time::Duration::from_secs(8);

/// Message de la ligne de statut : texte, severite, instant de pose.
///
/// Contrat : `poser` n'affiche que le resultat d'un geste utilisateur ou une
/// panne. Un AFFICHER non-Erreur pose un hold jusqu'a la fin de son TTL : tout
/// `poser` non-Erreur pendant ce hold est redirige vers `journaliser`. Une
/// `Erreur` perce toujours le hold. Les trois severites s'effacent seules ;
/// toute erreur affichee est en outre portee au journal de diagnostic.
#[derive(Clone, Debug, Default)]
pub(crate) struct Statut {
    texte: String,
    niveau: NiveauStatut,
    /// None quand aucun message n'a jamais ete pose.
    pose: Option<std::time::Instant>,
    /// Fin du hold d'un AFFICHER non-Erreur encore lisible.
    hold_action_jusqua: Option<std::time::Instant>,
    /// JOURNAL de session (P2-2) : trace horodatee, y compris les evenements
    /// seulement journalises. Memoire seule, jamais persistee.
    journal: crate::journal::Journal,
}

impl Statut {
    /// Message initial (tests).
    #[cfg(test)]
    pub(crate) fn nouveau(texte: impl Into<String>, niveau: NiveauStatut) -> Self {
        let mut s = Self::default();
        s.poser(texte, niveau);
        s
    }

    /// Pose un message maintenant. Un AFFICHER non-Erreur en hold n'est pas
    /// ecrase par un autre non-Erreur (redirige au JOURNAL). Une Erreur
    /// remplace toujours la ligne.
    pub(crate) fn poser(&mut self, texte: impl Into<String>, niveau: NiveauStatut) {
        self.poser_a(texte, niveau, std::time::Instant::now());
    }

    /// Variante horodatee : seule forme utilisee par les tests, `poser` la
    /// delegue avec `Instant::now()`.
    pub(crate) fn poser_a(
        &mut self,
        texte: impl Into<String>,
        niveau: NiveauStatut,
        maintenant: std::time::Instant,
    ) {
        self.poser_interne(texte, niveau, maintenant, None);
    }

    /// Comme `poser`, mais la ligne portee au JOURNAL nomme l'objet concerne.
    /// La ligne de statut vit 3 a 8 s et doit rester courte ; le journal se
    /// relit a froid et gagne a preciser « Fond banni : photo.jpg ».
    pub(crate) fn poser_detaille(
        &mut self,
        texte: impl Into<String>,
        detail: impl Into<String>,
        niveau: NiveauStatut,
    ) {
        self.poser_interne(
            texte,
            niveau,
            std::time::Instant::now(),
            Some(detail.into()),
        );
    }

    fn poser_interne(
        &mut self,
        texte: impl Into<String>,
        niveau: NiveauStatut,
        maintenant: std::time::Instant,
        detail: Option<String>,
    ) {
        let texte = texte.into();
        let evenement = detail.clone().unwrap_or_else(|| texte.clone());
        if niveau != NiveauStatut::Erreur
            && self
                .hold_action_jusqua
                .is_some_and(|limite| maintenant < limite)
        {
            self.journal.ajouter(&evenement);
            return;
        }
        self.texte = texte;
        self.niveau = niveau;
        self.pose = Some(maintenant);
        if niveau == NiveauStatut::Erreur {
            crate::diag::log(&self.texte);
            self.hold_action_jusqua = None;
        } else if let Some(ttl) = self.ttl() {
            self.hold_action_jusqua = Some(maintenant + ttl);
        }
        self.journal.ajouter(&evenement);
    }

    /// Ajoute une ligne au JOURNAL sans toucher a la ligne de statut : pour
    /// les evenements qui n'ont pas vocation a s'afficher (resultat de la
    /// verification d'integrite de mpv, arrive apres coup).
    pub(crate) fn journaliser(&mut self, evenement: &str) {
        self.journal.ajouter(evenement);
    }

    /// Lignes du JOURNAL, la plus recente en tete.
    pub(crate) fn journal(&self) -> &[crate::journal::LigneJournal] {
        self.journal.lignes()
    }

    /// Bouton « Effacer le journal » de la bande HISTORIQUE : n'efface que la
    /// trace de session, ni l'historique des poses ni le log de diagnostic.
    pub(crate) fn vider_journal(&mut self) {
        self.journal.vider();
    }

    /// Duree de vie du message courant : toujours finie, les trois severites
    /// s'effacent seules.
    fn ttl(&self) -> Option<std::time::Duration> {
        match self.niveau {
            NiveauStatut::Info => Some(STATUT_TTL_INFO),
            NiveauStatut::Avertissement => Some(STATUT_TTL_AVERTISSEMENT),
            NiveauStatut::Erreur => Some(STATUT_TTL_ERREUR),
        }
    }

    /// Message encore affichable a `maintenant`, ou None (ligne de hauteur 0).
    pub(crate) fn visible_a(&self, maintenant: std::time::Instant) -> Option<(&str, NiveauStatut)> {
        if self.texte.is_empty() {
            return None;
        }
        let pose = self.pose?;
        match self.ttl() {
            None => Some((self.texte.as_str(), self.niveau)),
            Some(ttl) if maintenant.duration_since(pose) < ttl => {
                Some((self.texte.as_str(), self.niveau))
            }
            Some(_) => None,
        }
    }

    /// Temps restant avant effacement automatique, pour reveiller la boucle
    /// egui pile a l'expiration (elle dort sinon jusqu'au prochain tick de
    /// rotation). None quand rien n'expire.
    pub(crate) fn reste_a(&self, maintenant: std::time::Instant) -> Option<std::time::Duration> {
        let pose = self.pose?;
        let ttl = self.ttl()?;
        if self.texte.is_empty() {
            return None;
        }
        ttl.checked_sub(maintenant.duration_since(pose))
    }
}

/// Surface affichee par la fenetre : ce que le tray doit retrouver au reveil.
///
/// Session seule, jamais serialisee. `config.compact` est bien persiste, mais
/// `show_settings` et `onglet_parametres` ne le sont pas (la page Parametres
/// se rouvre toujours fermee au lancement suivant) : memoriser le mode sur
/// disque melangerait deux durees de vie. Apres une relance de l'executable,
/// on repart donc sur le defaut habituel (compact, ou etendu si l'option
/// "Toujours demarrer en vue etendue" est cochee).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ModeFenetre {
    /// Valeur de `config.compact` : la surface qui vit SOUS la page
    /// Parametres, et celle que l'on retrouve en la fermant.
    pub(crate) compact: bool,
    /// Onglet ouvert si la page Parametres etait affichee, None sinon.
    pub(crate) parametres: Option<OngletParametres>,
}

/// Filtre de la table d'historique etendu : listes deja en memoire uniquement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum FiltreEtendu {
    #[default]
    Tout,
    Favoris,
    Bannis,
    Vid,
    Img,
    /// JOURNAL (P2-2) : lignes horodatees, pas des fichiers. Derniere puce de
    /// la piste, apres les filtres de type.
    Journal,
}

/// Onglets de la page Paramètres. Non persisté.
/// Raccourcis a son propre onglet, Avance vient en toute derniere position
/// de la piste.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum OngletParametres {
    #[default]
    General,
    Dossiers,
    Favoris,
    Bannis,
    Raccourcis,
    Avance,
}

impl OngletParametres {
    pub(crate) const TOUTES: [Self; 6] = [
        Self::General,
        Self::Dossiers,
        Self::Favoris,
        Self::Bannis,
        Self::Raccourcis,
        Self::Avance,
    ];

    pub(crate) fn cle(self) -> crate::i18n::TrKey {
        use crate::i18n::TrKey;
        match self {
            Self::General => TrKey::OngletGeneral,
            Self::Dossiers => TrKey::OngletDossiers,
            Self::Favoris => TrKey::OngletFavoris,
            Self::Bannis => TrKey::OngletBannis,
            Self::Raccourcis => TrKey::OngletRaccourcis,
            Self::Avance => TrKey::OngletAvance,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OngletParametres;

    use super::{
        NiveauStatut, Statut, STATUT_TTL_AVERTISSEMENT, STATUT_TTL_ERREUR, STATUT_TTL_INFO,
    };
    use std::time::{Duration, Instant};

    #[test]
    fn statut_vide_n_affiche_rien() {
        let s = Statut::default();
        assert!(s.visible_a(Instant::now()).is_none());
        assert!(s.reste_a(Instant::now()).is_none());
    }

    #[test]
    fn info_s_efface_apres_son_ttl() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Analyse des dossiers...", NiveauStatut::Info, t0);
        assert_eq!(
            s.visible_a(t0 + Duration::from_secs(1)).map(|(t, _)| t),
            Some("Analyse des dossiers...")
        );
        assert!(s.visible_a(t0 + STATUT_TTL_INFO).is_none());
    }

    #[test]
    fn ttl_overlay_info_3s_avertissement_5s_erreur_8s() {
        // Recette overlay compacte 2026-09-14 : 6 / 10 / 15 masquaient
        // trop longtemps EN LECTURE / dossiers / vues.
        assert_eq!(STATUT_TTL_INFO, Duration::from_secs(3));
        assert_eq!(STATUT_TTL_AVERTISSEMENT, Duration::from_secs(5));
        assert_eq!(STATUT_TTL_ERREUR, Duration::from_secs(8));
    }

    #[test]
    fn avertissement_dure_plus_longtemps_qu_une_info() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Aucun fond precedent", NiveauStatut::Avertissement, t0);
        assert!(STATUT_TTL_INFO < STATUT_TTL_AVERTISSEMENT);
        assert!(s.visible_a(t0 + STATUT_TTL_INFO).is_some());
        assert!(s.visible_a(t0 + STATUT_TTL_AVERTISSEMENT).is_none());
    }

    #[test]
    fn erreur_s_efface_seule_apres_son_ttl() {
        // Regression : l'erreur restait affichee jusqu'au message suivant et
        // figeait la ligne de statut de la vue compacte pour la session
        // entiere -- un seul fichier illisible suffisait.
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("mpv introuvable", NiveauStatut::Erreur, t0);
        assert_eq!(
            s.visible_a(t0 + Duration::from_secs(1)).map(|(_, n)| n),
            Some(NiveauStatut::Erreur)
        );
        assert!(s.visible_a(t0 + STATUT_TTL_ERREUR).is_none());
        assert!(s.visible_a(t0 + Duration::from_secs(3600)).is_none());
    }

    #[test]
    fn erreur_dure_plus_longtemps_qu_un_avertissement() {
        assert!(STATUT_TTL_AVERTISSEMENT < STATUT_TTL_ERREUR);
    }

    #[test]
    fn erreur_programme_son_propre_reveil() {
        // La boucle egui doit se reveiller pile a l'expiration, sinon la
        // ligne rouge survit jusqu'au prochain tick de rotation.
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("mpv introuvable", NiveauStatut::Erreur, t0);
        assert_eq!(s.reste_a(t0), Some(STATUT_TTL_ERREUR));
        assert_eq!(s.reste_a(t0 + STATUT_TTL_ERREUR), Some(Duration::ZERO));
        assert!(s.reste_a(t0 + STATUT_TTL_ERREUR * 2).is_none());
    }

    #[test]
    fn un_message_remplace_le_precedent_meme_une_erreur() {
        let t0 = Instant::now();
        let mut s = Statut::nouveau("echec", NiveauStatut::Erreur);
        s.poser_a("Fonds appliques", NiveauStatut::Info, t0);
        assert_eq!(
            s.visible_a(t0),
            Some(("Fonds appliques", NiveauStatut::Info))
        );
    }

    #[test]
    fn reste_a_decroit_et_permet_de_programmer_le_reveil() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Cycle reinitialise", NiveauStatut::Info, t0);
        assert_eq!(s.reste_a(t0), Some(STATUT_TTL_INFO));
        assert_eq!(
            s.reste_a(t0 + Duration::from_secs(2)),
            Some(STATUT_TTL_INFO - Duration::from_secs(2))
        );
        assert_eq!(s.reste_a(t0 + STATUT_TTL_INFO * 2), None);
    }

    #[test]
    fn onglets_parametres_six_general_par_defaut() {
        assert_eq!(OngletParametres::TOUTES.len(), 6);
        assert_eq!(
            OngletParametres::TOUTES,
            [
                OngletParametres::General,
                OngletParametres::Dossiers,
                OngletParametres::Favoris,
                OngletParametres::Bannis,
                OngletParametres::Raccourcis,
                OngletParametres::Avance,
            ]
        );
        assert_eq!(OngletParametres::default(), OngletParametres::General);
    }

    #[test]
    fn onglet_avance_en_derniere_position_avec_sa_cle() {
        assert_eq!(
            OngletParametres::TOUTES[OngletParametres::TOUTES.len() - 1],
            OngletParametres::Avance
        );
        assert_eq!(
            OngletParametres::Avance.cle(),
            crate::i18n::TrKey::OngletAvance
        );
    }

    /// Construit un `InterfaceState` minimal pour tester `cycle_epuise` sans
    /// dependre de `App` complet (memes valeurs neutres que
    /// `app_update::tests_support::fixture_test`, hors de portee ici).
    fn interface_minimal() -> super::InterfaceState {
        super::InterfaceState {
            lang: crate::i18n::Lang::Fr,
            coquille: crate::config::Coquille::Legacy,
            status: Statut::default(),
            launch_at_startup: false,
            screen_saver_enabled: false,
            filter_input: String::new(),
            confirm_remove_all: false,
            confirm_reset_all: false,
            confirm_historique_memoire: false,
            confirm_effacer_session: false,
            saisie_intervalle: false,
            show_filter: false,
            show_settings: false,
            fontes_toutes_ecritures: false,
            jetons_ouverts: false,
            onglet_parametres: OngletParametres::default(),
            filtre_etendu: super::FiltreEtendu::default(),
            quitting: false,
            hidden: true,
            mode_avant_masquage: None,
            wants_tray_anchor: false,
            tray_anchor_frames: 0,
            wants_foreground_apres_tray: false,
            wants_clamp: false,
            clamp_anchor_br: None,
            last_auto_size: None,
            dernier_centre_physique: None,
            bottom_used_h: 0.0,
            central_used_h: 0.0,
            cached_palette: None,
            stitch_tex: None,
            hwnd: None,
            tray: None,
            tray_state_envoye: None,
            tray_lang_envoyee: None,
            tray_ecrans_envoye: None,
            tray_coquille_envoyee: None,
            flyout_tray_ouvert: false,
            flyout_tray_ancre: (0, 0),
            flyout_tray_frames: 0,
            hotkeys: None,
            hotkey_conflicts: Vec::new(),
            hotkey_handler_set: false,
            capturing: None,
            cycle_epuise: false,
            instance: crate::instance::Primary::dummy_pour_tests(),
            veille: crate::screensaver::Host::new(),
        }
    }

    #[test]
    fn armer_tout_recommencer_desarme_le_retrait() {
        let mut interface = interface_minimal();
        interface.confirm_remove_all = true;
        interface.armer_confirm_tout_recommencer();
        assert!(interface.confirm_reset_all);
        assert!(!interface.confirm_remove_all);
    }

    #[test]
    fn armer_tout_retirer_desarme_le_reset() {
        let mut interface = interface_minimal();
        interface.confirm_reset_all = true;
        interface.armer_confirm_tout_retirer();
        assert!(interface.confirm_remove_all);
        assert!(!interface.confirm_reset_all);
    }

    #[test]
    fn parametres_depuis_etat_vide_ouvre_l_onglet_dossiers() {
        let mut interface = interface_minimal();
        interface.onglet_parametres = OngletParametres::General;
        interface.ouvrir_parametres_onglet_dossiers();
        assert!(interface.show_settings);
        assert_eq!(interface.onglet_parametres, OngletParametres::Dossiers);
    }

    #[test]
    fn engrenage_ouvre_parametres_sans_forcer_dossiers() {
        let mut interface = interface_minimal();
        interface.onglet_parametres = OngletParametres::Avance;
        interface.ouvrir_parametres();
        assert!(interface.show_settings);
        assert_eq!(interface.onglet_parametres, OngletParametres::Avance);
    }

    #[test]
    fn cycle_epuise_est_faux_par_defaut_a_la_construction() {
        let interface = interface_minimal();
        assert!(!interface.cycle_epuise);
    }

    #[test]
    fn poser_a_ecrit_une_ligne_journal() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Analyse terminee", NiveauStatut::Info, t0);
        assert_eq!(s.journal().len(), 1);
        assert_eq!(s.journal()[0].evenement, "Analyse terminee");
    }

    #[test]
    fn poser_detaille_met_le_detail_au_journal_et_le_court_au_statut() {
        let mut s = Statut::default();
        s.poser_detaille("Fond banni", "Fond banni : photo.jpg", NiveauStatut::Info);
        assert_eq!(
            s.visible_a(Instant::now()).map(|(t, _)| t),
            Some("Fond banni")
        );
        assert_eq!(s.journal().len(), 1);
        assert_eq!(s.journal()[0].evenement, "Fond banni : photo.jpg");
    }

    #[test]
    fn journaliser_n_ecrase_pas_le_texte_de_statut() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Analyse terminee", NiveauStatut::Info, t0);
        s.journaliser("Integrite du mpv: OK");
        assert_eq!(s.visible_a(t0).map(|(t, _)| t), Some("Analyse terminee"));
        assert_eq!(s.journal().len(), 2);
        assert_eq!(s.journal()[0].evenement, "Integrite du mpv: OK");
        assert_eq!(s.journal()[1].evenement, "Analyse terminee");
        // Hold : un second Info pendant le TTL n'ecrase pas la ligne.
        s.poser_a(
            "Analyse des dossiers...",
            NiveauStatut::Info,
            t0 + Duration::from_secs(1),
        );
        assert_eq!(s.visible_a(t0).map(|(t, _)| t), Some("Analyse terminee"));
        assert_eq!(s.journal()[0].evenement, "Analyse des dossiers...");
        assert_eq!(s.journal().len(), 3);
    }

    #[test]
    fn une_erreur_perce_le_hold() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Cycle reinitialise", NiveauStatut::Info, t0);
        s.poser_a(
            "mpv introuvable",
            NiveauStatut::Erreur,
            t0 + Duration::from_secs(1),
        );
        assert_eq!(
            s.visible_a(t0 + Duration::from_secs(1)),
            Some(("mpv introuvable", NiveauStatut::Erreur))
        );
    }

    #[test]
    fn vider_journal_vide_le_vec_et_laisse_le_statut_intact() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Fonds appliques", NiveauStatut::Info, t0);
        assert_eq!(s.journal().len(), 1);
        s.vider_journal();
        assert!(s.journal().is_empty());
        assert_eq!(s.visible_a(t0).map(|(t, _)| t), Some("Fonds appliques"));
    }

    #[test]
    fn repetition_immediate_de_poser_a_ne_doublonne_pas_le_journal() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Analyse terminee", NiveauStatut::Info, t0);
        s.poser_a("Analyse terminee", NiveauStatut::Info, t0);
        assert_eq!(s.journal().len(), 1);
    }
}
