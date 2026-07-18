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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrKey {
    BtnVueEtendue,
    BtnVueCompacte,
    // --- Lot 3 : migration de src/ui.rs ---
    StatutDossiersRetiresSuffixe,
    StatutCycleReinitialise,
    StatutDemarrageActive,
    StatutDemarrageDesactive,
    PrefixeErreurDemarrageAuto,
    BtnQuitter,
    BtnReinitialiserCycle,
    BtnArreter,
    BtnDemarrer,
    BtnFondPrecedent,
    BtnFondSuivant,
    BtnHistorique,
    BtnRevoirEnCours,
    TitreImagesEnCours,
    TitreImagesPrecedentes,
    LabelPlus10m,
    LabelPlus1m,
    LabelMoins1m,
    BtnCorbeille,
    BtnBannir,
    BtnOuvrir,
    BtnFermerRevue,
    LabelDureePlaceholder,
    TitreIntervalle,
    LabelSecondes,
    BtnParametres,
    TitreDemarrage,
    TooltipLancerDemarrage,
    BtnRetour,
    LabelTheme,
    PilleClair,
    PilleSombre,
    PilleAuto,
    ChkInclureSousDossiers,
    ChkPlusieursVideos,
    ChkLancerRotationDemarrage,
    TitreEcrans,
    ChkUtiliserEcranPrefixe,
    TitreRaccourcis,
    LabelModificateurs,
    ModCtrl,
    ModAlt,
    ModMaj,
    ModWin,
    ActionRevoirPrecedentes,
    ActionPauseReprise,
    ActionAfficherMasquerFenetre,
    SuffixeDejaUtilise,
    StatutAppuieTouche,
    BtnDefinirTouche,
    BtnReinitialiserRaccourcis,
    TitreBannissements,
    LabelAucuneImageBannie,
    BtnSupprimer,
    BtnDebannir,
    PrefixeErreurCorbeille,
    ChipDossiers,
    ChipEpuises,
    ChipVues,
    ChipAffiches,
    BtnAjouterDossier,
    BtnRafraichir,
    BtnConfirmerRetraitTout,
    BtnAnnuler,
    BtnFiltrer,
    BtnToutSupprimer,
    TriLabel,
    TriOrdreAjout,
    TriNom,
    TriAvancement,
    LabelFiltrerDeuxPoints,
    BtnEffacer,
    BtnRecommencer,
    LabelAucuneImage,
    PrefixeEpuise,
}

impl TrKey {
    /// Toutes les variantes, pour le test d'exhaustivite anti-chaine-vide.
    /// A maintenir a la main : le test `aucune_traduction_vide` echoue si une
    /// variante oubliee rend une chaine vide, et clippy signale les variantes
    /// jamais construites.
    #[allow(dead_code)] // consomme uniquement par le test aucune_traduction_vide (hors build release)
    pub const ALL: &'static [TrKey] = &[
        TrKey::BtnVueEtendue,
        TrKey::BtnVueCompacte,
        TrKey::StatutDossiersRetiresSuffixe,
        TrKey::StatutCycleReinitialise,
        TrKey::StatutDemarrageActive,
        TrKey::StatutDemarrageDesactive,
        TrKey::PrefixeErreurDemarrageAuto,
        TrKey::BtnQuitter,
        TrKey::BtnReinitialiserCycle,
        TrKey::BtnArreter,
        TrKey::BtnDemarrer,
        TrKey::BtnFondPrecedent,
        TrKey::BtnFondSuivant,
        TrKey::BtnHistorique,
        TrKey::BtnRevoirEnCours,
        TrKey::TitreImagesEnCours,
        TrKey::TitreImagesPrecedentes,
        TrKey::LabelPlus10m,
        TrKey::LabelPlus1m,
        TrKey::LabelMoins1m,
        TrKey::BtnCorbeille,
        TrKey::BtnBannir,
        TrKey::BtnOuvrir,
        TrKey::BtnFermerRevue,
        TrKey::LabelDureePlaceholder,
        TrKey::TitreIntervalle,
        TrKey::LabelSecondes,
        TrKey::BtnParametres,
        TrKey::TitreDemarrage,
        TrKey::TooltipLancerDemarrage,
        TrKey::BtnRetour,
        TrKey::LabelTheme,
        TrKey::PilleClair,
        TrKey::PilleSombre,
        TrKey::PilleAuto,
        TrKey::ChkInclureSousDossiers,
        TrKey::ChkPlusieursVideos,
        TrKey::ChkLancerRotationDemarrage,
        TrKey::TitreEcrans,
        TrKey::ChkUtiliserEcranPrefixe,
        TrKey::TitreRaccourcis,
        TrKey::LabelModificateurs,
        TrKey::ModCtrl,
        TrKey::ModAlt,
        TrKey::ModMaj,
        TrKey::ModWin,
        TrKey::ActionRevoirPrecedentes,
        TrKey::ActionPauseReprise,
        TrKey::ActionAfficherMasquerFenetre,
        TrKey::SuffixeDejaUtilise,
        TrKey::StatutAppuieTouche,
        TrKey::BtnDefinirTouche,
        TrKey::BtnReinitialiserRaccourcis,
        TrKey::TitreBannissements,
        TrKey::LabelAucuneImageBannie,
        TrKey::BtnSupprimer,
        TrKey::BtnDebannir,
        TrKey::PrefixeErreurCorbeille,
        TrKey::ChipDossiers,
        TrKey::ChipEpuises,
        TrKey::ChipVues,
        TrKey::ChipAffiches,
        TrKey::BtnAjouterDossier,
        TrKey::BtnRafraichir,
        TrKey::BtnConfirmerRetraitTout,
        TrKey::BtnAnnuler,
        TrKey::BtnFiltrer,
        TrKey::BtnToutSupprimer,
        TrKey::TriLabel,
        TrKey::TriOrdreAjout,
        TrKey::TriNom,
        TrKey::TriAvancement,
        TrKey::LabelFiltrerDeuxPoints,
        TrKey::BtnEffacer,
        TrKey::BtnRecommencer,
        TrKey::LabelAucuneImage,
        TrKey::PrefixeEpuise,
    ];
}

/// Traduction d'une cle dans la langue donnee. Match exhaustif : ajouter une
/// langue ou une cle force a completer toutes les traductions.
pub fn tr(lang: Lang, key: TrKey) -> &'static str {
    match lang {
        Lang::Fr => match key {
            TrKey::BtnVueEtendue => "Vue \u{e9}tendue",
            TrKey::BtnVueCompacte => "Vue compacte",
            TrKey::StatutDossiersRetiresSuffixe => " dossier(s) retiré(s).",
            TrKey::StatutCycleReinitialise => "Cycle réinitialisé.",
            TrKey::StatutDemarrageActive => "Lancement au démarrage activé",
            TrKey::StatutDemarrageDesactive => "Lancement au démarrage désactivé",
            TrKey::PrefixeErreurDemarrageAuto => "Erreur démarrage auto: ",
            TrKey::BtnQuitter => "Quitter",
            TrKey::BtnReinitialiserCycle => "Réinitialiser le cycle",
            TrKey::BtnArreter => "Arrêter",
            TrKey::BtnDemarrer => "Démarrer",
            TrKey::BtnFondPrecedent => "Fond précédent",
            TrKey::BtnFondSuivant => "Fond suivant",
            TrKey::BtnHistorique => "Historique",
            TrKey::BtnRevoirEnCours => "Revoir en cours",
            TrKey::TitreImagesEnCours => "Images en cours :",
            TrKey::TitreImagesPrecedentes => "Images précédentes :",
            TrKey::LabelPlus10m => "+10 m",
            TrKey::LabelPlus1m => "+1 m",
            TrKey::LabelMoins1m => "-1 m",
            TrKey::BtnCorbeille => "Corbeille",
            TrKey::BtnBannir => "Bannir",
            TrKey::BtnOuvrir => "Ouvrir",
            TrKey::BtnFermerRevue => "Fermer la revue",
            TrKey::LabelDureePlaceholder => "durée",
            TrKey::TitreIntervalle => "Intervalle",
            TrKey::LabelSecondes => "s",
            TrKey::BtnParametres => "Paramètres",
            TrKey::TitreDemarrage => "Démarrage",
            TrKey::TooltipLancerDemarrage => "Lancer au démarrage de Windows",
            TrKey::BtnRetour => "Retour",
            TrKey::LabelTheme => "Thème :",
            TrKey::PilleClair => "Clair",
            TrKey::PilleSombre => "Sombre",
            TrKey::PilleAuto => "Auto",
            TrKey::ChkInclureSousDossiers => "Inclure les sous-dossiers",
            TrKey::ChkPlusieursVideos => "Plusieurs videos simultanees (au plus une par ecran)",
            TrKey::ChkLancerRotationDemarrage => "Lancer la rotation au démarrage",
            TrKey::TitreEcrans => "Écrans",
            TrKey::ChkUtiliserEcranPrefixe => "Utiliser l'écran",
            TrKey::TitreRaccourcis => "Raccourcis",
            TrKey::LabelModificateurs => "Modificateurs :",
            TrKey::ModCtrl => "Ctrl",
            TrKey::ModAlt => "Alt",
            TrKey::ModMaj => "Maj",
            TrKey::ModWin => "Win",
            TrKey::ActionRevoirPrecedentes => "Revoir précédentes",
            TrKey::ActionPauseReprise => "Pause / Reprise",
            TrKey::ActionAfficherMasquerFenetre => "Afficher / masquer la fenêtre",
            TrKey::SuffixeDejaUtilise => " (déjà utilisé)",
            TrKey::StatutAppuieTouche => "Appuie sur une touche...",
            TrKey::BtnDefinirTouche => "Définir la touche",
            TrKey::BtnReinitialiserRaccourcis => "Réinitialiser les raccourcis",
            TrKey::TitreBannissements => "Bannissements",
            TrKey::LabelAucuneImageBannie => "Aucune image bannie.",
            TrKey::BtnSupprimer => "Supprimer",
            TrKey::BtnDebannir => "Debannir",
            TrKey::PrefixeErreurCorbeille => "Erreur Corbeille: ",
            TrKey::ChipDossiers => "dossiers",
            TrKey::ChipEpuises => "épuisés",
            TrKey::ChipVues => "vues",
            TrKey::ChipAffiches => "affichés",
            TrKey::BtnAjouterDossier => "Ajouter un dossier",
            TrKey::BtnRafraichir => "Rafraîchir",
            TrKey::BtnConfirmerRetraitTout => "Confirmer le retrait de tout",
            TrKey::BtnAnnuler => "Annuler",
            TrKey::BtnFiltrer => "Filtrer",
            TrKey::BtnToutSupprimer => "Tout supprimer",
            TrKey::TriLabel => "Tri",
            TrKey::TriOrdreAjout => "Ordre d'ajout",
            TrKey::TriNom => "Nom",
            TrKey::TriAvancement => "Avancement",
            TrKey::LabelFiltrerDeuxPoints => "Filtrer :",
            TrKey::BtnEffacer => "Effacer",
            TrKey::BtnRecommencer => "Recommencer",
            TrKey::LabelAucuneImage => "aucune image",
            TrKey::PrefixeEpuise => "épuisé ",
        },
        Lang::En => match key {
            TrKey::BtnVueEtendue => "Expanded view",
            TrKey::BtnVueCompacte => "Compact view",
            TrKey::StatutDossiersRetiresSuffixe => " folder(s) removed.",
            TrKey::StatutCycleReinitialise => "Cycle reset.",
            TrKey::StatutDemarrageActive => "Startup launch enabled",
            TrKey::StatutDemarrageDesactive => "Startup launch disabled",
            TrKey::PrefixeErreurDemarrageAuto => "Startup error: ",
            TrKey::BtnQuitter => "Quit",
            TrKey::BtnReinitialiserCycle => "Reset cycle",
            TrKey::BtnArreter => "Stop",
            TrKey::BtnDemarrer => "Start",
            TrKey::BtnFondPrecedent => "Previous wallpaper",
            TrKey::BtnFondSuivant => "Next wallpaper",
            TrKey::BtnHistorique => "History",
            TrKey::BtnRevoirEnCours => "Review current",
            TrKey::TitreImagesEnCours => "Current images:",
            TrKey::TitreImagesPrecedentes => "Previous images:",
            TrKey::LabelPlus10m => "+10 m",
            TrKey::LabelPlus1m => "+1 m",
            TrKey::LabelMoins1m => "-1 m",
            TrKey::BtnCorbeille => "Recycle bin",
            TrKey::BtnBannir => "Ban",
            TrKey::BtnOuvrir => "Open",
            TrKey::BtnFermerRevue => "Close review",
            TrKey::LabelDureePlaceholder => "duration",
            TrKey::TitreIntervalle => "Interval",
            TrKey::LabelSecondes => "s",
            TrKey::BtnParametres => "Settings",
            TrKey::TitreDemarrage => "Startup",
            TrKey::TooltipLancerDemarrage => "Launch at Windows startup",
            TrKey::BtnRetour => "Back",
            TrKey::LabelTheme => "Theme:",
            TrKey::PilleClair => "Light",
            TrKey::PilleSombre => "Dark",
            TrKey::PilleAuto => "Auto",
            TrKey::ChkInclureSousDossiers => "Include subfolders",
            TrKey::ChkPlusieursVideos => "Multiple simultaneous videos (at most one per screen)",
            TrKey::ChkLancerRotationDemarrage => "Start rotation on launch",
            TrKey::TitreEcrans => "Screens",
            TrKey::ChkUtiliserEcranPrefixe => "Use screen",
            TrKey::TitreRaccourcis => "Shortcuts",
            TrKey::LabelModificateurs => "Modifiers:",
            TrKey::ModCtrl => "Ctrl",
            TrKey::ModAlt => "Alt",
            TrKey::ModMaj => "Shift",
            TrKey::ModWin => "Win",
            TrKey::ActionRevoirPrecedentes => "Review previous",
            TrKey::ActionPauseReprise => "Pause / Resume",
            TrKey::ActionAfficherMasquerFenetre => "Show / hide window",
            TrKey::SuffixeDejaUtilise => " (already used)",
            TrKey::StatutAppuieTouche => "Press a key...",
            TrKey::BtnDefinirTouche => "Set key",
            TrKey::BtnReinitialiserRaccourcis => "Reset shortcuts",
            TrKey::TitreBannissements => "Bans",
            TrKey::LabelAucuneImageBannie => "No banned image.",
            TrKey::BtnSupprimer => "Delete",
            TrKey::BtnDebannir => "Unban",
            TrKey::PrefixeErreurCorbeille => "Recycle bin error: ",
            TrKey::ChipDossiers => "folders",
            TrKey::ChipEpuises => "exhausted",
            TrKey::ChipVues => "seen",
            TrKey::ChipAffiches => "shown",
            TrKey::BtnAjouterDossier => "Add folder",
            TrKey::BtnRafraichir => "Refresh",
            TrKey::BtnConfirmerRetraitTout => "Confirm removing all",
            TrKey::BtnAnnuler => "Cancel",
            TrKey::BtnFiltrer => "Filter",
            TrKey::BtnToutSupprimer => "Remove all",
            TrKey::TriLabel => "Sort",
            TrKey::TriOrdreAjout => "Add order",
            TrKey::TriNom => "Name",
            TrKey::TriAvancement => "Progress",
            TrKey::LabelFiltrerDeuxPoints => "Filter:",
            TrKey::BtnEffacer => "Clear",
            TrKey::BtnRecommencer => "Restart",
            TrKey::LabelAucuneImage => "no image",
            TrKey::PrefixeEpuise => "exhausted ",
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
