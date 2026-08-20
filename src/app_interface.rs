//! Bloc de domaine interface : fenetre, mise en page et panneaux.
//!
//! Frontiere explicite avec les champs et blocs voisins :
//! - `tray`, `tray_state_envoye`, `tray_ecrans_envoyes`, `tray_lang_envoyee`,
//!   `tray_ban_envoye`, `lang`, `hotkeys`, `hotkey_conflicts`,
//!   `hotkey_handler_set`, `capturing`, `capture_ctrl`, `capture_alt`,
//!   `capture_shift`, `capture_win` restent temporairement a plat sur `App`,
//!   en attente des lots suivants du meme domaine (tray, langue,
//!   raccourcis) ;
//! - `InterfaceState` ne porte que la fenetre, la mise en page et les
//!   panneaux : statut (`status`), demarrage automatique
//!   (`launch_at_startup`), filtre et confirmation de la liste des dossiers
//!   (`filter_input`, `confirm_remove_all`), visibilite des panneaux
//!   (`show_filter`, `show_settings`), fermeture (`quitting`), masquage
//!   (`hidden`), ancrage tray (`wants_tray_anchor`, `tray_anchor_frames`),
//!   auto-resize (`wants_clamp`, `clamp_anchor_br`, `last_auto_size`,
//!   `bottom_used_h`, `central_used_h`), textures (`stitch_tex`) et handle
//!   Win32 de la fenetre principale (`hwnd`).

/// Etat en memoire de la fenetre, de la mise en page et des panneaux,
/// regroupe hors de la racine plate de `App`.
pub(crate) struct InterfaceState {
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
    /// Textures bitmap stitch (icone appli + icones +1/+10 min). None avant le premier
    /// rendu (egui::Context requis pour creer les textures).
    pub(crate) stitch_tex: Option<crate::ui::StitchTextures>,
    /// HWND Win32 de la fenetre principale, resolu une seule fois a partir du
    /// `raw_window_handle` fourni par eframe (voir `update`). Stocke en isize
    /// (meme convention que `hwnd_raw` dans video.rs/workerw.rs) pour rester
    /// Send-neutre. None tant que non resolu, ou si le backend ne fournit pas
    /// un handle Win32 (degrade silencieusement : voir `appliquer_ex_style_masquage`).
    pub(crate) hwnd: Option<isize>,
}
