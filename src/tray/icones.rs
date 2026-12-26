//! Chargement des icones embarquees et detection du theme Windows.
//!
//! Fonctions libres utilisees par la construction et la mise a jour du menu
//! tray : icone de zone de notification, icones de menu 16x16, activation du
//! mode sombre des menus popup et lecture du theme des applications.

use tray_icon::Icon;

/// Icone 32x32 de la zone de notification : RGBA brut embarque (aucun decodage).
///
/// Logo V en verre (tools/gen_icons.py) : couleurs quand la rotation est
/// active, version grisee quand elle est arretee.
pub(super) fn make_icon(paused: bool) -> Icon {
    let rgba = if paused {
        include_bytes!("../../assets/tray-pause-32.rgba").to_vec()
    } else {
        include_bytes!("../../assets/tray-active-32.rgba").to_vec()
    };
    Icon::from_rgba(rgba, 32, 32).expect("icone valide")
}

/// Charge une icone de menu 16x16 RGBA embarquee.
///
/// Maquette stitch : les actions de lecture sont ORANGE, les actions
/// utilitaires (seek, revoir, dossiers) VIOLETTES, memes couleurs dans les
/// deux themes (fichiers -color-16). L'icone applicative ("app") est en
/// couleurs natives. ecran-noir, quitter, bannir, debannir, favori et
/// retirer-favori restent monochromes et suivent le theme : `sombre` true ->
/// -light-16 (glyphe clair), false -> -dark-16 (glyphe fonce).
pub(super) fn charger_icone_menu(nom: &str, sombre: bool) -> tray_icon::menu::Icon {
    // Les variantes de chaque icone sont embarquees a la compilation.
    // On ne peut pas construire le chemin dynamiquement avec include_bytes! ;
    // on utilise un match sur le nom pour selectionner les bons octets.
    let rgba: Vec<u8> = match nom {
        "app" => include_bytes!("../../assets/menu/app-16.rgba").to_vec(),
        "demarrer" => include_bytes!("../../assets/menu/demarrer-color-16.rgba").to_vec(),
        "arreter" => include_bytes!("../../assets/menu/arreter-color-16.rgba").to_vec(),
        "suivant" => include_bytes!("../../assets/menu/suivant-color-16.rgba").to_vec(),
        "precedent" => include_bytes!("../../assets/menu/precedent-color-16.rgba").to_vec(),
        "seek" => include_bytes!("../../assets/menu/seek-color-16.rgba").to_vec(),
        "pause" => include_bytes!("../../assets/menu/pause-color-16.rgba").to_vec(),
        "revoir" => include_bytes!("../../assets/menu/revoir-color-16.rgba").to_vec(),
        "fenetre" => include_bytes!("../../assets/menu/fenetre-color-16.rgba").to_vec(),
        "ecran-noir" if sombre => {
            include_bytes!("../../assets/menu/ecran-noir-light-16.rgba").to_vec()
        }
        "ecran-noir" => include_bytes!("../../assets/menu/ecran-noir-dark-16.rgba").to_vec(),
        "quitter" if sombre => include_bytes!("../../assets/menu/quitter-light-16.rgba").to_vec(),
        "quitter" => include_bytes!("../../assets/menu/quitter-dark-16.rgba").to_vec(),
        "bannir" if sombre => include_bytes!("../../assets/menu/bannir-light-16.rgba").to_vec(),
        "bannir" => include_bytes!("../../assets/menu/bannir-dark-16.rgba").to_vec(),
        "debannir" if sombre => include_bytes!("../../assets/menu/debannir-light-16.rgba").to_vec(),
        "debannir" => include_bytes!("../../assets/menu/debannir-dark-16.rgba").to_vec(),
        "favori" if sombre => include_bytes!("../../assets/menu/favori-light-16.rgba").to_vec(),
        "favori" => include_bytes!("../../assets/menu/favori-dark-16.rgba").to_vec(),
        "retirer-favori" if sombre => {
            include_bytes!("../../assets/menu/retirer-favori-light-16.rgba").to_vec()
        }
        "retirer-favori" => {
            include_bytes!("../../assets/menu/retirer-favori-dark-16.rgba").to_vec()
        }
        _ => vec![0u8; 1024],
    };
    tray_icon::menu::Icon::from_rgba(rgba, 16, 16).expect("icone menu valide")
}

/// Active le mode sombre pour les menus popup via l'API non documentee
/// `SetPreferredAppMode` (uxtheme.dll, ordinal 135).
///
/// Cette fonction est utilisee par de nombreuses applications open source
/// (ex. winit, tauri, everything) pour que les menus contextuels suivent
/// le theme sombre du systeme. L'ordinal 135 est stable depuis Windows 10 1903.
/// Signature C : int SetPreferredAppMode(int mode) ou mode=1 = AllowDark.
pub(super) fn activer_menus_sombres() {
    use windows::core::PCSTR;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

    unsafe {
        // Charge uxtheme.dll ; deja charge par le systeme dans la plupart des cas.
        let Ok(hmod) = LoadLibraryA(PCSTR(c"uxtheme.dll".as_ptr() as *const u8)) else {
            return;
        };
        // Recupere SetPreferredAppMode par ordinal 135 (non exporte par nom).
        // PCSTR(135 as *const u8) est la convention Win32 pour un ordinal.
        let Some(proc) = GetProcAddress(hmod, PCSTR(135usize as *const u8)) else {
            return;
        };
        // Transmute vers la signature attendue et appel avec mode=1 (AllowDark).
        let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(proc);
        set_mode(1);

        // `SetPreferredAppMode` ne fait que declarer la preference : sans
        // `FlushMenuThemes` (ordinal 136), uxtheme garde les donnees de theme
        // des menus telles qu'elles etaient au chargement du processus. Les
        // menus popup peuvent alors etre dessines avec un fond sombre et des
        // couleurs de texte du theme precedent -- d'ou un menu qui parait
        // noir, ses entrees n'apparaissant qu'au survol. Les deux appels vont
        // toujours par paire (meme sequence que winit et tauri).
        if let Some(flush) = GetProcAddress(hmod, PCSTR(136usize as *const u8)) {
            let flush_menu_themes: unsafe extern "system" fn() = std::mem::transmute(flush);
            flush_menu_themes();
        }
    }
}

/// Lit la preference de theme des applications depuis le registre Windows.
///
/// Cle : HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize
/// Valeur DWORD : AppsUseLightTheme ; 0 = sombre, 1 ou absent = clair.
/// Retourne true si le theme des applications est sombre.
pub(super) fn theme_apps_sombre() -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

    let cle: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let valeur: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();

    let mut data: u32 = 1; // defaut = clair si lecture impossible
    let mut taille: u32 = std::mem::size_of::<u32>() as u32;

    let ok = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(cle.as_ptr()),
            PCWSTR(valeur.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut _),
            Some(&mut taille),
        )
    };

    // AppsUseLightTheme == 0 signifie theme sombre
    ok.is_ok() && data == 0
}
