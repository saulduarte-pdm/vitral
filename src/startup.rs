//! Gestion du lancement automatique au démarrage de Windows.
//!
//! S'appuie sur la clé de registre par utilisateur
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` : mécanisme natif,
//! sans privilège administrateur, sans tâche planifiée ni service résident,
//! cohérent avec la sobriété visée. Le registre est la seule source de vérité ;
//! aucun état n'est dupliqué dans `config.json`.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, E_FAIL};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};

/// Sous-clé `Run` de l'utilisateur courant.
const RUN_SUBKEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Nom de la valeur identifiant cette application dans la clé `Run`.
const VALUE_NAME: PCWSTR = w!("Vitral");
/// Ancien nom de valeur (avant renommage en "Vitral"). Conserve uniquement pour
/// nettoyer l'entree orpheline laissee par les installations existantes : sans
/// ce nettoyage, une entree pointant vers un executable qui n'existe plus
/// resterait dans la clé `Run` (lancement en double ou echec silencieux).
const LEGACY_VALUE_NAME: PCWSTR = w!("WallpaperRotator");

/// Commande ecrite dans `Run` : chemin entre guillemets, puis `--tray`.
pub(crate) fn commande_lancement(chemin: &std::path::Path) -> String {
    format!("\"{}\" --tray", chemin.display())
}

/// Valeur `Vitral` deja presente : reecrire cette commande. Absente : ne pas
/// la creer (ne pas activer le demarrage).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DecisionRun {
    Reecrire { commande: String },
    NePasCreer,
}

pub(crate) fn decider_reparation_run(presente: bool, commande: &str) -> DecisionRun {
    if presente {
        DecisionRun::Reecrire {
            commande: commande.to_string(),
        }
    } else {
        DecisionRun::NePasCreer
    }
}

/// Supprime l'ancienne entree `Run` laissee par les versions anterieures au
/// renommage, si elle existe encore.
///
/// Appele inconditionnellement au demarrage : se contenter de nettoyer dans
/// `set_enabled` laisserait l'entree morte indefiniment chez un utilisateur qui
/// avait active le lancement automatique et qui ne retouche jamais la case.
///
/// Best-effort et silencieux : l'absence de la valeur, comme l'echec
/// d'ouverture de la clé, sont des situations normales sans consequence.
pub fn nettoyer_ancienne_entree() {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_SET_VALUE, &mut hkey)
            != ERROR_SUCCESS
        {
            return;
        }
        let _ = RegDeleteValueW(hkey, LEGACY_VALUE_NAME);
        let _ = RegCloseKey(hkey);
    }
}

/// Si la valeur `Vitral` existe dans `Run`, la reecrit vers l'exe courant
/// (`"<chemin>" --tray`, meme forme que `set_enabled(true)`).
///
/// N'en cree pas une si elle est absente. Best-effort et silencieux : un echec
/// d'ouverture ou d'ecriture ne bloque pas le demarrage.
pub fn reecrire_commande_si_presente() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let commande = commande_lancement(&exe);
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            RUN_SUBKEY,
            0,
            KEY_QUERY_VALUE | KEY_SET_VALUE,
            &mut hkey,
        ) != ERROR_SUCCESS
        {
            return;
        }
        let presente = RegQueryValueExW(hkey, VALUE_NAME, None, None, None, None) == ERROR_SUCCESS;
        if let DecisionRun::Reecrire { commande: a_ecrire } =
            decider_reparation_run(presente, &commande)
        {
            let _ = ecrire_valeur_run(hkey, &a_ecrire);
        }
        let _ = RegCloseKey(hkey);
    }
}

fn ecrire_valeur_run(hkey: HKEY, valeur: &str) -> windows::core::Result<()> {
    let wide: Vec<u16> = valeur.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = unsafe { std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2) };
    unsafe { RegSetValueExW(hkey, VALUE_NAME, 0, REG_SZ, Some(bytes)).ok() }
}

/// Indique si le lancement au démarrage est actuellement actif, c'est-à-dire
/// si la valeur de l'application est présente dans la clé `Run`.
///
/// En cas d'échec d'ouverture du registre, renvoie `false`.
pub fn is_enabled() -> bool {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_QUERY_VALUE, &mut hkey)
            != ERROR_SUCCESS
        {
            return false;
        }
        let present = RegQueryValueExW(hkey, VALUE_NAME, None, None, None, None) == ERROR_SUCCESS;
        let _ = RegCloseKey(hkey);
        present
    }
}

/// Active ou désactive le lancement au démarrage de Windows.
///
/// À l'activation, écrit le chemin de l'exécutable courant (entre guillemets,
/// pour gérer les espaces) dans la clé `Run`. À la désactivation, supprime la
/// valeur ; une valeur déjà absente est traitée comme un succès.
pub fn set_enabled(enable: bool) -> windows::core::Result<()> {
    // La commande est préparée avant d'ouvrir la clé, pour ne pas laisser de
    // handle ouvert si la résolution du chemin de l'exécutable échoue.
    let command_wide: Option<Vec<u16>> = if enable {
        let exe =
            std::env::current_exe().map_err(|_| windows::core::Error::from_hresult(E_FAIL))?;
        let command = commande_lancement(&exe);
        Some(command.encode_utf16().chain(std::iter::once(0)).collect())
    } else {
        None
    };

    unsafe {
        let mut hkey = HKEY::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_SET_VALUE, &mut hkey).ok()?;

        let outcome = match &command_wide {
            Some(wide) => {
                // REG_SZ attend les octets bruts de la chaîne large (UTF-16),
                // terminateur nul inclus.
                let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
                RegSetValueExW(hkey, VALUE_NAME, 0, REG_SZ, Some(bytes))
            }
            None => {
                let status = RegDeleteValueW(hkey, VALUE_NAME);
                if status == ERROR_FILE_NOT_FOUND {
                    ERROR_SUCCESS
                } else {
                    status
                }
            }
        };

        // Nettoyage systematique de l'ancienne valeur (LEGACY_VALUE_NAME), dans
        // les deux branches : sinon un utilisateur ayant deja active le
        // demarrage automatique avant le renommage garderait une entree
        // orpheline pointant vers un executable qui n'existe plus. Best-effort
        // et tolerant a l'absence : le resultat n'affecte pas `outcome`.
        let _ = RegDeleteValueW(hkey, LEGACY_VALUE_NAME);

        let _ = RegCloseKey(hkey);
        outcome.ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commande_met_le_chemin_entre_guillemets_puis_tray() {
        let chemin = std::path::Path::new(r"C:\Program Files\Vitral\vitral.exe");
        assert_eq!(
            commande_lancement(chemin),
            r#""C:\Program Files\Vitral\vitral.exe" --tray"#
        );
    }

    #[test]
    fn presente_reecrit_absente_ne_cree_pas() {
        let commande = r#""C:\Vitral\vitral.exe" --tray"#;
        assert_eq!(
            decider_reparation_run(true, commande),
            DecisionRun::Reecrire {
                commande: commande.to_string(),
            }
        );
        assert_eq!(
            decider_reparation_run(false, commande),
            DecisionRun::NePasCreer
        );
    }
}
