//! Internationalisation FR/EN de l'interface.
//!
//! Mecanisme maison sans crate externe : chaque chaine visible a une variante
//! `TrKey` ; `tr()` fait un match exhaustif par langue, le compilateur garantit
//! qu'aucune traduction ne manque. Les chaines dynamiques sont composees au
//! point d'appel a partir de segments (prefixe/suffixe), jamais de templates.

use serde::{Deserialize, Serialize};

/// Langue de l'interface.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

/// Mappe un LANGID Windows vers une langue supportee (fonction pure testable).
/// Le primaire fr (0x0C) donne Fr, tout le reste donne En.
pub fn lang_from_langid(langid: u16) -> Lang {
    if (langid & 0x3FF) == 0x0C {
        Lang::Fr
    } else {
        Lang::En
    }
}

/// Langue par defaut au premier lancement : locale d'affichage Windows.
pub fn detect_system_lang() -> Lang {
    let langid = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    lang_from_langid(langid)
}

/// Une variante par chaine visible de l'interface.
#[allow(dead_code)] // consomme par la migration des chaines (lots i18n suivants)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrKey {
    // Amorce ; les lots suivants ajoutent leurs variantes ICI et dans ALL.
    BtnVueEtendue,
    BtnVueCompacte,
}

impl TrKey {
    /// Toutes les variantes, pour le test d'exhaustivite anti-chaine-vide.
    /// A maintenir a la main : le test `aucune_traduction_vide` echoue si une
    /// variante oubliee rend une chaine vide, et clippy signale les variantes
    /// jamais construites.
    #[allow(dead_code)] // consomme par le test aucune_traduction_vide et la migration des chaines
    pub const ALL: &'static [TrKey] = &[TrKey::BtnVueEtendue, TrKey::BtnVueCompacte];
}

/// Traduction d'une cle dans la langue donnee. Match exhaustif : ajouter une
/// langue ou une cle force a completer toutes les traductions.
#[allow(dead_code)] // consomme par la migration des chaines (lots i18n suivants)
pub fn tr(lang: Lang, key: TrKey) -> &'static str {
    match lang {
        Lang::Fr => match key {
            TrKey::BtnVueEtendue => "Vue \u{e9}tendue",
            TrKey::BtnVueCompacte => "Vue compacte",
        },
        Lang::En => match key {
            TrKey::BtnVueEtendue => "Expanded view",
            TrKey::BtnVueCompacte => "Compact view",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_from_langid_mappe_fr_et_en() {
        // 0x040C = fr-FR, 0x0C0C = fr-CA (primaire 0x0C) ; 0x0409 = en-US.
        assert_eq!(lang_from_langid(0x040C), Lang::Fr);
        assert_eq!(lang_from_langid(0x0C0C), Lang::Fr);
        assert_eq!(lang_from_langid(0x0409), Lang::En);
        assert_eq!(lang_from_langid(0x0407), Lang::En); // de-DE -> defaut En
    }

    #[test]
    fn aucune_traduction_vide() {
        for key in TrKey::ALL {
            for lang in [Lang::Fr, Lang::En] {
                assert!(!tr(lang, *key).is_empty(), "cle {key:?} vide en {lang:?}");
            }
        }
    }

    #[test]
    fn round_trip_serde_lang() {
        let json = serde_json::to_string(&Lang::En).unwrap();
        let back: Lang = serde_json::from_str(&json).unwrap();
        assert_eq!(back, Lang::En);
    }
}
