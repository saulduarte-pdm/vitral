//! Case « écran de veille » : lecture et écriture du registre utilisateur.
//!
//! `HKCU\Control Panel\Desktop` : `SCRNSAVE.EXE` et `ScreenSaveActive`.
//! Cocher désigne ce programme. Décocher ne retire la valeur que si elle
//! pointe déjà vers notre `.scr`. Rien n'est écrit à l'installation.

use std::path::{Path, PathBuf};

use windows::core::{w, Error, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ, REG_VALUE_TYPE,
};

const DESKTOP: PCWSTR = w!("Control Panel\\Desktop");
const SCR_VALUE: PCWSTR = w!("SCRNSAVE.EXE");
const ACTIVE_VALUE: PCWSTR = w!("ScreenSaveActive");

/// État lu dans Windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Registration {
    pub path: Option<String>,
    pub active: bool,
}

/// Écriture à appliquer, ou rien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Write {
    None,
    Designate { path: String },
    Withdraw,
}

/// Échec d'application de la case. L'appelant relit l'état réel.
#[derive(Debug)]
pub(crate) enum ApplyError {
    Exe,
    ScrMissing,
    Registry(Error),
}

impl std::fmt::Display for ApplyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApplyError::Exe => write!(f, "executable path"),
            ApplyError::ScrMissing => write!(f, "vitral.scr missing"),
            ApplyError::Registry(err) => write!(f, "{err}"),
        }
    }
}

/// Chemin du `.scr` à côté de l'exécutable (`vitral.exe` -> `vitral.scr`).
pub(crate) fn scr_path_from_exe(exe: &Path) -> PathBuf {
    exe.with_extension("scr")
}

/// Même chemin, sans tenir compte de la casse, des guillemets ni des slashs.
pub(crate) fn paths_equal(a: &str, b: &str) -> bool {
    fn norm(s: &str) -> String {
        s.trim()
            .trim_matches('"')
            .replace('/', "\\")
            .to_ascii_lowercase()
    }
    norm(a) == norm(b)
}

/// Réparation du chemin `SCRNSAVE.EXE` au démarrage.
/// Ne touche pas `ScreenSaveActive`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReparationScr {
    Rien,
    Reecrire { chemin: String },
}

/// Nom de fichier, guillemets et slashs retirés comme pour `paths_equal`.
fn nom_fichier_scr(valeur: &str) -> String {
    let normalise = valeur
        .trim()
        .trim_matches('"')
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_string();
    normalise
        .rsplit('\\')
        .next()
        .unwrap_or(normalise.as_str())
        .to_string()
}

/// Autre `.scr`, valeur absente ou chemin déjà courant : rien.
/// Un fichier nommé `vitral.scr` (casse ignorée) mais ailleurs : réécrire
/// vers le `.scr` courant.
pub(crate) fn decider_reparation_scr(valeur: Option<&str>, scr_courant: &str) -> ReparationScr {
    let Some(valeur) = valeur.map(str::trim).filter(|s| !s.is_empty()) else {
        return ReparationScr::Rien;
    };
    if paths_equal(valeur, scr_courant) {
        return ReparationScr::Rien;
    }
    if paths_equal(&nom_fichier_scr(valeur), "vitral.scr") {
        ReparationScr::Reecrire {
            chemin: scr_courant.to_string(),
        }
    } else {
        ReparationScr::Rien
    }
}

/// La case est cochée seulement si Windows lance déjà notre `.scr`.
pub(crate) fn checkbox_checked(reg: &Registration, our_scr: &str) -> bool {
    reg.active
        && reg
            .path
            .as_deref()
            .is_some_and(|path| paths_equal(path, our_scr))
}

/// Décide l'écriture. Décocher un autre écran de veille ne touche à rien.
pub(crate) fn write_for(want: bool, reg: &Registration, our_scr: &str) -> Write {
    if want {
        Write::Designate {
            path: our_scr.to_string(),
        }
    } else if checkbox_checked(reg, our_scr) {
        Write::Withdraw
    } else {
        Write::None
    }
}

pub(crate) fn is_enabled() -> bool {
    let Ok(scr) = our_scr() else {
        return false;
    };
    let Ok(reg) = read() else {
        return false;
    };
    checkbox_checked(&reg, &scr.display().to_string())
}

pub(crate) fn apply(want: bool) -> Result<(), ApplyError> {
    let scr = our_scr().map_err(|_| ApplyError::Exe)?;
    if want && !scr.is_file() {
        return Err(ApplyError::ScrMissing);
    }
    let reg = read().map_err(ApplyError::Registry)?;
    let scr_text = scr.display().to_string();
    match write_for(want, &reg, &scr_text) {
        Write::None => Ok(()),
        Write::Designate { path } => write_designate(&path).map_err(ApplyError::Registry),
        Write::Withdraw => write_withdraw().map_err(ApplyError::Registry),
    }
}

/// Si `SCRNSAVE.EXE` désigne déjà un fichier nommé `vitral.scr`, réécrit la
/// valeur vers le `.scr` courant. Ne crée pas la valeur si elle est absente,
/// ne touche pas un autre écran de veille, et ne modifie pas `ScreenSaveActive`.
///
/// Best-effort et silencieux.
pub(crate) fn reparer_chemin_scr() {
    let Ok(scr) = our_scr() else {
        return;
    };
    let Ok(reg) = read() else {
        return;
    };
    let courant = scr.display().to_string();
    if let ReparationScr::Reecrire { chemin } =
        decider_reparation_scr(reg.path.as_deref(), &courant)
    {
        let _ = ecrire_scr_seulement(&chemin);
    }
}

/// Écrit uniquement `SCRNSAVE.EXE`. N'allume ni n'éteint la veille.
fn ecrire_scr_seulement(path: &str) -> windows::core::Result<()> {
    with_write_key(|hkey| set_sz(hkey, SCR_VALUE, path))
}

fn our_scr() -> std::io::Result<PathBuf> {
    Ok(scr_path_from_exe(&std::env::current_exe()?))
}

fn read() -> windows::core::Result<Registration> {
    unsafe {
        let mut hkey = HKEY::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, DESKTOP, 0, KEY_QUERY_VALUE, &mut hkey).ok()?;
        let path = query_sz(hkey, SCR_VALUE);
        let active = query_sz(hkey, ACTIVE_VALUE).is_some_and(|v| v.trim() == "1");
        let _ = RegCloseKey(hkey);
        Ok(Registration { path, active })
    }
}

fn write_designate(path: &str) -> windows::core::Result<()> {
    with_write_key(|hkey| {
        set_sz(hkey, SCR_VALUE, path)?;
        set_sz(hkey, ACTIVE_VALUE, "1")?;
        Ok(())
    })
}

fn write_withdraw() -> windows::core::Result<()> {
    with_write_key(|hkey| {
        let status = unsafe { RegDeleteValueW(hkey, SCR_VALUE) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            status.ok()?;
        }
        set_sz(hkey, ACTIVE_VALUE, "0")?;
        Ok(())
    })
}

fn with_write_key(
    body: impl FnOnce(HKEY) -> windows::core::Result<()>,
) -> windows::core::Result<()> {
    unsafe {
        let mut hkey = HKEY::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, DESKTOP, 0, KEY_SET_VALUE, &mut hkey).ok()?;
        let outcome = body(hkey);
        let _ = RegCloseKey(hkey);
        outcome
    }
}

fn set_sz(hkey: HKEY, name: PCWSTR, value: &str) -> windows::core::Result<()> {
    let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = unsafe { std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2) };
    unsafe { RegSetValueExW(hkey, name, 0, REG_SZ, Some(bytes)).ok() }
}

fn query_sz(hkey: HKEY, name: PCWSTR) -> Option<String> {
    unsafe {
        let mut kind = REG_VALUE_TYPE::default();
        let mut bytes = 0u32;
        if RegQueryValueExW(hkey, name, None, Some(&mut kind), None, Some(&mut bytes))
            != ERROR_SUCCESS
        {
            return None;
        }
        if bytes == 0 {
            return Some(String::new());
        }
        let mut buf = vec![0u16; (bytes as usize / 2) + 1];
        if RegQueryValueExW(
            hkey,
            name,
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg(path: Option<&str>, active: bool) -> Registration {
        Registration {
            path: path.map(str::to_string),
            active,
        }
    }

    #[test]
    fn scr_path_replaces_the_exe_extension() {
        assert_eq!(
            scr_path_from_exe(Path::new(r"C:\Vitral\vitral.exe")),
            PathBuf::from(r"C:\Vitral\vitral.scr")
        );
        assert_eq!(
            scr_path_from_exe(Path::new(r"C:\Vitral\vitral.scr")),
            PathBuf::from(r"C:\Vitral\vitral.scr")
        );
    }

    #[test]
    fn paths_ignore_case_quotes_and_slashes() {
        assert!(paths_equal(r"C:\Vitral\vitral.scr", "c:/vitral/vitral.scr"));
        assert!(paths_equal(
            r#""C:\Vitral\vitral.scr""#,
            r"C:\Vitral\vitral.scr"
        ));
        assert!(!paths_equal(r"C:\Other\photo.scr", r"C:\Vitral\vitral.scr"));
    }

    #[test]
    fn checked_only_when_ours_and_active() {
        let ours = r"C:\Vitral\vitral.scr";
        assert!(checkbox_checked(&reg(Some(ours), true), ours));
        assert!(!checkbox_checked(&reg(Some(ours), false), ours));
        assert!(!checkbox_checked(
            &reg(Some(r"C:\Windows\System32\mystify.scr"), true),
            ours
        ));
        assert!(!checkbox_checked(&reg(None, true), ours));
    }

    #[test]
    fn check_designates_our_scr() {
        let ours = r"C:\Vitral\vitral.scr";
        assert_eq!(
            write_for(true, &reg(None, false), ours),
            Write::Designate {
                path: ours.to_string()
            }
        );
    }

    #[test]
    fn uncheck_withdraws_only_when_we_are_current() {
        let ours = r"C:\Vitral\vitral.scr";
        assert_eq!(
            write_for(false, &reg(Some(ours), true), ours),
            Write::Withdraw
        );
        assert_eq!(
            write_for(
                false,
                &reg(Some(r"C:\Windows\System32\mystify.scr"), true),
                ours
            ),
            Write::None
        );
        assert_eq!(write_for(false, &reg(Some(ours), false), ours), Write::None);
    }

    #[test]
    fn reparation_autre_scr_ne_fait_rien() {
        let courant = r"C:\Vitral\vitral.scr";
        assert_eq!(
            decider_reparation_scr(Some(r"C:\Windows\System32\mystify.scr"), courant),
            ReparationScr::Rien
        );
        assert_eq!(
            decider_reparation_scr(Some(r"C:\Windows\System32\photo.scr"), courant),
            ReparationScr::Rien
        );
    }

    #[test]
    fn reparation_ancien_vitral_scr_reecrit_vers_le_courant() {
        let courant = r"C:\Vitral\vitral.scr";
        assert_eq!(
            decider_reparation_scr(Some(r"D:\Ancien\vitral.scr"), courant),
            ReparationScr::Reecrire {
                chemin: courant.to_string(),
            }
        );
    }

    #[test]
    fn reparation_deja_courant_ne_fait_rien() {
        let courant = r"C:\Vitral\vitral.scr";
        assert_eq!(
            decider_reparation_scr(Some(courant), courant),
            ReparationScr::Rien
        );
        assert_eq!(
            decider_reparation_scr(Some(r#""c:/vitral/vitral.scr""#), courant),
            ReparationScr::Rien
        );
    }

    #[test]
    fn reparation_absente_ne_fait_rien() {
        assert_eq!(
            decider_reparation_scr(None, r"C:\Vitral\vitral.scr"),
            ReparationScr::Rien
        );
    }

    #[test]
    fn reparation_vitral_scr_casse_differente_reecrit() {
        let courant = r"C:\Vitral\vitral.scr";
        assert_eq!(
            decider_reparation_scr(Some(r"D:\Ancien\VITRAL.SCR"), courant),
            ReparationScr::Reecrire {
                chemin: courant.to_string(),
            }
        );
        assert_eq!(
            decider_reparation_scr(Some(r#""D:/Ancien/VITRAL.SCR""#), courant),
            ReparationScr::Reecrire {
                chemin: courant.to_string(),
            }
        );
    }
}
