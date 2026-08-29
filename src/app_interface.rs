//! Bloc de domaine interface : langue, fenetre, mise en page, panneaux, zone
//! de notification, raccourcis globaux et garde mono-instance.
//!
//! Frontiere explicite avec les champs et blocs voisins : `App` ne porte
//! plus de champ d'interface a plat, la frontiere se resume desormais a la
//! racine persistee (`config`, `state`, qui restent sur `App`) et aux cinq
//! autres blocs de domaine (revue, historique, profils, rotation, media).
//! `InterfaceState` porte la langue effective (`lang`) ; la fenetre, la mise
//! en page et les panneaux : statut (`status`), demarrage automatique
//! (`launch_at_startup`), filtre et confirmation de la liste des dossiers
//! (`filter_input`, `confirm_remove_all`), visibilite des panneaux
//! (`show_filter`, `show_settings`), fermeture (`quitting`), masquage
//! (`hidden`), ancrage tray (`wants_tray_anchor`, `tray_anchor_frames`),
//! auto-resize (`wants_clamp`, `clamp_anchor_br`, `last_auto_size`,
//! `bottom_used_h`, `central_used_h`), textures (`stitch_tex`) et handle
//! Win32 de la fenetre principale (`hwnd`) ; la zone de notification
//! (`tray`, `tray_state_envoye`, `tray_lang_envoyee`) ; les raccourcis globaux (`hotkeys`,
//! `hotkey_conflicts`, `hotkey_handler_set`, `capturing`) ; et la garde
//! mono-instance (`instance`).

/// Etat en memoire de la fenetre, de la mise en page et des panneaux,
/// regroupe hors de la racine plate de `App`.
pub(crate) struct InterfaceState {
    /// Langue effective de l'interface : config.language si deja choisie,
    /// sinon locale systeme detectee au demarrage. Source unique pour l'UI et
    /// le tray, mise a jour par le selecteur de langue.
    pub(crate) lang: crate::i18n::Lang,
    pub(crate) status: String,
    pub(crate) launch_at_startup: bool,
    /// Filtre textuel de la liste des dossiers (non persiste).
    pub(crate) filter_input: String,
    /// Confirmation en attente pour "Tout retirer" (les dossiers).
    pub(crate) confirm_remove_all: bool,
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
    /// Onglet actif dans la page Paramètres (Bandes, Intervalles, etc.). Non persiste.
    pub(crate) params_onglet: crate::params::OngletParams,
    /// Vrai quand l'utilisateur a demande a quitter (autorise la fermeture).
    pub(crate) quitting: bool,
    /// Vrai quand la fenetre est "masquee" (deplacee hors ecran). eframe ne tourne
    /// pas la boucle d'une fenetre reellement cachee (Visible(false)) : on garde
    /// donc la fenetre visible mais hors ecran pour que rotation et menu tray
    /// continuent de fonctionner en arriere-plan.
    pub(crate) hidden: bool,
    pub(crate) wants_tray_anchor: bool,
    /// Frames passees a attendre que l'ancrage tray soit effectivement
    /// observe (voir `ancrage_atteint`). Garde-fou : au-dela de
    /// TRAY_ANCHOR_MAX_FRAMES, on rend la main meme si l'OS n'a pas applique
    /// la position demandee.
    pub(crate) tray_anchor_frames: u8,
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
    // --- Raccourcis globaux ---
    /// Gestionnaire de raccourcis globaux (None si init échoue).
    pub(crate) hotkeys: Option<crate::hotkeys::HotkeyManager>,
    /// Actions dont l'enregistrement a échoué (conflit ou combo invalide).
    pub(crate) hotkey_conflicts: Vec<crate::hotkeys::HotkeyAction>,
    /// Vrai une fois le handler GlobalHotKeyEvent installé (OnceCell).
    pub(crate) hotkey_handler_set: bool,
    /// Action en cours de capture (attend la prochaine touche pressée).
    pub(crate) capturing: Option<crate::hotkeys::HotkeyAction>,
    // --- Garde mono-instance ---
    /// Garde mono-instance : conserve les handles vivants et reveille la fenetre
    /// quand une seconde instance est lancee.
    pub(crate) instance: crate::instance::Primary,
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
}

/// Onglets de la page Paramètres. Non persisté.
/// Raccourcis vit dans Général (assez de place sous Écrans).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum OngletParametres {
    #[default]
    General,
    Dossiers,
    Favoris,
    Bannis,
}

impl OngletParametres {
    pub(crate) const TOUTES: [Self; 4] =
        [Self::General, Self::Dossiers, Self::Favoris, Self::Bannis];

    pub(crate) fn cle(self) -> crate::i18n::TrKey {
        use crate::i18n::TrKey;
        match self {
            Self::General => TrKey::OngletGeneral,
            Self::Dossiers => TrKey::OngletDossiers,
            Self::Favoris => TrKey::OngletFavoris,
            Self::Bannis => TrKey::OngletBannis,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OngletParametres;

    #[test]
    fn onglets_parametres_quatre_general_par_defaut() {
        assert_eq!(OngletParametres::TOUTES.len(), 4);
        assert_eq!(
            OngletParametres::TOUTES,
            [
                OngletParametres::General,
                OngletParametres::Dossiers,
                OngletParametres::Favoris,
                OngletParametres::Bannis,
            ]
        );
        assert_eq!(OngletParametres::default(), OngletParametres::General);
    }
}
