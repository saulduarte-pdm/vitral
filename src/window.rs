//! Geometrie de fenetre et ancrage au tray.
//!
//! Regroupe les calculs purs (sans effet de bord, testables) de positionnement
//! de la fenetre principale : ancrage a la tranche de la barre des taches
//! (coin bas-droit si l'accrochage est decoche), clamp dans la zone de
//! travail lors d'un auto-resize, et compensation de la bordure de
//! redimensionnement invisible de Windows 10/11.

use crate::ds::TRAY_MARGIN;

/// Position hors ecran (valeur utilisee par Windows pour les fenetres masquees).
pub(crate) const OFFSCREEN_POS: egui::Pos2 = egui::pos2(-32000.0, -32000.0);

/// Tolerance (points logiques) entre la position observee et la cible
/// d'ancrage : absorbe l'arrondi physique -> logique aux echelles DPI
/// fractionnaires.
pub(crate) const ANCRAGE_TOLERANCE: f32 = 1.5;

/// Nombre maximal de frames a insister sur l'ancrage tray avant de rendre la
/// main (l'OS peut refuser ou ajuster la position demandee).
pub(crate) const TRAY_ANCHOR_MAX_FRAMES: u8 = 30;

/// Vrai quand la position observee de la fenetre (`outer_min`) a atteint la
/// cible d'ancrage, a la tolerance DPI pres. Tant que ce n'est pas le cas, le
/// flag `wants_tray_anchor` doit rester arme : les commandes viewport ne
/// s'appliquent qu'apres la frame, et rendre la main sur la seule
/// comptabilite interne laisse une course ou un changement tardif de taille
/// memorise un `outer_rect` perime (la position d'AVANT l'ancrage) et la
/// restaure.
pub(crate) fn ancrage_atteint(outer_min: Option<egui::Pos2>, cible: egui::Pos2) -> bool {
    outer_min.is_some_and(|m| {
        (m.x - cible.x).abs() <= ANCRAGE_TOLERANCE && (m.y - cible.y).abs() <= ANCRAGE_TOLERANCE
    })
}

/// Position d'ancrage bas-droite : le coin bas-droit VISIBLE de la fenetre
/// touche exactement le coin de la zone de travail. `bordure` est la largeur
/// de la bordure de redimensionnement invisible de Windows 10/11 : le rect
/// outer (celui que winit positionne) deborde du bord visible de cette
/// valeur a gauche, a droite et en bas, l'ancrage la compense donc en
/// poussant l'outer au-dela du coin.
pub(crate) fn tray_anchor_pos_from_rect(
    work_right: i32,
    work_bottom: i32,
    win_size: egui::Vec2,
    bordure: f32,
) -> egui::Pos2 {
    egui::pos2(
        work_right as f32 - win_size.x + bordure,
        work_bottom as f32 - win_size.y + bordure,
    )
}

/// Bord de l'écran occupé par la barre des tâches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TrancheBarre {
    Bas,
    Haut,
    Gauche,
    Droite,
}

/// Déduit la tranche en comparant le rectangle de la barre à celui du
/// moniteur qui la porte. Une barre plus large que haute est en haut ou en
/// bas ; sinon à gauche ou à droite.
pub(crate) fn tranche_depuis_rects(
    barre: windows::Win32::Foundation::RECT,
    ecran: windows::Win32::Foundation::RECT,
) -> TrancheBarre {
    let largeur = barre.right - barre.left;
    let hauteur = barre.bottom - barre.top;
    if largeur >= hauteur {
        let milieu = barre.top + barre.bottom;
        let milieu_ecran = ecran.top + ecran.bottom;
        if milieu < milieu_ecran {
            TrancheBarre::Haut
        } else {
            TrancheBarre::Bas
        }
    } else {
        let milieu = barre.left + barre.right;
        let milieu_ecran = ecran.left + ecran.right;
        if milieu < milieu_ecran {
            TrancheBarre::Gauche
        } else {
            TrancheBarre::Droite
        }
    }
}

/// Coin haut-gauche outer collé à la tranche. L'extrémité le long de la
/// barre est celle de l'horloge : droite si la barre est horizontale, bas
/// si elle est verticale. `compensation` est la même valeur que pour
/// l'ancrage bas-droit (bordure invisible moins le retrait). Le haut de
/// l'outer n'a pas de bordure invisible : il se pose sur `work_top`.
pub(crate) fn ancre_selon_tranche(
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    tranche: TrancheBarre,
    win_size: egui::Vec2,
    compensation: f32,
) -> egui::Pos2 {
    let droite = work_right as f32 - win_size.x + compensation;
    let bas = work_bottom as f32 - win_size.y + compensation;
    match tranche {
        TrancheBarre::Bas | TrancheBarre::Droite => egui::pos2(droite, bas),
        TrancheBarre::Haut => egui::pos2(droite, work_top as f32),
        TrancheBarre::Gauche => egui::pos2(work_left as f32 - compensation, bas),
    }
}

/// Ancrage effectif : la tranche de la barre si l'utilisateur l'a demandé,
/// sinon le coin bas-droit historique.
#[allow(clippy::too_many_arguments)]
pub(crate) fn position_ancrage(
    accrocher: bool,
    tranche: TrancheBarre,
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    win_size: egui::Vec2,
    compensation: f32,
) -> egui::Pos2 {
    if accrocher {
        ancre_selon_tranche(
            work_left,
            work_top,
            work_right,
            work_bottom,
            tranche,
            win_size,
            compensation,
        )
    } else {
        tray_anchor_pos_from_rect(work_right, work_bottom, win_size, compensation)
    }
}

/// Coin qui reste en place quand la fenêtre change de taille. Sans
/// accrochage, c'est le bas-droit. Avec, c'est le coin qui touche la barre
/// du côté de l'horloge.
pub(crate) fn coin_preserve(
    outer: egui::Rect,
    accrocher: bool,
    tranche: TrancheBarre,
) -> egui::Pos2 {
    if accrocher && tranche == TrancheBarre::Haut {
        egui::pos2(outer.max.x, outer.min.y)
    } else if accrocher && tranche == TrancheBarre::Gauche {
        egui::pos2(outer.min.x, outer.max.y)
    } else {
        outer.max
    }
}

/// Coin haut-gauche qui restitue `coin` après un changement de taille.
pub(crate) fn pos_depuis_coin(
    size: egui::Vec2,
    coin: egui::Pos2,
    accrocher: bool,
    tranche: TrancheBarre,
) -> egui::Pos2 {
    if accrocher && tranche == TrancheBarre::Haut {
        egui::pos2(coin.x - size.x, coin.y)
    } else if accrocher && tranche == TrancheBarre::Gauche {
        egui::pos2(coin.x, coin.y - size.y)
    } else {
        egui::pos2(coin.x - size.x, coin.y - size.y)
    }
}

pub(crate) fn pos_depuis_coin_opt(
    origine: egui::Pos2,
    size: egui::Vec2,
    coin: Option<egui::Pos2>,
    accrocher: bool,
    tranche: TrancheBarre,
) -> egui::Pos2 {
    coin.map_or(origine, |c| pos_depuis_coin(size, c, accrocher, tranche))
}

/// Largeur (points logiques) de la bordure de redimensionnement invisible
/// de Windows 10/11 (GetWindowRect deborde du bord visible de cette valeur
/// a gauche, a droite et en bas). Metriques en pixels physiques du moniteur
/// principal, converties en points logiques via `ppp`.
pub(crate) fn bordure_invisible(ppp: f32) -> f32 {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXPADDEDBORDER, SM_CXSIZEFRAME,
    };
    let px = unsafe { GetSystemMetrics(SM_CXSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER) };
    px as f32 / ppp
}

/// Retrait (points logiques) applique a la compensation de bordure : la
/// metrique Windows (8) depasse la bordure reelle (7) d'un pixel, et
/// l'utilisateur veut voir le bord gris de la fenetre 1-2 px en dedans du
/// coin plutot qu'affleurant (choix 2026-07-18).
pub(crate) const ANCRAGE_RETRAIT: f32 = 3.0;

/// Compensation effective d'ancrage pour une bordure invisible donnee :
/// bordure moins le retrait, jamais negative (une compensation negative
/// eloignerait la fenetre du coin au lieu de l'y coller).
pub(crate) fn compensation_ancrage_from_bordure(bordure: f32) -> f32 {
    (bordure - ANCRAGE_RETRAIT).max(0.0)
}

/// Compensation d'ancrage mesuree sur le systeme (voir `bordure_invisible`
/// et `compensation_ancrage_from_bordure`).
pub(crate) fn compensation_ancrage(ppp: f32) -> f32 {
    compensation_ancrage_from_bordure(bordure_invisible(ppp))
}

/// Ramene le coin haut-gauche `pos` d'une fenetre de taille `win_size` (outer,
/// points logiques) dans la zone de travail logique. Cote bas-droit, l'outer
/// peut deborder de `bordure` (bordure invisible : le bord VISIBLE affleure
/// alors le coin, meme tolerance que l'ancrage tray -- sans quoi un depli
/// deplacerait une fenetre ancree). Cote gauche, TRAY_MARGIN de marge ; en
/// haut, le bord exact de la zone (la vue etendue pleine hauteur pose sa
/// barre de titre au ras du haut, retour utilisateur 2026-07-19). Si la
/// fenetre est plus grande que la zone, priorite au bord haut/gauche (barre
/// de titre toujours accessible).
pub(crate) fn clamp_pos_to_work_area(
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    win_size: egui::Vec2,
    pos: egui::Pos2,
    bordure: f32,
) -> egui::Pos2 {
    let max_x = work_right as f32 - win_size.x + bordure;
    let max_y = work_bottom as f32 - win_size.y + bordure;
    egui::pos2(
        pos.x.min(max_x).max(work_left as f32 + TRAY_MARGIN),
        pos.y.min(max_y).max(work_top as f32),
    )
}

/// Comme `clamp_pos_to_work_area`, en laissant l'outer déborder de
/// `bordure` sur la gauche quand la fenêtre est collée à une barre gauche.
#[allow(clippy::too_many_arguments)]
pub(crate) fn clamp_selon_accrochage(
    accrocher: bool,
    tranche: TrancheBarre,
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    win_size: egui::Vec2,
    pos: egui::Pos2,
    bordure: f32,
) -> egui::Pos2 {
    if !accrocher || tranche != TrancheBarre::Gauche {
        return clamp_pos_to_work_area(
            work_left,
            work_top,
            work_right,
            work_bottom,
            win_size,
            pos,
            bordure,
        );
    }
    let max_x = work_right as f32 - win_size.x + bordure;
    let max_y = work_bottom as f32 - win_size.y + bordure;
    egui::pos2(
        pos.x.min(max_x).max(work_left as f32 - bordure),
        pos.y.min(max_y).max(work_top as f32),
    )
}

/// Taille outer predite pour une taille inner desiree : ajoute les decorations
/// mesurees sur la fenetre courante (outer - inner). Sans mesures (viewport pas
/// encore rempli), retombe sur une largeur inchangee et `fallback_title_h` de
/// barre de titre.
pub(crate) fn predicted_outer_size(
    desired: egui::Vec2,
    outer: Option<egui::Rect>,
    inner: Option<egui::Rect>,
    fallback_title_h: f32,
) -> egui::Vec2 {
    let deco = outer
        .zip(inner)
        .map_or(egui::vec2(0.0, fallback_title_h), |(o, i)| {
            o.size() - i.size()
        });
    desired + deco
}

/// Position cible apres un auto-resize : restitue le coin bas-droit memorise
/// avant le resize (`anchor_br`), pour que la fenetre grandisse et retrecisse
/// par le haut et par la gauche en restant posee au meme endroit (au-dessus de
/// la barre des taches, pres du tray). Sans coin memorise, la position
/// actuelle est conservee.
#[cfg(test)]
pub(crate) fn pos_preserving_bottom_right(
    outer: egui::Rect,
    anchor_br: Option<egui::Pos2>,
) -> egui::Pos2 {
    anchor_br.map_or(outer.min, |br| {
        egui::pos2(br.x - outer.width(), br.y - outer.height())
    })
}

pub(crate) fn work_area_rect() -> windows::Win32::Foundation::RECT {
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut rect = windows::Win32::Foundation::RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(std::ptr::addr_of_mut!(rect) as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    rect
}

/// Convertit un rectangle physique (tel que renvoye par les API Win32) en
/// points logiques, composante par composante. Factorise les quatre
/// divisions/arrondis repetes a la main a chaque consommateur de rectangle
/// d'ecran (`app_update.rs`).
pub(crate) fn rect_en_logique(
    rect: windows::Win32::Foundation::RECT,
    ppp: f32,
) -> (i32, i32, i32, i32) {
    (
        (rect.left as f32 / ppp).round() as i32,
        (rect.top as f32 / ppp).round() as i32,
        (rect.right as f32 / ppp).round() as i32,
        (rect.bottom as f32 / ppp).round() as i32,
    )
}

/// Centre (points physiques) d'une fenetre dont le rectangle outer logique est
/// `outer`. Sert a interroger `MonitorFromPoint` : le centre plutot que le
/// coin haut-gauche evite qu'une fenetre a cheval sur deux ecrans bascule
/// selon un pixel de bordure pres de la limite.
pub(crate) fn centre_physique(outer: egui::Rect, ppp: f32) -> (i32, i32) {
    let centre = outer.center();
    (
        (centre.x * ppp).round() as i32,
        (centre.y * ppp).round() as i32,
    )
}

/// Vrai quand le centre physique a changé d'au moins `seuil` pixels
/// (évite de logger à chaque micro-arrondi DPI).
pub(crate) fn centre_a_bouge(
    precedent: Option<(i32, i32)>,
    courant: (i32, i32),
    seuil: i32,
) -> bool {
    match precedent {
        None => true,
        Some((x, y)) => (x - courant.0).abs() >= seuil || (y - courant.1).abs() >= seuil,
    }
}

/// Zone de travail de l'ecran qui porte la zone de notification (le tray).
///
/// On cherche explicitement la fenetre `Shell_TrayWnd` plutot que de supposer
/// l'ecran primaire : une fenetre ouverte depuis l'icone du tray doit
/// apparaitre au coin de l'ecran ou l'utilisateur vient de cliquer, et sur
/// certaines topologies le shell place la barre des taches (et sa zone de
/// notification) sur un ecran secondaire. En cas d'echec a n'importe quelle
/// etape (fenetre introuvable, moniteur introuvable, `GetMonitorInfoW` en
/// echec), on retombe sur `work_area_rect()` (comportement mono-ecran actuel).
pub(crate) fn work_area_rect_tray() -> windows::Win32::Foundation::RECT {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

    unsafe {
        let Ok(tray) = FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null()) else {
            return work_area_rect();
        };
        let monitor =
            windows::Win32::Graphics::Gdi::MonitorFromWindow(tray, MONITOR_DEFAULTTOPRIMARY);
        if monitor.is_invalid() {
            return work_area_rect();
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info as *mut _).as_bool() {
            info.rcWork
        } else {
            work_area_rect()
        }
    }
}

/// Zone de travail de l'ecran qui contient le point physique donne (typiquement
/// le centre de la fenetre principale). Permet a la fenetre deplacee par
/// l'utilisateur sur un ecran secondaire d'y rester lors des auto-resize, au
/// lieu d'etre clampee dans la zone de travail de l'ecran primaire. En cas
/// d'echec, retombe sur `work_area_rect()`.
pub(crate) fn work_area_rect_pour_point(
    x_physique: i32,
    y_physique: i32,
) -> windows::Win32::Foundation::RECT {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };

    unsafe {
        let monitor = MonitorFromPoint(
            POINT {
                x: x_physique,
                y: y_physique,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        if monitor.is_invalid() {
            return work_area_rect();
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info as *mut _).as_bool() {
            info.rcWork
        } else {
            work_area_rect()
        }
    }
}

/// Position du curseur en pixels virtuels, ou `None` si l'API échoue.
pub(crate) fn position_curseur() -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p) }.ok()?;
    Some((p.x, p.y))
}

/// Nouveau style etendu Win32 pour l'etat masque/visible de la fenetre.
///
/// Pose le bit `WS_EX_TOOLWINDOW` quand `masquee` est vrai (une fenetre qui le
/// porte est exclue d'Alt+Tab et de la barre des taches), le retire sinon.
/// Tous les autres bits du style d'entree sont preserves : cette fonction ne
/// connait rien du reste du style de la fenetre.
pub(crate) fn ex_style_pour_etat(ex: u32, masquee: bool) -> u32 {
    use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOOLWINDOW;
    let bit = WS_EX_TOOLWINDOW.0;
    if masquee {
        ex | bit
    } else {
        ex & !bit
    }
}

/// Applique le style etendu correspondant a l'etat masque/visible sur la
/// fenetre Win32 `hwnd_raw`.
///
/// La piste `ViewportBuilder::with_taskbar(false)` (deja posee au demarrage,
/// voir main.rs) ne suffit pas seule : winit l'implemente via
/// `ITaskbarList::DeleteTab`, qui retire uniquement le bouton de la barre des
/// taches, pas l'entree Alt+Tab, et il n'existe aucune ViewportCommand pour la
/// faire varier a l'execution. On pose donc directement le style etendu
/// Win32 `WS_EX_TOOLWINDOW`, qui couvre les deux.
///
/// Sort immediatement si `hwnd_raw` vaut 0 (HWND pas encore resolu : degrade
/// silencieusement plutot que de paniquer). Ne touche rien si le style calcule
/// est deja celui en place, pour eviter la danse ShowWindow a chaque frame ou
/// rien n'a change.
///
/// Le changement de `WS_EX_TOOLWINDOW` sur une fenetre deja affichee n'est pas
/// repris de facon fiable par le shell (barre des taches) sans un cycle
/// SW_HIDE / SW_SHOWNOACTIVATE qui force sa relecture. Cette danse est sans
/// impact visuel ici : dans les deux transitions la fenetre est hors ecran au
/// moment de l'appel (au masquage on vient de l'y envoyer via OuterPosition ;
/// a l'affichage la position reelle n'est reappliquee qu'apres stabilisation
/// de la taille, voir wants_tray_anchor), donc aucun clignotement n'est visible.
pub(crate) fn appliquer_ex_style_masquage(hwnd_raw: isize, masquee: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, ShowWindow, GWL_EXSTYLE, SW_HIDE, SW_SHOWNOACTIVATE,
    };

    if hwnd_raw == 0 {
        return;
    }
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    unsafe {
        let courant = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let nouveau = ex_style_pour_etat(courant, masquee);
        if nouveau == courant {
            return;
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, nouveau as isize);
        // Force le shell a relire le style (voir commentaire de fonction).
        let _ = ShowWindow(hwnd, SW_HIDE);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

/// Vrai si un reveil explicite tray attend le foreground apres ancrage.
pub(crate) fn doit_activer_foreground_apres_ancrage(
    wants_foreground_apres_tray: bool,
    ancrage_termine: bool,
) -> bool {
    wants_foreground_apres_tray && ancrage_termine
}

/// Consomme la demande de foreground si l'ancrage est termine.
/// Renvoie true si l'appelant doit invoquer `demander_foreground`.
pub(crate) fn consommer_demande_foreground_apres_tray(
    wants_foreground_apres_tray: &mut bool,
    ancrage_termine: bool,
) -> bool {
    if doit_activer_foreground_apres_ancrage(*wants_foreground_apres_tray, ancrage_termine) {
        *wants_foreground_apres_tray = false;
        true
    } else {
        false
    }
}

/// Ramene la fenetre principale au premier plan apres un reveil explicite
/// (double-clic tray, raccourci Afficher/masquer). A appeler uniquement
/// lorsque la fenetre est deja visible et ancree.
pub(crate) fn demander_foreground(hwnd_raw: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Threading::AttachThreadInput;
    use windows::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, IsIconic,
        SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };

    if hwnd_raw == 0 {
        return;
    }
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        if SetForegroundWindow(hwnd).as_bool() {
            let _ = BringWindowToTop(hwnd);
            return;
        }
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return;
        }
        let fg_thread = GetWindowThreadProcessId(fg, None);
        let target_thread = GetWindowThreadProcessId(hwnd, None);
        if fg_thread == 0 || target_thread == 0 || fg_thread == target_thread {
            let _ = SetForegroundWindow(hwnd);
            let _ = BringWindowToTop(hwnd);
            return;
        }
        let _ = AttachThreadInput(target_thread, fg_thread, true);
        let _ = SetForegroundWindow(hwnd);
        let _ = BringWindowToTop(hwnd);
        let _ = AttachThreadInput(target_thread, fg_thread, false);
    }
}

/// Zone de travail utilisée pour clamp et ancrage : l'écran figé s'il est
/// choisi, sinon celui du point courant (comportement historique).
pub(crate) fn zone_travail_pour_placement(
    ecran_fenetre: Option<usize>,
    zone_pin: Option<windows::Win32::Foundation::RECT>,
    zone_courante: windows::Win32::Foundation::RECT,
) -> windows::Win32::Foundation::RECT {
    if ecran_fenetre.is_some() {
        zone_pin.unwrap_or(zone_courante)
    } else {
        zone_courante
    }
}

/// Clic exclusif « Fixer la fenêtre sur l'écran N » : cocher sélectionne,
/// décocher le courant revient à aucun (ancrage tray).
pub(crate) fn bascule_ecran_fenetre(actuel: Option<usize>, i: usize, fixer: bool) -> Option<usize> {
    if fixer {
        Some(i)
    } else if actuel == Some(i) {
        None
    } else {
        actuel
    }
}

/// L'écran du tray est déjà la position par défaut : pas de case « Fixer ».
pub(crate) fn doit_proposer_pin(ecran: usize, ecran_tray: Option<usize>) -> bool {
    ecran_tray != Some(ecran)
}

/// Centres dans le même rectangle de travail.
pub(crate) fn meme_ecran(
    a: windows::Win32::Foundation::RECT,
    b: windows::Win32::Foundation::RECT,
) -> bool {
    let cx = (a.left + a.right) / 2;
    let cy = (a.top + a.bottom) / 2;
    cx >= b.left && cx < b.right && cy >= b.top && cy < b.bottom
}

/// Si `pos` n'est plus sur la zone cible (changement d'écran), ancre bas-droite
/// au lieu de coller au bord gauche.
#[cfg(test)]
pub(crate) fn pos_si_hors_zone_ancrer_bas_droite(
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    win_size: egui::Vec2,
    pos: egui::Pos2,
    bordure: f32,
) -> egui::Pos2 {
    let cx = pos.x + win_size.x / 2.0;
    if cx < work_left as f32 || cx > work_right as f32 {
        tray_anchor_pos_from_rect(work_right, work_bottom, win_size, bordure)
    } else {
        clamp_selon_accrochage(
            false,
            TrancheBarre::Bas,
            work_left,
            work_top,
            work_right,
            work_bottom,
            win_size,
            pos,
            bordure,
        )
    }
}

/// Comme `pos_si_hors_zone_ancrer_bas_droite`. Hors zone, l'ancrage suit la
/// tranche si l'utilisateur a coché l'accrochage.
#[allow(clippy::too_many_arguments)]
pub(crate) fn pos_si_hors_zone_selon_accrochage(
    accrocher: bool,
    tranche: TrancheBarre,
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    win_size: egui::Vec2,
    pos: egui::Pos2,
    bordure: f32,
) -> egui::Pos2 {
    let cx = pos.x + win_size.x / 2.0;
    if cx < work_left as f32 || cx > work_right as f32 {
        position_ancrage(
            accrocher,
            tranche,
            work_left,
            work_top,
            work_right,
            work_bottom,
            win_size,
            bordure,
        )
    } else {
        clamp_selon_accrochage(
            accrocher,
            tranche,
            work_left,
            work_top,
            work_right,
            work_bottom,
            win_size,
            pos,
            bordure,
        )
    }
}

/// Tranche de la barre système. `Bas` si la fenêtre du tray ou son moniteur
/// est introuvable.
pub(crate) fn tranche_systeme() -> TrancheBarre {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowRect};

    unsafe {
        let Ok(tray) = FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null()) else {
            return TrancheBarre::Bas;
        };
        let mut barre = windows::Win32::Foundation::RECT::default();
        if GetWindowRect(tray, &mut barre).is_err() {
            return TrancheBarre::Bas;
        }
        let monitor =
            windows::Win32::Graphics::Gdi::MonitorFromWindow(tray, MONITOR_DEFAULTTOPRIMARY);
        if monitor.is_invalid() {
            return TrancheBarre::Bas;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info as *mut _).as_bool() {
            tranche_depuis_rects(barre, info.rcMonitor)
        } else {
            TrancheBarre::Bas
        }
    }
}

/// Zone de travail du moniteur dont `bounds` est le rectangle d'affichage
/// (`IDesktopWallpaper::GetMonitorRECT`).
pub(crate) fn work_area_rect_pour_moniteur(
    bounds: windows::Win32::Foundation::RECT,
) -> windows::Win32::Foundation::RECT {
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };

    unsafe {
        let monitor = MonitorFromRect(&bounds, MONITOR_DEFAULTTONEAREST);
        if monitor.is_invalid() {
            return work_area_rect();
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info as *mut _).as_bool() {
            info.rcWork
        } else {
            work_area_rect()
        }
    }
}

#[cfg(test)]
mod tray_tests {
    use super::{
        ancrage_atteint, ancre_selon_tranche, bascule_ecran_fenetre, centre_physique,
        clamp_pos_to_work_area, clamp_selon_accrochage, coin_preserve,
        compensation_ancrage_from_bordure, consommer_demande_foreground_apres_tray,
        doit_activer_foreground_apres_ancrage, doit_proposer_pin, ex_style_pour_etat,
        pos_depuis_coin, pos_preserving_bottom_right, pos_si_hors_zone_ancrer_bas_droite,
        position_ancrage, predicted_outer_size, rect_en_logique, tranche_depuis_rects,
        tray_anchor_pos_from_rect, zone_travail_pour_placement, TrancheBarre,
    };
    use windows::Win32::Foundation::RECT;

    #[test]
    fn rect_en_logique_echelle_100_pourcent() {
        // ppp = 1.0 : conversion identite.
        let rect = windows::Win32::Foundation::RECT {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1040,
        };
        assert_eq!(rect_en_logique(rect, 1.0), (1920, 0, 3840, 1040));
    }

    #[test]
    fn rect_en_logique_echelle_125_pourcent() {
        // ppp = 1.25 : chaque composante physique divisee par 1.25 et arrondie.
        let rect = windows::Win32::Foundation::RECT {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1040,
        };
        assert_eq!(rect_en_logique(rect, 1.25), (1536, 0, 3072, 832));
    }

    #[test]
    fn centre_physique_ppp_1() {
        // Fenetre outer 520 x 300 posee a (100, 200) : centre logique (360, 350),
        // confondu avec le centre physique a ppp = 1.0.
        let outer = egui::Rect::from_min_size(egui::pos2(100.0, 200.0), egui::vec2(520.0, 300.0));
        assert_eq!(centre_physique(outer, 1.0), (360, 350));
    }

    #[test]
    fn compensation_retire_le_retrait_du_bord_visible() {
        // Metrique Windows 8 pt, retrait 3 : compensation 5, le bord visible
        // s'affiche 2 px en dedans du coin (la bordure reelle fait 7).
        assert_eq!(compensation_ancrage_from_bordure(8.0), 5.0);
    }

    #[test]
    fn compensation_jamais_negative() {
        // Bordure plus petite que le retrait (theme sans bordure invisible) :
        // on ne pousse pas la fenetre en dehors du coin.
        assert_eq!(compensation_ancrage_from_bordure(2.0), 0.0);
    }

    #[test]
    fn ancrage_atteint_position_exacte() {
        let cible = egui::pos2(1392.0, 732.0);
        assert!(ancrage_atteint(Some(cible), cible));
    }

    #[test]
    fn ancrage_atteint_tolere_l_arrondi_dpi() {
        // Un point d'ecart (arrondi physique -> logique a 125% d'echelle) ne
        // doit pas relancer indefiniment la campagne d'ancrage.
        let cible = egui::pos2(1392.0, 732.0);
        assert!(ancrage_atteint(Some(egui::pos2(1393.0, 731.0)), cible));
    }

    #[test]
    fn ancrage_pas_atteint_a_distance() {
        // Fenetre encore a la position d'avant l'ancrage : le flag doit rester
        // arme, sinon un changement tardif de taille restaure cette position.
        let cible = egui::pos2(1392.0, 732.0);
        assert!(!ancrage_atteint(Some(egui::pos2(200.0, 150.0)), cible));
    }

    #[test]
    fn ancrage_pas_atteint_sans_viewport() {
        assert!(!ancrage_atteint(None, egui::pos2(1392.0, 732.0)));
    }

    #[test]
    fn predicted_outer_size_ajoute_les_decorations_mesurees() {
        // Fenetre courante : outer 528 x 340, inner 520 x 300 -> decorations
        // 8 x 40. Pour une inner desiree 520 x 500, outer predite 528 x 540.
        let outer = egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(528.0, 340.0));
        let inner = egui::Rect::from_min_size(egui::pos2(104.0, 132.0), egui::vec2(520.0, 300.0));
        let predicted =
            predicted_outer_size(egui::vec2(520.0, 500.0), Some(outer), Some(inner), 32.0);
        assert_eq!(predicted, egui::vec2(528.0, 540.0));
    }

    #[test]
    fn predicted_outer_size_fallback_sans_viewport() {
        // Sans rects mesures : largeur inchangee, hauteur + barre de titre.
        let predicted = predicted_outer_size(egui::vec2(520.0, 500.0), None, None, 32.0);
        assert_eq!(predicted, egui::vec2(520.0, 532.0));
    }

    #[test]
    fn tray_anchor_pos_coin_bas_droit() {
        // Zone de travail 1920 x 1040 (barre des taches 40px en bas),
        // fenetre outer 520 x 300, bordure invisible 8 : l'outer depasse le
        // coin de la bordure pour que le bord VISIBLE le touche exactement.
        // x attendu = 1920 - 520 + 8 = 1408
        // y attendu = 1040 - 300 + 8 = 748
        let pos = tray_anchor_pos_from_rect(1920, 1040, egui::vec2(520.0, 300.0), 8.0);
        assert_eq!(pos, egui::pos2(1408.0, 748.0));
    }

    #[test]
    fn tray_anchor_pos_barre_gauche() {
        // right = 1920, bottom = 1080, fenetre 520 x 300, bordure 8
        // x = 1920 - 520 + 8 = 1408
        // y = 1080 - 300 + 8 = 788
        let pos = tray_anchor_pos_from_rect(1920, 1080, egui::vec2(520.0, 300.0), 8.0);
        assert_eq!(pos, egui::pos2(1408.0, 788.0));
    }

    #[test]
    fn tray_anchor_pos_sans_bordure_coin_exact() {
        // Bordure invisible nulle : l'outer se confond avec le visible, le
        // coin bas-droit de la fenetre coincide avec le coin de la zone.
        let pos = tray_anchor_pos_from_rect(1920, 1040, egui::vec2(520.0, 300.0), 0.0);
        assert_eq!(pos, egui::pos2(1400.0, 740.0));
    }

    #[test]
    fn clamp_remonte_fenetre_qui_deborde_en_bas() {
        // Zone de travail 0,0 -> 1920,1040 ; fenetre 520 x 600 posee a y=700 :
        // le bas (1300) depasse 1040 + bordure 8, la fenetre doit remonter a
        // y = 1040 - 600 + 8 = 448 (bord VISIBLE affleurant le bas). x inchange.
        let pos = clamp_pos_to_work_area(
            0,
            0,
            1920,
            1040,
            egui::vec2(520.0, 600.0),
            egui::pos2(1392.0, 700.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(1392.0, 448.0));
    }

    #[test]
    fn clamp_ne_bouge_pas_une_fenetre_dans_la_zone() {
        let pos = clamp_pos_to_work_area(
            0,
            0,
            1920,
            1040,
            egui::vec2(520.0, 300.0),
            egui::pos2(1392.0, 732.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(1392.0, 732.0));
    }

    #[test]
    fn repli_redescend_la_fenetre_sur_le_coin_bas_droit_memorise() {
        // Avant depli : fenetre 520 x 600, coin bas-droit a (1912, 1032).
        // Apres repli la fenetre ne fait plus que 300 de haut mais son coin haut
        // est reste a y = 432 : elle doit redescendre pour retrouver bas = 1032,
        // soit y = 1032 - 300 = 732. Largeur inchangee : x = 1912 - 520 = 1392.
        let outer = egui::Rect::from_min_size(egui::pos2(1392.0, 432.0), egui::vec2(520.0, 300.0));
        let pos = pos_preserving_bottom_right(outer, Some(egui::pos2(1912.0, 1032.0)));
        assert_eq!(pos, egui::pos2(1392.0, 732.0));
    }

    #[test]
    fn elargissement_revue_grandit_vers_la_gauche() {
        // Fenetre passee de 520 a 800 de large (revue ouverte), coin haut-gauche
        // encore a x = 1392 : le bord droit memorise 1912 impose
        // x = 1912 - 800 = 1112, la fenetre s'etend vers la gauche.
        let outer = egui::Rect::from_min_size(egui::pos2(1392.0, 432.0), egui::vec2(800.0, 600.0));
        let pos = pos_preserving_bottom_right(outer, Some(egui::pos2(1912.0, 1032.0)));
        assert_eq!(pos, egui::pos2(1112.0, 432.0));
    }

    #[test]
    fn sans_coin_memorise_la_position_reste_inchangee() {
        let outer = egui::Rect::from_min_size(egui::pos2(1392.0, 432.0), egui::vec2(520.0, 300.0));
        let pos = pos_preserving_bottom_right(outer, None);
        assert_eq!(pos, egui::pos2(1392.0, 432.0));
    }

    #[test]
    fn clamp_ne_sort_pas_par_le_haut_si_fenetre_trop_grande() {
        // Fenetre plus haute que la zone de travail : priorite au bord haut
        // exact (y = top), le bas peut depasser mais la barre de titre reste
        // accessible.
        let pos = clamp_pos_to_work_area(
            0,
            0,
            1920,
            1040,
            egui::vec2(520.0, 1200.0),
            egui::pos2(1392.0, 500.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(1392.0, 0.0));
    }

    #[test]
    fn clamp_vue_etendue_pleine_hauteur_touche_le_haut() {
        // Vue etendue : outer = hauteur de zone + compensation (1040 + 8).
        // max_y = 1040 - 1048 + 8 = 0 : la fenetre se cale exactement au bord
        // haut, et son bas visible affleure le bas de la zone.
        let pos = clamp_pos_to_work_area(
            0,
            0,
            1920,
            1040,
            egui::vec2(520.0, 1048.0),
            egui::pos2(1392.0, 200.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(1392.0, 0.0));
    }

    #[test]
    fn clamp_reste_sur_ecran_secondaire() {
        // Ecran secondaire a droite du primaire (1920 x 1040) : zone de travail
        // left = 1920, right = 3840. Fenetre 520 x 300 posee a (3300, 900), donc
        // en debordement bas (900 + 300 = 1200 > 1040) : le clamp doit la
        // remonter (y = 1040 - 300 + 8 = 748) SANS toucher x, qui reste sur
        // l'ecran secondaire (3300). Avec le rectangle de l'ecran PRIMAIRE
        // (right = 1920) a la place, x serait ramene a 1920 - 520 + 8 = 1408 :
        // c'est exactement le bug que ce chantier corrige.
        let pos = clamp_pos_to_work_area(
            1920,
            0,
            3840,
            1040,
            egui::vec2(520.0, 300.0),
            egui::pos2(3300.0, 900.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(3300.0, 748.0));
        assert!(
            pos.x >= 1920.0,
            "la fenetre ne doit pas repasser sous x = 1920"
        );
    }

    #[test]
    fn ex_style_pose_le_bit_toolwindow_quand_masquee() {
        use windows::Win32::UI::WindowsAndMessaging::{WS_EX_APPWINDOW, WS_EX_TOOLWINDOW};
        // Autres bits (ici WS_EX_APPWINDOW) preserves.
        let ex = WS_EX_APPWINDOW.0;
        let nouveau = ex_style_pour_etat(ex, true);
        assert_eq!(nouveau, ex | WS_EX_TOOLWINDOW.0);
    }

    #[test]
    fn ex_style_retire_le_bit_toolwindow_quand_visible() {
        use windows::Win32::UI::WindowsAndMessaging::{WS_EX_APPWINDOW, WS_EX_TOOLWINDOW};
        let ex = WS_EX_APPWINDOW.0 | WS_EX_TOOLWINDOW.0;
        let nouveau = ex_style_pour_etat(ex, false);
        assert_eq!(nouveau, WS_EX_APPWINDOW.0);
    }

    #[test]
    fn ex_style_idempotent() {
        let ex = 0u32;
        let une_fois = ex_style_pour_etat(ex, true);
        let deux_fois = ex_style_pour_etat(une_fois, true);
        assert_eq!(une_fois, deux_fois);

        let visible_une_fois = ex_style_pour_etat(une_fois, false);
        let visible_deux_fois = ex_style_pour_etat(visible_une_fois, false);
        assert_eq!(visible_une_fois, visible_deux_fois);
    }

    #[test]
    fn ancrage_tray_sur_ecran_secondaire() {
        // Ecran secondaire a droite : right = 3840, bottom = 1040. L'ancrage
        // doit viser le coin bas-droit de CET ecran, pas celui du primaire
        // (qui donnerait x = 1408).
        // x = 3840 - 520 + 8 = 3328
        // y = 1040 - 300 + 8 = 748
        let pos = tray_anchor_pos_from_rect(3840, 1040, egui::vec2(520.0, 300.0), 8.0);
        assert_eq!(pos, egui::pos2(3328.0, 748.0));
    }

    #[test]
    fn zone_travail_sans_pin_reste_celle_du_point_courant() {
        let courant = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let pin = RECT {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
        };
        assert_eq!(
            zone_travail_pour_placement(None, Some(pin), courant),
            courant
        );
    }

    #[test]
    fn zone_travail_avec_pin_prend_l_ecran_fixe() {
        let courant = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let pin = RECT {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
        };
        assert_eq!(
            zone_travail_pour_placement(Some(1), Some(pin), courant),
            pin
        );
        assert_eq!(zone_travail_pour_placement(Some(1), None, courant), courant);
    }

    #[test]
    fn bascule_ecran_fenetre_est_exclusive_avec_aucun() {
        assert_eq!(bascule_ecran_fenetre(None, 0, true), Some(0));
        assert_eq!(bascule_ecran_fenetre(Some(0), 1, true), Some(1));
        assert_eq!(bascule_ecran_fenetre(Some(1), 1, false), None);
        assert_eq!(bascule_ecran_fenetre(Some(0), 1, false), Some(0));
    }

    #[test]
    fn pas_de_pin_sur_l_ecran_du_tray() {
        assert!(!doit_proposer_pin(0, Some(0)));
        assert!(doit_proposer_pin(1, Some(0)));
        assert!(doit_proposer_pin(0, Some(1)));
        assert!(doit_proposer_pin(0, None));
    }

    #[test]
    fn changement_d_ecran_ancre_bas_droite_pas_a_gauche() {
        // Fenêtre à droite de l'écran 1 (BR 1920×1040, taille 520×300 → min 1400).
        // Zone cible = écran 2 (1920–3840). Un clamp naïf la plaque en x=1928.
        let pos = pos_si_hors_zone_ancrer_bas_droite(
            1920,
            0,
            3840,
            1040,
            egui::vec2(520.0, 300.0),
            egui::pos2(1400.0, 740.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(3328.0, 748.0));
    }

    #[test]
    fn deja_sur_l_ecran_cible_le_clamp_conserve_le_bas_droit() {
        let pos = pos_si_hors_zone_ancrer_bas_droite(
            1920,
            0,
            3840,
            1040,
            egui::vec2(520.0, 300.0),
            egui::pos2(3328.0, 748.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(3328.0, 748.0));
    }

    #[test]
    fn foreground_apres_ancrage_exige_les_deux_conditions() {
        assert!(!doit_activer_foreground_apres_ancrage(false, true));
        assert!(!doit_activer_foreground_apres_ancrage(true, false));
        assert!(doit_activer_foreground_apres_ancrage(true, true));
    }

    #[test]
    fn consommer_demande_foreground_apres_tray_consomme_une_fois() {
        let mut flag = true;
        assert!(consommer_demande_foreground_apres_tray(&mut flag, true));
        assert!(!flag);
        assert!(!consommer_demande_foreground_apres_tray(&mut flag, true));
    }

    #[test]
    fn consommer_demande_foreground_apres_tray_ignore_sans_ancrage() {
        let mut flag = true;
        assert!(!consommer_demande_foreground_apres_tray(&mut flag, false));
        assert!(flag);
    }

    #[test]
    fn ancre_barre_en_bas_reste_le_coin_bas_droit() {
        let taille = egui::vec2(520.0, 300.0);
        let pos = ancre_selon_tranche(0, 0, 1920, 1040, TrancheBarre::Bas, taille, 8.0);
        assert_eq!(pos, tray_anchor_pos_from_rect(1920, 1040, taille, 8.0));
    }

    #[test]
    fn ancre_barre_en_haut_colle_la_tranche_superieure_a_droite() {
        // Zone sous une barre de 40 px. Le haut de l'outer touche le haut
        // de la zone (pas de bordure invisible en haut). Le droit garde
        // la compensation.
        let pos = ancre_selon_tranche(
            0,
            40,
            1920,
            1080,
            TrancheBarre::Haut,
            egui::vec2(520.0, 300.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(1408.0, 40.0));
    }

    #[test]
    fn ancre_barre_a_gauche_colle_la_tranche_gauche_en_bas() {
        // Zone à droite d'une barre de 48 px. x = 48 - 8, y = 1080 - 300 + 8.
        let pos = ancre_selon_tranche(
            48,
            0,
            1920,
            1080,
            TrancheBarre::Gauche,
            egui::vec2(520.0, 300.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(40.0, 788.0));
    }

    #[test]
    fn ancre_barre_a_droite_colle_la_tranche_droite_en_bas() {
        // Zone à gauche d'une barre : right = 1872. Même formule que le
        // bas-droit, sur cette zone.
        let pos = ancre_selon_tranche(
            0,
            0,
            1872,
            1080,
            TrancheBarre::Droite,
            egui::vec2(520.0, 300.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(1360.0, 788.0));
    }

    #[test]
    fn sans_accrochage_la_gauche_reste_au_coin_bas_droit() {
        let pos = position_ancrage(
            false,
            TrancheBarre::Gauche,
            48,
            0,
            1920,
            1080,
            egui::vec2(520.0, 300.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(1408.0, 788.0));
    }

    #[test]
    fn avec_accrochage_la_gauche_quitte_le_coin_bas_droit() {
        let pos = position_ancrage(
            true,
            TrancheBarre::Gauche,
            48,
            0,
            1920,
            1080,
            egui::vec2(520.0, 300.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(40.0, 788.0));
    }

    #[test]
    fn tranche_lue_sur_les_quatre_bords() {
        let ecran = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        assert_eq!(
            tranche_depuis_rects(
                RECT {
                    left: 0,
                    top: 1040,
                    right: 1920,
                    bottom: 1080,
                },
                ecran,
            ),
            TrancheBarre::Bas,
        );
        assert_eq!(
            tranche_depuis_rects(
                RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 40,
                },
                ecran,
            ),
            TrancheBarre::Haut,
        );
        assert_eq!(
            tranche_depuis_rects(
                RECT {
                    left: 0,
                    top: 0,
                    right: 48,
                    bottom: 1080,
                },
                ecran,
            ),
            TrancheBarre::Gauche,
        );
        assert_eq!(
            tranche_depuis_rects(
                RECT {
                    left: 1872,
                    top: 0,
                    right: 1920,
                    bottom: 1080,
                },
                ecran,
            ),
            TrancheBarre::Droite,
        );
    }

    #[test]
    fn elargissement_barre_en_haut_grandit_vers_le_bas() {
        let outer = egui::Rect::from_min_size(egui::pos2(1408.0, 40.0), egui::vec2(520.0, 300.0));
        let coin = coin_preserve(outer, true, TrancheBarre::Haut);
        let pos = pos_depuis_coin(egui::vec2(520.0, 420.0), coin, true, TrancheBarre::Haut);
        assert_eq!(pos, egui::pos2(1408.0, 40.0));
    }

    #[test]
    fn elargissement_barre_a_gauche_grandit_vers_la_droite() {
        let outer = egui::Rect::from_min_size(egui::pos2(40.0, 788.0), egui::vec2(520.0, 300.0));
        let coin = coin_preserve(outer, true, TrancheBarre::Gauche);
        let pos = pos_depuis_coin(egui::vec2(700.0, 300.0), coin, true, TrancheBarre::Gauche);
        assert_eq!(pos, egui::pos2(40.0, 788.0));
    }

    #[test]
    fn clamp_laisse_une_fenetre_collee_a_gauche() {
        let pos = clamp_selon_accrochage(
            true,
            TrancheBarre::Gauche,
            48,
            0,
            1920,
            1080,
            egui::vec2(520.0, 300.0),
            egui::pos2(40.0, 788.0),
            8.0,
        );
        assert_eq!(pos, egui::pos2(40.0, 788.0));
    }
}

#[cfg(test)]
mod centre_a_bouge_tests {
    use super::centre_a_bouge;

    #[test]
    fn premier_point_compte_comme_changement() {
        assert!(centre_a_bouge(None, (10, 20), 8));
    }

    #[test]
    fn micro_arrondi_ignore() {
        assert!(!centre_a_bouge(Some((100, 200)), (101, 200), 8));
    }

    #[test]
    fn saut_decran_detecte() {
        assert!(centre_a_bouge(Some((100, 200)), (2000, 200), 8));
    }
}
