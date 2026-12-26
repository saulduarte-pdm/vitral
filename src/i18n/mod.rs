//! Internationalisation de l'interface.
//!
//! Mecanisme maison sans crate externe : chaque chaine visible a une variante
//! `TrKey` ; `tr()` delegue a un sous-module par langue, chacun faisant un
//! match exhaustif sur `TrKey`, le compilateur garantit qu'aucune traduction
//! ne manque. Ajouter une langue = un sous-module, une variante de `Lang`
//! (a inscrire dans `Lang::TOUTES`, `code()` et `langid_primaire()`) et une
//! entree dans la table des drapeaux de `src/ui.rs`. Les chaines dynamiques sont composees au point
//! d'appel a partir de segments (prefixe/suffixe), jamais de templates.

mod en;
mod es;
mod fr;
mod hi;
mod pt;
mod zh;

use serde::{Deserialize, Serialize};

/// Langue de l'interface.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
    Pt,
    Es,
    Hi,
    Zh,
}

impl Lang {
    /// Toutes les langues supportees, dans l'ordre d'affichage du selecteur.
    /// Ajouter une langue se resume a l'inserer ici (et dans les tables
    /// dependantes : traductions, drapeaux).
    pub const TOUTES: &'static [Lang] =
        &[Lang::Fr, Lang::En, Lang::Pt, Lang::Es, Lang::Hi, Lang::Zh];

    /// Code affiche en repli quand le drapeau n'est pas charge.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "FR",
            Lang::En => "EN",
            Lang::Pt => "PT",
            Lang::Es => "ES",
            Lang::Hi => "HI",
            Lang::Zh => "ZH",
        }
    }

    /// Nom dans la langue elle-même (puces Paramètres, commit UI suivant).
    #[allow(dead_code)]
    pub fn nom_natif(self) -> &'static str {
        match self {
            Lang::Fr => "Français",
            Lang::En => "English",
            Lang::Pt => "Português",
            Lang::Es => "Español",
            Lang::Hi => "हिन्दी",
            Lang::Zh => "中文",
        }
    }

    /// Identifiant de langue primaire Windows (LANGID & 0x3FF) correspondant.
    pub fn langid_primaire(self) -> u16 {
        match self {
            Lang::Fr => 0x0C,
            Lang::En => 0x09,
            Lang::Pt => 0x16,
            Lang::Es => 0x0A,
            Lang::Hi => 0x39,
            Lang::Zh => 0x04,
        }
    }
}

/// Mappe un LANGID Windows vers une langue supportee (fonction pure testable).
/// Le primaire fr (0x0C) donne Fr, tout le reste donne En (repli par defaut).
pub fn lang_from_langid(langid: u16) -> Lang {
    let primaire = langid & 0x3FF;
    Lang::TOUTES
        .iter()
        .copied()
        .find(|lang| lang.langid_primaire() == primaire)
        .unwrap_or(Lang::En)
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
    /// Libelle du grand CTA de transport (regie compacte et etendue) : capitales
    /// dans les ecritures qui en ont, pour le niveau "grosses touches magnetoscope".
    /// Distinct de BtnArreter/BtnDemarrer, qui restent en casse normale pour le menu tray.
    BtnArreterCta,
    BtnDemarrerCta,
    BtnFondPrecedent,
    BtnFondSuivant,
    BtnHistorique,
    BtnRevoirEnCours,
    TitreImagesEnCours,
    TitreImagesPrecedentes,
    LabelPlus10m,
    LabelPlus1m,
    LabelMoins1m,
    LabelMoins10m,
    LabelUniteMinutes,
    BtnCorbeille,
    BtnBannir,
    BtnOuvrir,
    BtnFermerRevue,
    LabelDureePlaceholder,
    TitreIntervalle,
    LabelSecondes,
    AmorceProchain,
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
    ChkDemarrerVueEtendue,
    TitreEcrans,
    ChkUtiliserEcranPrefixe,
    ChkFixerFenetreEcranPrefixe,
    ChkAccrocherBarre,
    OngletGeneral,
    OngletDossiers,
    OngletFavoris,
    OngletBannis,
    OngletRaccourcis,
    // --- Lot P1-2 : sixieme onglet Avance (synchro, historique, video, diag) ---
    OngletAvance,
    BandeSynchronisation,
    BandeHistoriqueAvance,
    BandeVideoAvance,
    BandeDiagnostic,
    BtnOuvrirDiagnostic,
    TitreRaccourcis,
    LabelModificateurs,
    ModCtrl,
    ModAlt,
    ModMaj,
    ModWin,
    ActionRevoirPrecedentes,
    ActionPauseReprise,
    ActionAfficherMasquerFenetre,
    ActionFavori,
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
    BtnToutRecommencer,
    BtnConfirmerToutRecommencer,
    TriLabel,
    TriOrdreAjout,
    TriNom,
    TriAvancement,
    LabelFiltrerDeuxPoints,
    BtnEffacer,
    BtnRecommencer,
    LabelAucuneImage,
    PrefixeEpuise,
    // --- Lot 4 : migration de src/tray.rs, src/main.rs, src/rotation.rs ---
    TrayStartStop,
    TrayEcranNoirQuitter,
    TrayOuvrirFenetre,
    TraySeekEcranPrefixe,
    TraySeekMoins10Suffixe,
    TraySeekMoins1Suffixe,
    TraySeekPlus1Suffixe,
    TraySeekPlus10Suffixe,
    // --- Menu tray : bannir/debannir le fond courant d'un ecran ---
    TrayBanSuffixe,
    TrayDebanSuffixe,
    // --- Chantier favoris : marquer/demarquer le fond courant d'un ecran ---
    TrayFavoriSuffixe,
    TrayRetirerFavoriSuffixe,
    // --- Lot 4 (chantier tray) : sous-menu "Fond precedent" etendu par ecran ---
    TrayHistoriqueSuffixe,
    // --- Chantier profils (lot 3a) : libelle du sous-menu tray "Profils" ---
    TrayProfilsSousMenu,
    TrayTooltipProchainFondPrefixe,
    TrayTooltipRotationActive,
    TrayTooltipRotationPause,
    StatutEcransDetectesSuffixe,
    PrefixeErreurSauvegardeEtat,
    PrefixeErreurSauvegardeConfig,
    StatutToutesVues,
    StatutImagesAVoirSuffixe,
    StatutAucuneImage,
    StatutScanEnCours,
    StatusLigne,
    PrefixeVideoIllisible,
    StatutStockEpuise,
    StatutPlusImagesStock,
    StatutSeulesVideosRestent,
    // --- P0-5 : reset du cycle inline en vue compacte ---
    BtnRecommencerCycleInline,
    ErreurEcranPrefixe,
    StatutDernieresImages,
    StatutFondsAppliques,
    StatutImageBannie,
    StatutImageDebannie,
    StatutAucunFondPrecedent,
    StatutFondsPrecedentsReappliques,
    StatutImageEnvoyeeCorbeille,
    ErreurFataleTitreSuffixe,
    ErreurFataleDescriptionPrefixe,
    PrefixeLancementMpvEchoue,
    PrefixeWorkerWEchoue,
    ErreurMpvIntrouvable,
    PrefixeMonitorRectEchoue,
    RotationEcranPrefixe,
    RotationEcranNoir,
    RotationVideoPrefixe,
    RotationErreurPrefixe,
    RotationEcransEnErreurSuffixe,
    // --- Lot 2 (P4 confiance mpv) : verification d'integrite de mpv.exe ---
    TitreIntegriteMpv,
    StatutIntegriteConforme,
    StatutIntegriteNonConforme,
    StatutIntegriteInconnu,
    StatutIntegriteIndisponible,
    StatutIntegritePasEncoreVerifiee,
    StatutIntegriteMpvAbsent,
    LabelEmpreinteCalculee,
    LabelEmpreinteAttendue,
    AlerteIntegriteNonConforme,
    // --- Recyclage d'images pour ecran affame (stock non-video epuise) ---
    StatutImagesRecyclees,
    // --- Vraie pause du menu tray (distincte de ActionPauseReprise, garde
    // pour le libelle du raccourci clavier des Parametres) ---
    TrayPause,
    TrayReprendre,
    // --- Lot 4b (chantier tray) : clic sur une entree du sous-menu
    // historique par ecran ---
    StatutHistoriqueEcranIndisponible,
    PrefixeHistoriqueFichierDisparu,
    // --- Chantier profils (lot 1) : libelle du profil par defaut implicite ---
    ProfilDefaut,
    // --- Chantier profils (lot 2) : carte Profils de la page Parametres ---
    LabelProfil,
    LabelNomProfil,
    BtnProfilNouveau,
    BtnProfilRenommer,
    BtnProfilSupprimer,
    ProfilNouveauNomParDefaut,
    StatutProfilDernier,
    // --- Chantier profils (lot 4c-a) : profil virtuel "Favoris" ---
    ProfilFavoris,
    LibJouerFavoris,
    ProfilHorsFavoris,
    LibHorsFavoris,
    StatutAucunFavori,
    // --- Chantier actions rapides historique (lot 6a) : libelles courts
    // d'actions d'une entree d'historique (cles encore dans ALL ; le
    // sous-menu tray correspondant n'existe plus) ---
    TrayActionAfficher,
    TrayActionFavoriAjouter,
    TrayActionFavoriRetirer,
    TrayActionBannir,
    TrayActionDebannir,
    TrayActionOuvrirEmplacement,
    // --- Chantier pause selective plein ecran (lot 7a) : case a cocher des
    // Parametres ---
    LabelPausePleinEcran,
    // --- Chantier extinction Windows (lot 8) : case a cocher des Parametres ---
    LabelFermerAvecWindows,
    // --- Phase 8 (destylisation, quota d'icones) : badge Demarrage du bas de
    // fenetre, textes courts distincts de StatutDemarrageActive/Desactive
    // (phrases longues utilisees ailleurs comme message de statut) ---
    LabelDemarrageActif,
    LabelDemarrageDesactive,
    // --- Console de regie : habillage sombre + liste favoris ---
    HabillageGraphite,
    HabillageArdoise,
    TitreFavorisListe,
    LabelAucunFavori,
    BtnEcranNoir,
    TooltipEcranNoirSansQuitter,
    LabelEnLecture,
    LabelEnPause,
    LabelArrete,
    LabelNoir,
    LabelVid,
    LabelImg,
    LabelDossier,
    LabelDossiers,
    FiltreTout,
    FiltreFavoris,
    FiltreBannis,
    FiltreVideos,
    FiltreImages,
    FiltreJournal,
    ColHeure,
    ColEcr,
    ColFichier,
    ColEvenement,
    ColType,
    ColVue,
    ColActions,
    LabelEntrees,
    LabelBanni,
    LabelVueFaite,
    LabelEnCours,
    BtnJetons,
    TitreEditeurJetons,
    BtnFermer,
    TitreBandeTheme,
    TitreBandeLangue,
    TitreBandeDossiers,
    TitreBandeSysteme,
    TitreBandeProfil,
    BtnRetirerDossier,
    JetonUsageBg,
    JetonUsageSurface,
    JetonUsageHairline,
    JetonUsageInk,
    JetonUsageInkMuted,
    JetonUsageOxide,
    JetonUsageOxideDim,
    HabillagePapier,
    HabillagePerso,
    BtnSauverCouleurs,
    ChkHistoriqueMemoire,
    BtnEffacerHistorique,
    BtnEffacerJournal,
    JournalVide,
    JournalIntegriteMpvOk,
    JournalIntegriteMpvAlerte,
    JournalIntegriteMpvIndisponible,
    ChkHorsCloud,
    StatutHistoriqueEfface,
    TitreConfirmEffacerHistorique,
    CorpsConfirmEffacerHistorique,
    // --- Console de régie (commit 3) : clés régie dédiées ---
    // Onglets table session
    FiltreVid,
    FiltreImg,
    // En-têtes table session
    ColEcran,
    Chemin,
    // Statut session
    SessionActuelle,
    AucunePose,
    // Dialogue effacer historique
    EffacerHistorique,
    EffacerHistoriqueTitre,
    EffacerHistoriqueMessage,
    // Paramètres thème
    ThemePerso,
    PalettePerso,
    // Paramètres dossiers
    HorsCloud,
    MemoireSeule,
    // Modes vue
    Compacte,
    Etendue,
    // Sections compacte
    Transport,
    Puits,
    Pied,
    // Infobulle tray
    DoubleClicTray,
    // États compact maquette 1c / 1d
    LabelAucuneSource,
    TexteAucuneSource,
    AideEtatVideMasquer,
    EtatVideIntervalleHint,
    LabelCycleArrete,
    LabelTransportIndisponible,
    /// Case de la bande système : désigner Vitral comme écran de veille.
    ChkEcranDeVeille,
    StatutVeilleActive,
    StatutVeilleDesactive,
    PrefixeErreurVeille,
    ErreurVeilleScrAbsent,
    // Interface Moderne (docs/specs/2026-10-02-interface-moderne-v2.md).
    TitreBandeInterface,
    TrayInterface,
    PilleLegacy,
    PilleModerne,
    AideInterface,
    BtnChoisir,
    BtnPoser,
    ModelesCouleurs,
    CouleurFond,
    CouleurPrincipale,
    BtnRetablirCouleurs,
    AideCouleurs,
    /// Bande de l'interface Moderne, devant le nom du profil.
    PrefixeProfil,
    PrefixeChoisirPour,
    AideChoisir,
    PrefixeHistoriqueDe,
    BtnParcourir,
    MentionAffiche,
    MentionDejaAffiche,
    MentionNonPose,
    MentionHorsDossiers,
    VerdictEnCours,
    VerdictEchec,
    DetailEnCours,
    DetailEchecImage,
    DetailEchecMoniteur,
    DetailEchecVideo,
    PrefixeDernierEnregistre,
    MentionAffichageNonRelu,
    BtnSuivantEcran,
    BtnNoir,
    LabelAucunFond,
    ListeChoixVide,
    StatutFichierRefuse,
    StatutEcranAbsent,
    MentionFigePleinEcran,
    MentionUneSeuleVideo,
    StatutRienPourCetEcran,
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
        TrKey::BtnArreterCta,
        TrKey::BtnDemarrerCta,
        TrKey::BtnFondPrecedent,
        TrKey::BtnFondSuivant,
        TrKey::BtnHistorique,
        TrKey::BtnRevoirEnCours,
        TrKey::TitreImagesEnCours,
        TrKey::TitreImagesPrecedentes,
        TrKey::LabelPlus10m,
        TrKey::LabelPlus1m,
        TrKey::LabelMoins1m,
        TrKey::LabelMoins10m,
        TrKey::LabelUniteMinutes,
        TrKey::BtnCorbeille,
        TrKey::BtnBannir,
        TrKey::BtnOuvrir,
        TrKey::BtnFermerRevue,
        TrKey::LabelDureePlaceholder,
        TrKey::TitreIntervalle,
        TrKey::LabelSecondes,
        TrKey::AmorceProchain,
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
        TrKey::ChkDemarrerVueEtendue,
        TrKey::TitreEcrans,
        TrKey::ChkUtiliserEcranPrefixe,
        TrKey::ChkFixerFenetreEcranPrefixe,
        TrKey::ChkAccrocherBarre,
        TrKey::OngletGeneral,
        TrKey::OngletDossiers,
        TrKey::OngletFavoris,
        TrKey::OngletBannis,
        TrKey::OngletRaccourcis,
        TrKey::OngletAvance,
        TrKey::BandeSynchronisation,
        TrKey::BandeHistoriqueAvance,
        TrKey::BandeVideoAvance,
        TrKey::BandeDiagnostic,
        TrKey::BtnOuvrirDiagnostic,
        TrKey::TitreRaccourcis,
        TrKey::LabelModificateurs,
        TrKey::ModCtrl,
        TrKey::ModAlt,
        TrKey::ModMaj,
        TrKey::ModWin,
        TrKey::ActionRevoirPrecedentes,
        TrKey::ActionPauseReprise,
        TrKey::ActionAfficherMasquerFenetre,
        TrKey::ActionFavori,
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
        TrKey::BtnToutRecommencer,
        TrKey::BtnConfirmerToutRecommencer,
        TrKey::TriLabel,
        TrKey::TriOrdreAjout,
        TrKey::TriNom,
        TrKey::TriAvancement,
        TrKey::LabelFiltrerDeuxPoints,
        TrKey::BtnEffacer,
        TrKey::BtnRecommencer,
        TrKey::LabelAucuneImage,
        TrKey::PrefixeEpuise,
        TrKey::TrayStartStop,
        TrKey::TrayEcranNoirQuitter,
        TrKey::TrayOuvrirFenetre,
        TrKey::TraySeekEcranPrefixe,
        TrKey::TraySeekMoins10Suffixe,
        TrKey::TraySeekMoins1Suffixe,
        TrKey::TraySeekPlus1Suffixe,
        TrKey::TraySeekPlus10Suffixe,
        TrKey::TrayBanSuffixe,
        TrKey::TrayDebanSuffixe,
        TrKey::TrayFavoriSuffixe,
        TrKey::TrayRetirerFavoriSuffixe,
        TrKey::TrayHistoriqueSuffixe,
        TrKey::TrayTooltipProchainFondPrefixe,
        TrKey::TrayTooltipRotationActive,
        TrKey::TrayTooltipRotationPause,
        TrKey::StatutEcransDetectesSuffixe,
        TrKey::PrefixeErreurSauvegardeEtat,
        TrKey::PrefixeErreurSauvegardeConfig,
        TrKey::StatutToutesVues,
        TrKey::StatutImagesAVoirSuffixe,
        TrKey::StatutAucuneImage,
        TrKey::StatutScanEnCours,
        TrKey::StatusLigne,
        TrKey::PrefixeVideoIllisible,
        TrKey::StatutStockEpuise,
        TrKey::StatutPlusImagesStock,
        TrKey::StatutSeulesVideosRestent,
        TrKey::BtnRecommencerCycleInline,
        TrKey::ErreurEcranPrefixe,
        TrKey::StatutDernieresImages,
        TrKey::StatutFondsAppliques,
        TrKey::StatutImageBannie,
        TrKey::StatutImageDebannie,
        TrKey::StatutAucunFondPrecedent,
        TrKey::StatutFondsPrecedentsReappliques,
        TrKey::StatutImageEnvoyeeCorbeille,
        TrKey::ErreurFataleTitreSuffixe,
        TrKey::ErreurFataleDescriptionPrefixe,
        TrKey::PrefixeLancementMpvEchoue,
        TrKey::PrefixeWorkerWEchoue,
        TrKey::ErreurMpvIntrouvable,
        TrKey::PrefixeMonitorRectEchoue,
        TrKey::RotationEcranPrefixe,
        TrKey::RotationEcranNoir,
        TrKey::RotationVideoPrefixe,
        TrKey::RotationErreurPrefixe,
        TrKey::RotationEcransEnErreurSuffixe,
        TrKey::TitreIntegriteMpv,
        TrKey::StatutIntegriteConforme,
        TrKey::StatutIntegriteNonConforme,
        TrKey::StatutIntegriteInconnu,
        TrKey::StatutIntegriteIndisponible,
        TrKey::StatutIntegritePasEncoreVerifiee,
        TrKey::StatutIntegriteMpvAbsent,
        TrKey::LabelEmpreinteCalculee,
        TrKey::LabelEmpreinteAttendue,
        TrKey::AlerteIntegriteNonConforme,
        TrKey::StatutImagesRecyclees,
        TrKey::TrayPause,
        TrKey::TrayReprendre,
        TrKey::StatutHistoriqueEcranIndisponible,
        TrKey::PrefixeHistoriqueFichierDisparu,
        TrKey::ProfilDefaut,
        TrKey::LabelProfil,
        TrKey::LabelNomProfil,
        TrKey::BtnProfilNouveau,
        TrKey::BtnProfilRenommer,
        TrKey::BtnProfilSupprimer,
        TrKey::ProfilNouveauNomParDefaut,
        TrKey::StatutProfilDernier,
        TrKey::TrayProfilsSousMenu,
        TrKey::ProfilFavoris,
        TrKey::LibJouerFavoris,
        TrKey::ProfilHorsFavoris,
        TrKey::LibHorsFavoris,
        TrKey::StatutAucunFavori,
        TrKey::TrayActionAfficher,
        TrKey::TrayActionFavoriAjouter,
        TrKey::TrayActionFavoriRetirer,
        TrKey::TrayActionBannir,
        TrKey::TrayActionDebannir,
        TrKey::TrayActionOuvrirEmplacement,
        TrKey::LabelPausePleinEcran,
        TrKey::LabelFermerAvecWindows,
        TrKey::LabelDemarrageActif,
        TrKey::LabelDemarrageDesactive,
        TrKey::HabillageGraphite,
        TrKey::HabillageArdoise,
        TrKey::TitreFavorisListe,
        TrKey::LabelAucunFavori,
        TrKey::BtnEcranNoir,
        TrKey::TooltipEcranNoirSansQuitter,
        TrKey::LabelEnLecture,
        TrKey::LabelEnPause,
        TrKey::LabelArrete,
        TrKey::LabelNoir,
        TrKey::LabelVid,
        TrKey::LabelImg,
        TrKey::LabelDossier,
        TrKey::LabelDossiers,
        TrKey::FiltreTout,
        TrKey::FiltreFavoris,
        TrKey::FiltreBannis,
        TrKey::FiltreVideos,
        TrKey::FiltreImages,
        TrKey::FiltreJournal,
        TrKey::ColHeure,
        TrKey::ColEcr,
        TrKey::ColFichier,
        TrKey::ColEvenement,
        TrKey::ColType,
        TrKey::ColVue,
        TrKey::ColActions,
        TrKey::LabelEntrees,
        TrKey::LabelBanni,
        TrKey::LabelVueFaite,
        TrKey::LabelEnCours,
        TrKey::BtnJetons,
        TrKey::TitreEditeurJetons,
        TrKey::BtnFermer,
        TrKey::TitreBandeTheme,
        TrKey::TitreBandeLangue,
        TrKey::TitreBandeDossiers,
        TrKey::TitreBandeSysteme,
        TrKey::TitreBandeProfil,
        TrKey::BtnRetirerDossier,
        TrKey::JetonUsageBg,
        TrKey::JetonUsageSurface,
        TrKey::JetonUsageHairline,
        TrKey::JetonUsageInk,
        TrKey::JetonUsageInkMuted,
        TrKey::JetonUsageOxide,
        TrKey::JetonUsageOxideDim,
        TrKey::HabillagePapier,
        TrKey::HabillagePerso,
        TrKey::BtnSauverCouleurs,
        TrKey::ChkHistoriqueMemoire,
        TrKey::BtnEffacerHistorique,
        TrKey::BtnEffacerJournal,
        TrKey::JournalVide,
        TrKey::JournalIntegriteMpvOk,
        TrKey::JournalIntegriteMpvAlerte,
        TrKey::JournalIntegriteMpvIndisponible,
        TrKey::ChkHorsCloud,
        TrKey::StatutHistoriqueEfface,
        TrKey::TitreConfirmEffacerHistorique,
        TrKey::CorpsConfirmEffacerHistorique,
        TrKey::FiltreVid,
        TrKey::FiltreImg,
        TrKey::ColEcran,
        TrKey::Chemin,
        TrKey::SessionActuelle,
        TrKey::AucunePose,
        TrKey::EffacerHistorique,
        TrKey::EffacerHistoriqueTitre,
        TrKey::EffacerHistoriqueMessage,
        TrKey::ThemePerso,
        TrKey::PalettePerso,
        TrKey::HorsCloud,
        TrKey::MemoireSeule,
        TrKey::Compacte,
        TrKey::Etendue,
        TrKey::Transport,
        TrKey::Puits,
        TrKey::Pied,
        TrKey::DoubleClicTray,
        TrKey::LabelAucuneSource,
        TrKey::TexteAucuneSource,
        TrKey::AideEtatVideMasquer,
        TrKey::EtatVideIntervalleHint,
        TrKey::LabelCycleArrete,
        TrKey::LabelTransportIndisponible,
        TrKey::ChkEcranDeVeille,
        TrKey::StatutVeilleActive,
        TrKey::StatutVeilleDesactive,
        TrKey::PrefixeErreurVeille,
        TrKey::ErreurVeilleScrAbsent,
        TrKey::TitreBandeInterface,
        TrKey::TrayInterface,
        TrKey::PilleLegacy,
        TrKey::PilleModerne,
        TrKey::AideInterface,
        TrKey::BtnChoisir,
        TrKey::BtnPoser,
        TrKey::ModelesCouleurs,
        TrKey::CouleurFond,
        TrKey::CouleurPrincipale,
        TrKey::BtnRetablirCouleurs,
        TrKey::AideCouleurs,
        TrKey::PrefixeProfil,
        TrKey::PrefixeChoisirPour,
        TrKey::AideChoisir,
        TrKey::PrefixeHistoriqueDe,
        TrKey::BtnParcourir,
        TrKey::MentionAffiche,
        TrKey::MentionDejaAffiche,
        TrKey::MentionNonPose,
        TrKey::MentionHorsDossiers,
        TrKey::VerdictEnCours,
        TrKey::VerdictEchec,
        TrKey::DetailEnCours,
        TrKey::DetailEchecImage,
        TrKey::DetailEchecMoniteur,
        TrKey::DetailEchecVideo,
        TrKey::PrefixeDernierEnregistre,
        TrKey::MentionAffichageNonRelu,
        TrKey::BtnSuivantEcran,
        TrKey::BtnNoir,
        TrKey::LabelAucunFond,
        TrKey::ListeChoixVide,
        TrKey::StatutFichierRefuse,
        TrKey::StatutEcranAbsent,
        TrKey::MentionFigePleinEcran,
        TrKey::MentionUneSeuleVideo,
        TrKey::StatutRienPourCetEcran,
    ];
}

/// Traduction d'une cle dans la langue donnee. Delegue au sous-module de
/// chaque langue, dont le match exhaustif garantit qu'aucune traduction ne
/// manque.
pub fn tr(lang: Lang, key: TrKey) -> &'static str {
    match lang {
        Lang::Fr => fr::tr(key),
        Lang::En => en::tr(key),
        Lang::Pt => pt::tr(key),
        Lang::Es => es::tr(key),
        Lang::Hi => hi::tr(key),
        Lang::Zh => zh::tr(key),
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
    fn stop_est_identique_dans_les_six_locales() {
        // Invariant sur lequel repose le budget de largeur du bouton NOIR : le
        // libelle agrandi tient dans NOIR_W parce qu'il fait quatre caracteres
        // dans TOUTES les locales. Traduire cette cle casserait le calcul.
        for lang in Lang::TOUTES {
            assert_eq!(
                tr(*lang, TrKey::LabelNoir),
                "STOP",
                "LabelNoir traduit en {:?}",
                lang
            );
        }
    }

    #[test]
    fn toutes_les_langues_ont_un_nom_natif() {
        for lang in Lang::TOUTES {
            assert!(!lang.nom_natif().is_empty());
        }
        assert_eq!(Lang::Fr.nom_natif(), "Français");
        assert_eq!(Lang::Zh.nom_natif(), "中文");
    }

    #[test]
    fn toutes_les_langues_ont_un_code_distinct() {
        let codes: Vec<&str> = Lang::TOUTES.iter().map(|l| l.code()).collect();
        for code in &codes {
            assert!(!code.is_empty(), "code de langue vide");
        }
        for i in 0..codes.len() {
            for j in (i + 1)..codes.len() {
                assert_ne!(codes[i], codes[j], "codes de langue en doublon");
            }
        }
    }

    #[test]
    fn lang_from_langid_reconnait_chaque_langue() {
        for lang in Lang::TOUTES {
            assert_eq!(lang_from_langid(lang.langid_primaire()), *lang);
        }
    }

    #[test]
    fn aide_etat_vide_fr_explique_masquer_et_quitter_dans_le_tray() {
        let t = tr(Lang::Fr, TrKey::AideEtatVideMasquer).to_lowercase();
        assert!(t.contains("masque"), "{t}");
        assert!(t.contains("quitter"), "{t}");
        assert!(t.contains("notification") || t.contains("tray"), "{t}");
    }

    #[test]
    fn hint_intervalle_etat_vide_fr_mentionne_l_intervalle() {
        let t = tr(Lang::Fr, TrKey::EtatVideIntervalleHint).to_lowercase();
        assert!(t.contains("intervalle"), "{t}");
    }

    #[test]
    fn puits_arretes_affichent_a_l_arret_pas_cycle_arrete() {
        let t = tr(Lang::Fr, TrKey::LabelCycleArrete);
        assert_eq!(t, tr(Lang::Fr, TrKey::LabelArrete));
        assert!(!t.to_lowercase().contains("cycle arrêté"), "{t}");
        assert!(t.contains("ARRÊT"), "{t}");
    }

    #[test]
    fn plusieurs_videos_et_debannie_ont_les_accents_fr() {
        let videos = tr(Lang::Fr, TrKey::ChkPlusieursVideos);
        assert!(videos.contains("vidéos"), "{videos}");
        assert!(videos.contains("simultanées"), "{videos}");
        assert!(videos.contains("écran"), "{videos}");
        assert_eq!(tr(Lang::Fr, TrKey::StatutImageDebannie), "Image débannie");
        assert!(tr(Lang::Fr, TrKey::TrayDebanSuffixe).contains("débannir"));
    }

    #[test]
    fn tooltip_noir_precise_sans_quitter_tray_quitte_toujours() {
        let tip = tr(Lang::Fr, TrKey::TooltipEcranNoirSansQuitter).to_lowercase();
        assert!(tip.contains("sans quitter"), "{tip}");
        let tray = tr(Lang::Fr, TrKey::TrayEcranNoirQuitter);
        assert!(tray.contains("Quitter"), "{tray}");
        assert!(!tray.to_lowercase().contains("sans quitter"), "{tray}");
    }

    #[test]
    fn jouer_les_favoris_distinct_du_filtre_et_de_l_onglet() {
        let jouer = tr(Lang::Fr, TrKey::LibJouerFavoris);
        assert_eq!(jouer, "Jouer les favoris");
        assert_eq!(tr(Lang::Fr, TrKey::FiltreFavoris), "FAVORIS");
        assert_eq!(tr(Lang::Fr, TrKey::OngletFavoris), "Favoris");
        assert_ne!(jouer, tr(Lang::Fr, TrKey::FiltreFavoris));
        assert_ne!(jouer, tr(Lang::Fr, TrKey::OngletFavoris));
    }

    #[test]
    fn hors_favoris_distinct_de_jouer_les_favoris() {
        assert_eq!(tr(Lang::Fr, TrKey::LibHorsFavoris), "Hors favoris");
        assert_eq!(tr(Lang::Fr, TrKey::ProfilHorsFavoris), "Hors favoris");
        assert_ne!(
            tr(Lang::Fr, TrKey::LibHorsFavoris),
            tr(Lang::Fr, TrKey::LibJouerFavoris)
        );
    }

    #[test]
    fn cta_transport_en_capitales_sans_toucher_le_tray() {
        // Le grand CTA de transport appartient au niveau "grosses touches
        // magnetoscope" : capitales dans les ecritures qui en ont. Les cles
        // BtnArreter / BtnDemarrer restent en casse normale, elles servent au
        // menu tray.
        for lang in Lang::TOUTES {
            for (cta, base) in [
                (TrKey::BtnArreterCta, TrKey::BtnArreter),
                (TrKey::BtnDemarrerCta, TrKey::BtnDemarrer),
            ] {
                let valeur = tr(*lang, cta);
                assert_eq!(
                    valeur,
                    valeur.to_uppercase(),
                    "CTA {cta:?} pas en capitales en {lang:?} : {valeur:?}"
                );
                // Meme mot que le libelle tray, a la casse pres.
                assert_eq!(
                    valeur,
                    tr(*lang, base).to_uppercase(),
                    "CTA {cta:?} diverge du libelle tray en {lang:?}"
                );
            }
        }
        assert_eq!(tr(Lang::Fr, TrKey::BtnArreterCta), "ARRÊTER");
        assert_eq!(tr(Lang::Fr, TrKey::BtnDemarrerCta), "DÉMARRER");
        // Les libelles du menu tray ne bougent pas.
        assert_eq!(tr(Lang::Fr, TrKey::BtnArreter), "Arrêter");
        assert_eq!(tr(Lang::Fr, TrKey::BtnDemarrer), "Démarrer");
        // Ecritures sans casse : texte identique au libelle tray.
        for lang in [Lang::Hi, Lang::Zh] {
            assert_eq!(tr(lang, TrKey::BtnArreterCta), tr(lang, TrKey::BtnArreter));
            assert_eq!(
                tr(lang, TrKey::BtnDemarrerCta),
                tr(lang, TrKey::BtnDemarrer)
            );
        }
    }

    #[test]
    fn aucune_traduction_vide() {
        for key in TrKey::ALL {
            for lang in Lang::TOUTES {
                assert!(!tr(*lang, *key).is_empty(), "cle {key:?} vide en {lang:?}");
            }
        }
    }

    #[test]
    fn round_trip_serde_lang() {
        let json = serde_json::to_string(&Lang::En).unwrap();
        let back: Lang = serde_json::from_str(&json).unwrap();
        assert_eq!(back, Lang::En);
    }

    #[test]
    fn traductions_non_vides_et_distinctes_du_francais() {
        for lang in Lang::TOUTES {
            if *lang == Lang::Fr {
                continue;
            }
            let mut distinctes = 0usize;
            for key in TrKey::ALL {
                let valeur = tr(*lang, *key);
                assert!(!valeur.is_empty(), "cle {key:?} vide en {lang:?}");
                if valeur != tr(Lang::Fr, *key) {
                    distinctes += 1;
                }
            }
            assert!(
                distinctes >= 100,
                "{lang:?} : seulement {distinctes} cles distinctes du francais sur {} (seuil 100)",
                TrKey::ALL.len()
            );
        }
    }

    #[test]
    fn lang_from_langid_reconnait_hindi() {
        // 0x39 = primaire hindi seul ; 0x0439 = hi-IN (primaire 0x39).
        assert_eq!(lang_from_langid(0x39), Lang::Hi);
        assert_eq!(lang_from_langid(0x0439), Lang::Hi);
    }

    #[test]
    fn traductions_hindi_contiennent_devanagari() {
        // Plage Unicode du devanagari : U+0900 a U+097F.
        let est_devanagari = |c: char| ('\u{0900}'..='\u{097F}').contains(&c);
        // Exemptions : abreviations d'unites et de types de media, gardees en
        // latin comme dans les autres langues. Ctrl/Alt/Win aussi (pastilles).
        let exemptions = [
            TrKey::ModCtrl,
            TrKey::ModAlt,
            TrKey::ModWin,
            TrKey::LabelPlus10m,
            TrKey::LabelPlus1m,
            TrKey::LabelMoins1m,
            TrKey::LabelMoins10m,
            TrKey::LabelVid,
            TrKey::LabelImg,
            // Libelle du bouton regie : "STOP" identique dans les six langues.
            TrKey::LabelNoir,
        ];
        for key in TrKey::ALL {
            if exemptions.contains(key) {
                continue;
            }
            let valeur = tr(Lang::Hi, *key);
            assert!(
                valeur.chars().any(est_devanagari),
                "cle {key:?} ne contient aucun caractere devanagari : {valeur:?}"
            );
        }
    }

    #[test]
    fn lang_from_langid_reconnait_chinois() {
        // 0x04 = primaire chinois seul ; 0x0804 = zh-CN (primaire 0x04).
        assert_eq!(lang_from_langid(0x04), Lang::Zh);
        assert_eq!(lang_from_langid(0x0804), Lang::Zh);
    }

    #[test]
    fn traductions_chinois_contiennent_sinogrammes() {
        // Plage Unicode des sinogrammes CJK unifies : U+4E00 a U+9FFF.
        let est_sinogramme = |c: char| ('\u{4E00}'..='\u{9FFF}').contains(&c);
        // Exemptions : abreviations d'unites et de types de media, gardees en
        // latin comme dans les autres langues. Ctrl/Alt/Maj/Win aussi.
        let exemptions = [
            TrKey::ModCtrl,
            TrKey::ModAlt,
            TrKey::ModMaj,
            TrKey::ModWin,
            TrKey::LabelPlus10m,
            TrKey::LabelPlus1m,
            TrKey::LabelMoins1m,
            TrKey::LabelMoins10m,
            TrKey::LabelVid,
            TrKey::LabelImg,
            // Libelle du bouton regie : "STOP" identique dans les six langues.
            TrKey::LabelNoir,
        ];
        for key in TrKey::ALL {
            if exemptions.contains(key) {
                continue;
            }
            let valeur = tr(Lang::Zh, *key);
            assert!(
                valeur.chars().any(est_sinogramme),
                "cle {key:?} ne contient aucun sinogramme : {valeur:?}"
            );
        }
    }

    #[test]
    fn fragments_ne_collent_pas_au_texte_voisin() {
        // Les cles composees au point d'appel portent un espace de bord en
        // francais. La traduction ne doit pas coller une lettre au fragment
        // voisin, mais elle n'a pas a reprendre l'espace tel quel : l'anglais
        // ecrit ": +1 min" la ou le francais ecrit " : +1 min" (l'espace avant
        // les deux-points est une convention typographique francaise). D'ou le
        // critere : espace OU ponctuation, pas egalite stricte. Le chinois
        // n'utilise pas d'espace et ponctue en pleine largeur (par ex. "："),
        // hors du sous-ensemble ASCII : le critere couvre donc aussi la
        // ponctuation pleine largeur CJK (plage Unicode U+3000-U+303F et
        // U+FF00-U+FFEF).
        let ponctuation_cjk_pleine_largeur = |c: char| {
            ('\u{3000}'..='\u{303F}').contains(&c) || ('\u{FF00}'..='\u{FFEF}').contains(&c)
        };
        let separe = |c: char| {
            c.is_whitespace() || c.is_ascii_punctuation() || ponctuation_cjk_pleine_largeur(c)
        };
        for key in TrKey::ALL {
            let fr_val = tr(Lang::Fr, *key);
            let fr_debut = fr_val.starts_with(' ');
            let fr_fin = fr_val.ends_with(' ');
            for lang in Lang::TOUTES {
                let val = tr(*lang, *key);
                if fr_debut {
                    assert!(
                        val.starts_with(separe),
                        "{key:?} en {lang:?} collerait au texte precedent : {val:?}"
                    );
                }
                if fr_fin {
                    assert!(
                        val.ends_with(separe),
                        "{key:?} en {lang:?} collerait au texte suivant : {val:?}"
                    );
                }
            }
        }
    }
}
