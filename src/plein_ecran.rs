//! Noyau pur de la pause selective plein ecran (voir
//! docs/archive/specs/2026-07-25-pause-selective-plein-ecran.md).
//!
//! Ce module ne fait AUCUN appel Win32 et n'importe ni la crate `windows`, ni
//! `eframe`/`egui` : c'est ce qui le rend testable sans environnement
//! graphique. Les fonctions prennent des entiers (coordonnees, index) en
//! parametres au lieu de types Win32 (`RECT`, `HWND`) -- c'est l'appelant
//! (lot suivant, sonde Win32) qui fera la conversion, en s'appuyant sur
//! `wallpaper::monitor_rect` pour obtenir le rectangle de chaque moniteur par
//! INDICE (le projet n'utilise pas `MonitorFromWindow`/`HMONITOR`).
//!
//! Le lot 7a a livre ce noyau pur et l'option de configuration
//! (`Config::pause_plein_ecran`). Le lot 7b (celui-ci) ajoute `doit_sonder`
//! (regle de cadence de la sonde, elle aussi pure) et cable ces fonctions
//! depuis `src/sonde_plein_ecran.rs` (partie Win32) et `src/app_update.rs`
//! (branchement dans la boucle `update`).

use std::time::Duration;

/// Rectangle exprime en coordonnees ecran, memes conventions qu'un `RECT`
/// Win32 : `(left, top, right, bottom)`.
pub(crate) type Rect = (i32, i32, i32, i32);

/// Vrai si le rectangle `fenetre` couvre entierement le rectangle
/// `moniteur`.
///
/// Regles :
/// - une fenetre STRICTEMENT PLUS GRANDE que le moniteur le couvre aussi
///   (certains jeux debordent d'un pixel autour de l'ecran en plein ecran) ;
/// - un rectangle de moniteur VIDE ou INVERSE (`right <= left` ou
///   `bottom <= top`) rend toujours FAUX : c'est un moniteur eteint ou
///   debranche (voir `wallpaper::monitor_connected`), pas une situation de
///   plein ecran a detecter.
pub fn couvre_moniteur(fenetre: Rect, moniteur: Rect) -> bool {
    let (fl, ft, fr, fb) = fenetre;
    let (ml, mt, mr, mb) = moniteur;
    if mr <= ml || mb <= mt {
        return false;
    }
    fl <= ml && ft <= mt && fr >= mr && fb >= mb
}

/// Vrai pour les classes de fenetres Win32 qui ne doivent JAMAIS declencher
/// la pause selective, meme si leur rectangle couvre entierement un
/// moniteur.
///
/// Classes ecartees :
/// - `""` (classe vide) : fenetre sans classe identifiable, ne peut pas etre
///   une vraie application en plein ecran ;
/// - `"Progman"` : le bureau lui-meme (Program Manager) ;
/// - `"WorkerW"` : les fenetres hotes du bureau creees par le shell Windows
///   (c'est dans l'une d'elles que vitral pose ses fonds d'ecran) ;
/// - `"Shell_TrayWnd"` : la barre des taches principale ;
/// - `"Shell_SecondaryTrayWnd"` : la barre des taches d'un ecran secondaire ;
/// - `"vitral_video_host"` : la classe des fenetres hotes de VIDEO que vitral
///   cree lui-meme (voir `HOST_CLASS` dans `src/workerw.rs`), rattachees au
///   bureau -- une video jouee par vitral ne doit jamais etre prise pour une
///   application tierce en plein ecran ;
/// - `"Cua.AgentCursorOverlay"` : calque transparent de l'agent Cursor, de la
///   taille du bureau virtuel. Il couvre tous les moniteurs sans etre une
///   application en plein ecran.
/// - `"ShellHandwritingCanvas…"` : canevas du clavier manuscrit (TabTip).
///   Windows ajoute un GUID entre accolades au nom de classe. La fenetre
///   couvre le moniteur principal meme quand personne n'ecrit.
///
/// Comparaison sensible a la casse : ces noms de classe Win32 sont fixes par
/// le systeme ou par vitral lui-meme, jamais variables. Le canevas d'ecriture
/// est reconnu par prefixe a cause du GUID.
pub fn classe_a_ignorer(classe: &str) -> bool {
    matches!(
        classe,
        "" | "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "vitral_video_host"
            | "Cua.AgentCursorOverlay"
    ) || classe.starts_with("ShellHandwritingCanvas")
}

/// Vrai si l'executable qui possede la fenetre est un hote du shell, pas une
/// application que l'utilisateur a passee en plein ecran.
///
/// `TextInputHost.exe` garde une `Windows.UI.Core.CoreWindow` de la taille du
/// moniteur principal meme quand le clavier tactile est ferme. Ce rectangle
/// geleait l'ecran alors qu'aucune lecture n'etait en plein ecran.
///
/// `TabTip.exe` est le meme clavier. Son canevas `ShellHandwritingCanvas`
/// couvre aussi le moniteur principal au repos. Le filtre de classe suffit
/// pour ce canevas ; l'executable couvre une autre fenetre TabTip du meme
/// gabarit si le nom de classe change.
///
/// `chemin` peut etre un chemin complet : seul le nom de fichier est compare,
/// sans tenir compte de la casse.
pub fn executable_a_ignorer(chemin: &str) -> bool {
    let nom = chemin.rsplit(['\\', '/']).next().unwrap_or(chemin);
    nom.eq_ignore_ascii_case("TextInputHost.exe") || nom.eq_ignore_ascii_case("TabTip.exe")
}

/// Vrai si l'attribut DWM `DWMWA_CLOAKED` dit que la fenetre est masquee
/// (invisible pour l'utilisateur) tout en restant `IsWindowVisible`.
///
/// Valeurs Win32 : 0 = visible (ne pas ignorer), 1 = cloaked par l'app,
/// 2 = par le shell, 4 = herite ; les bits se combinent. Seul 0 laisse
/// la fenetre eligible : un jeu, un film, une appli UWP vraiment affichee
/// (Netflix, Xbox) a cloaked=0 et doit toujours geler rotation et video.
///
/// Une lecture DWM en echec est passee en 0 par l'appelant : on ne coupe
/// pas un vrai plein ecran faute d'attribut.
pub fn attribut_cloake_a_ignorer(cloaked: u32) -> bool {
    cloaked != 0
}

/// Vrai si la fenêtre est un cadre du shell Explorer, pas une application
/// ouverte par l'utilisateur.
///
/// Avec la barre des tâches déplacée, Windows 11 laisse sur chaque moniteur
/// une `ApplicationFrameWindow` possédée par `explorer.exe`, calée pile sur
/// la zone de travail. Ce rectangle gelait les deux écrans alors qu'aucun
/// programme n'était en plein écran. Une fenêtre Explorer maximisée
/// (`CabinetWClass`) continue de geler son écran.
pub fn cadre_explorer_a_ignorer(classe: &str, chemin: &str) -> bool {
    if classe != "ApplicationFrameWindow" {
        return false;
    }
    let nom = chemin.rsplit(['\\', '/']).next().unwrap_or(chemin);
    nom.eq_ignore_ascii_case("explorer.exe")
}

/// Indices des moniteurs entierement couverts par au moins un rectangle de
/// `fenetres`.
///
/// L'ordre est celui des moniteurs (0, 1, 2…), sans doublon. Une fenetre qui
/// debord sur deux moniteurs gele les deux. Un moniteur sans rectangle
/// couvrant reste absent : sa rotation continue.
///
/// Le filtre « fenetre visible, non reduite, classe a retenir » est fait par
/// la sonde avant l'appel. Ici on ne voit que des rectangles deja eligibles.
pub(crate) fn ecrans_couverts(fenetres: &[Rect], moniteurs: &[Rect]) -> Vec<usize> {
    moniteurs
        .iter()
        .enumerate()
        .filter(|(_, moniteur)| fenetres.iter().any(|f| couvre_moniteur(*f, **moniteur)))
        .map(|(i, _)| i)
        .collect()
}

/// Decide si la rotation doit etre en pause sur l'ecran `ecran`.
///
/// Vrai seulement si l'option est active ET que `ecran` figure dans
/// `ecrans_plein_ecran`. Plusieurs indices peuvent y figurer en meme temps :
/// chaque moniteur couvert est gele, les autres continuent.
pub fn doit_pauser_ecran(option_active: bool, ecrans_plein_ecran: &[usize], ecran: usize) -> bool {
    option_active && ecrans_plein_ecran.contains(&ecran)
}

/// Cadence imposee a la sonde Win32 de plein ecran : au plus une fois par
/// seconde (machine de MAO, voir en-tete de `src/main.rs` : aucune activite
/// inutile pendant l'attente).
pub const CADENCE_SONDE: Duration = Duration::from_secs(1);

/// Decide si la sonde Win32 (`sonde_plein_ecran::ecrans_en_plein_ecran`) doit
/// etre appelee a cet instant.
///
/// Faux si l'option est desactivee : inutile de sonder si le resultat ne
/// sera jamais exploite (voir `doit_pauser_ecran`). Sinon, vrai seulement si
/// `ecoule_depuis_derniere_sonde` a atteint `CADENCE_SONDE`.
///
/// Fonction pure testable : `ecoule_depuis_derniere_sonde` est calcule par
/// l'appelant (`Instant::now().duration_since(...)`), pas mesure ici.
pub fn doit_sonder(option_active: bool, ecoule_depuis_derniere_sonde: Duration) -> bool {
    option_active && ecoule_depuis_derniere_sonde >= CADENCE_SONDE
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- couvre_moniteur ---

    #[test]
    fn couvre_moniteur_couverture_exacte() {
        assert!(couvre_moniteur((0, 0, 1920, 1080), (0, 0, 1920, 1080)));
    }

    #[test]
    fn couvre_moniteur_fenetre_plus_grande() {
        // Certains jeux debordent d'un pixel autour de l'ecran.
        assert!(couvre_moniteur((-1, -1, 1921, 1081), (0, 0, 1920, 1080)));
    }

    #[test]
    fn couvre_moniteur_fenetre_plus_petite_bord_gauche() {
        assert!(!couvre_moniteur((1, 0, 1920, 1080), (0, 0, 1920, 1080)));
    }

    #[test]
    fn couvre_moniteur_fenetre_plus_petite_bord_haut() {
        assert!(!couvre_moniteur((0, 1, 1920, 1080), (0, 0, 1920, 1080)));
    }

    #[test]
    fn couvre_moniteur_fenetre_plus_petite_bord_droit() {
        assert!(!couvre_moniteur((0, 0, 1919, 1080), (0, 0, 1920, 1080)));
    }

    #[test]
    fn couvre_moniteur_fenetre_plus_petite_bord_bas() {
        assert!(!couvre_moniteur((0, 0, 1920, 1079), (0, 0, 1920, 1080)));
    }

    #[test]
    fn couvre_moniteur_fenetre_decalee_meme_surface_mais_pas_la_meme_zone() {
        // Meme largeur/hauteur que le moniteur, mais decalee : ne le couvre pas.
        assert!(!couvre_moniteur((100, 100, 2020, 1180), (0, 0, 1920, 1080)));
    }

    #[test]
    fn couvre_moniteur_rectangle_de_moniteur_vide() {
        assert!(!couvre_moniteur((0, 0, 1920, 1080), (0, 0, 0, 0)));
    }

    #[test]
    fn couvre_moniteur_rectangle_de_moniteur_inverse() {
        assert!(!couvre_moniteur((0, 0, 1920, 1080), (100, 100, 50, 50)));
    }

    #[test]
    fn couvre_moniteur_coordonnees_negatives() {
        // Un moniteur a gauche du moniteur principal a des `left`/`right`
        // negatifs sous Windows (cas reel).
        assert!(couvre_moniteur((-1920, 0, 0, 1080), (-1920, 0, 0, 1080)));
    }

    #[test]
    fn couvre_moniteur_coordonnees_negatives_fenetre_plus_petite() {
        assert!(!couvre_moniteur((-1919, 0, 0, 1080), (-1920, 0, 0, 1080)));
    }

    // --- classe_a_ignorer ---

    #[test]
    fn classe_a_ignorer_chaine_vide() {
        assert!(classe_a_ignorer(""));
    }

    #[test]
    fn classe_a_ignorer_progman() {
        assert!(classe_a_ignorer("Progman"));
    }

    #[test]
    fn classe_a_ignorer_workerw() {
        assert!(classe_a_ignorer("WorkerW"));
    }

    #[test]
    fn classe_a_ignorer_shell_tray_wnd() {
        assert!(classe_a_ignorer("Shell_TrayWnd"));
    }

    #[test]
    fn classe_a_ignorer_shell_secondary_tray_wnd() {
        assert!(classe_a_ignorer("Shell_SecondaryTrayWnd"));
    }

    #[test]
    fn classe_a_ignorer_vitral_video_host() {
        assert!(classe_a_ignorer("vitral_video_host"));
    }

    #[test]
    fn classe_a_ignorer_application_quelconque_notepad() {
        assert!(!classe_a_ignorer("Notepad"));
    }

    #[test]
    fn classe_a_ignorer_application_quelconque_chrome() {
        assert!(!classe_a_ignorer("Chrome_WidgetWin_1"));
    }

    #[test]
    fn classe_a_ignorer_calque_curseur_agent() {
        assert!(classe_a_ignorer("Cua.AgentCursorOverlay"));
    }

    #[test]
    fn classe_a_ignorer_canevas_ecriture_tabtip() {
        assert!(classe_a_ignorer(
            "ShellHandwritingCanvas {18E91349-E229-4995-8049-7437243BBCC3}"
        ));
        assert!(!classe_a_ignorer("Shell_TrayWndExtra"));
    }

    #[test]
    fn executable_a_ignorer_text_input_host() {
        assert!(executable_a_ignorer(
            r"C:\Windows\SystemApps\InputApp\TextInputHost.exe"
        ));
        assert!(!executable_a_ignorer(r"C:\Jeux\film.exe"));
    }

    #[test]
    fn executable_a_ignorer_tabtip() {
        assert!(executable_a_ignorer(
            r"C:\Program Files\Common Files\microsoft shared\ink\TabTip.exe"
        ));
    }

    #[test]
    fn attribut_cloake_zero_ne_doit_pas_ignorer_un_vrai_plein_ecran() {
        assert!(!attribut_cloake_a_ignorer(0));
    }

    #[test]
    fn attribut_cloake_app_shell_ou_herite_est_un_fantome() {
        assert!(attribut_cloake_a_ignorer(1));
        assert!(attribut_cloake_a_ignorer(2));
        assert!(attribut_cloake_a_ignorer(4));
        assert!(attribut_cloake_a_ignorer(1 | 2));
    }

    #[test]
    fn cadre_explorer_ignore_le_cadre_de_la_zone_de_travail() {
        assert!(cadre_explorer_a_ignorer(
            "ApplicationFrameWindow",
            r"C:\Windows\explorer.exe"
        ));
        assert!(!cadre_explorer_a_ignorer(
            "ApplicationFrameWindow",
            r"C:\Windows\System32\ApplicationFrameHost.exe"
        ));
        assert!(!cadre_explorer_a_ignorer(
            "CabinetWClass",
            r"C:\Windows\explorer.exe"
        ));
    }

    // --- doit_pauser_ecran ---

    #[test]
    fn doit_pauser_ecran_option_inactive_avec_un_ecran_en_plein_ecran() {
        assert!(!doit_pauser_ecran(false, &[0], 0));
    }

    #[test]
    fn doit_pauser_ecran_option_active_ecran_concerne() {
        assert!(doit_pauser_ecran(true, &[1], 1));
    }

    #[test]
    fn doit_pauser_ecran_option_active_autre_ecran() {
        assert!(!doit_pauser_ecran(true, &[1], 0));
    }

    #[test]
    fn doit_pauser_ecran_option_active_aucun_plein_ecran() {
        assert!(!doit_pauser_ecran(true, &[], 0));
    }

    #[test]
    fn doit_pauser_ecran_plusieurs_ecrans_geles() {
        assert!(doit_pauser_ecran(true, &[0, 2], 0));
        assert!(!doit_pauser_ecran(true, &[0, 2], 1));
        assert!(doit_pauser_ecran(true, &[0, 2], 2));
    }

    // --- ecrans_couverts ---

    #[test]
    fn ecrans_couverts_chaque_moniteur_couvert() {
        let fenetres = [(0, 0, 1920, 1080), (1920, 0, 3840, 1080)];
        let moniteurs = [(0, 0, 1920, 1080), (1920, 0, 3840, 1080)];
        assert_eq!(ecrans_couverts(&fenetres, &moniteurs), vec![0, 1]);
    }

    #[test]
    fn ecrans_couverts_fenetre_a_cheval_gele_les_deux() {
        let fenetres = [(0, 0, 3840, 1080)];
        let moniteurs = [(0, 0, 1920, 1080), (1920, 0, 3840, 1080)];
        assert_eq!(ecrans_couverts(&fenetres, &moniteurs), vec![0, 1]);
    }

    #[test]
    fn ecrans_couverts_laisse_libre_le_moniteur_decouvert() {
        let fenetres = [(0, 0, 1920, 1080)];
        let moniteurs = [(0, 0, 1920, 1080), (1920, 0, 3840, 1080)];
        assert_eq!(ecrans_couverts(&fenetres, &moniteurs), vec![0]);
    }

    #[test]
    fn ecrans_couverts_sans_fenetre() {
        let moniteurs = [(0, 0, 1920, 1080)];
        assert!(ecrans_couverts(&[], &moniteurs).is_empty());
    }

    #[test]
    fn fenetre_maximisee_couvre_la_zone_de_travail_pas_le_moniteur() {
        // Mesure du 2026-09-24 : Cursor maximise, barre des taches visible.
        let fenetre = (-8, -8, 1928, 1040);
        let moniteur = (0, 0, 1920, 1080);
        let zone = (0, 0, 1920, 1032);
        assert!(!couvre_moniteur(fenetre, moniteur));
        assert!(couvre_moniteur(fenetre, zone));
        assert_eq!(
            ecrans_couverts(&[fenetre], &[zone, (1920, 0, 3840, 1032)]),
            vec![0]
        );
    }

    // --- doit_sonder ---

    #[test]
    fn doit_sonder_option_desactivee_meme_cadence_echue() {
        assert!(!doit_sonder(false, Duration::from_secs(10)));
    }

    #[test]
    fn doit_sonder_cadence_pas_encore_echue() {
        assert!(!doit_sonder(true, Duration::from_millis(500)));
    }

    #[test]
    fn doit_sonder_cadence_juste_echue() {
        assert!(doit_sonder(true, CADENCE_SONDE));
    }

    #[test]
    fn doit_sonder_cadence_largement_depassee() {
        assert!(doit_sonder(true, Duration::from_secs(60)));
    }
}
