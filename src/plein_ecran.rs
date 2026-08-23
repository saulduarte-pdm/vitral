//! Noyau pur de la pause selective plein ecran (voir
//! docs/specs/2026-07-25-pause-selective-plein-ecran.md).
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
type Rect = (i32, i32, i32, i32);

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
///   application tierce en plein ecran.
///
/// Comparaison sensible a la casse : ces noms de classe Win32 sont fixes par
/// le systeme ou par vitral lui-meme, jamais variables.
pub fn classe_a_ignorer(classe: &str) -> bool {
    matches!(
        classe,
        "" | "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "vitral_video_host"
    )
}

/// Decide si la rotation doit etre en pause sur l'ecran `ecran`.
///
/// Vrai seulement si l'option est active ET que `ecran_plein_ecran` designe
/// precisement `ecran`. Point important : a un instant donne, une seule
/// fenetre est au premier plan, donc `ecran_plein_ecran` designe au plus UN
/// ecran -- cette fonction ne peut donc jamais mettre en pause plus d'un
/// ecran a la fois, exactement comme le decrit la spec (les autres ecrans
/// continuent leur rotation normalement).
pub fn doit_pauser_ecran(
    option_active: bool,
    ecran_plein_ecran: Option<usize>,
    ecran: usize,
) -> bool {
    option_active && ecran_plein_ecran == Some(ecran)
}

/// Cadence imposee a la sonde Win32 de plein ecran : au plus une fois par
/// seconde (machine de MAO, voir en-tete de `src/main.rs` : aucune activite
/// inutile pendant l'attente).
pub const CADENCE_SONDE: Duration = Duration::from_secs(1);

/// Decide si la sonde Win32 (`sonde_plein_ecran::ecran_en_plein_ecran`) doit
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

    // --- doit_pauser_ecran ---

    #[test]
    fn doit_pauser_ecran_option_inactive_avec_un_ecran_en_plein_ecran() {
        assert!(!doit_pauser_ecran(false, Some(0), 0));
    }

    #[test]
    fn doit_pauser_ecran_option_active_ecran_concerne() {
        assert!(doit_pauser_ecran(true, Some(1), 1));
    }

    #[test]
    fn doit_pauser_ecran_option_active_autre_ecran() {
        assert!(!doit_pauser_ecran(true, Some(1), 0));
    }

    #[test]
    fn doit_pauser_ecran_option_active_aucun_plein_ecran() {
        assert!(!doit_pauser_ecran(true, None, 0));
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
