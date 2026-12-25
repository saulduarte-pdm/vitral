//! Panneau du bas de l'interface (`App::ui_panneau_bas`).
//!
//! Compact : console de régie. Étendu : pied (transport + puits + intervalle + reset + quitter) ;
//! la table d'historique vit dans le panneau central.

mod amorce_ui;
mod compact;
mod compact_ligne;
mod etendu;
mod etendu_historique;
mod intervalle;
#[allow(dead_code)]
mod pied;
#[allow(dead_code)]
mod prolonger;
mod puits;
mod revue;

// Logique partagee avec l'interface Moderne : memes regles, autre dessin.
pub(crate) use amorce_ui::lignes_amorce;
pub(crate) use compact::{libelle_profil_courant, zaps_transport_actifs};
pub(crate) use etendu_historique::{composer_lignes, EntreeHistorique};
pub(crate) use intervalle::{bump_interval, poser_valeur};
pub(crate) use prolonger::{appliquer_verrou_stop, etats_ligne_ecran, EtatsLigneEcran};
pub(crate) use revue::poser as poser_revue;

use crate::app_interface::NiveauStatut;
use crate::ds::{ligne_statut, ligne_statut_action, palette_ui, AMBER, SPACING_XS};
use crate::i18n::{tr, TrKey};
use crate::App;

impl App {
    /// Affiche le panneau du bas. Capture la hauteur dans `self.interface.bottom_used_h`.
    pub(crate) fn ui_panneau_bas(&mut self, ctx: &egui::Context) {
        self.ensure_stitch_textures(ctx);
        // Ecrans reellement actifs (connectes ET non exclus) parmi les
        // monitor_count comptes par le shell : lu UNE FOIS ici, avant les
        // sections qui en dependent (revue, carte Prolonger, puits d'ecrans),
        // pour eviter un appel COM par ligne. Le calcul lui-meme est mis en
        // cache et rafraichi au plus une fois par demi-seconde (voir
        // App::rafraichir_ecrans_actifs) : la topologie d'affichage ne bouge
        // qu'au branchement d'un ecran.
        self.rafraichir_ecrans_actifs();
        let ecrans_actifs: Vec<usize> = self.media.ecrans_actifs.clone();
        let mut panneau = egui::TopBottomPanel::bottom("panneau_bas");
        panneau = panneau.frame(
            egui::Frame::none()
                .fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(12.0, 10.0)),
        );
        panneau.show(ctx, |ui| {
            if self.config.compact {
                compact::poser(self, ui, ctx, &ecrans_actifs);
            } else {
                etendu::poser_pied(self, ui, ctx, &ecrans_actifs);
            }
            self.interface.bottom_used_h = ui.min_rect().height();
        });
    }

    /// Table d'historique + statut de la vue étendue (panneau central).
    pub(crate) fn ui_panneau_etendu_central(&mut self, ctx: &egui::Context) {
        etendu::poser_central(self, ctx);
    }
}

/// Ligne de message vivante de la vue **étendue**, posée juste sous la bande
/// statut (P0-1). La vue compacte n'appelle plus cette fonction : l'overlay
/// vit dans `bande_statut` (D5 : pas de CTA Recommencer en compact).
///
/// Lit `interface.status`. Rien n'est dessiné tant qu'aucun message n'est
/// vivant : l'étendu garde exactement sa hauteur d'avant.
///
/// Réveille la boucle egui à l'expiration : elle dort sinon jusqu'au prochain
/// tick de rotation, et le message resterait affiché bien au-delà de son TTL.
///
/// Cas particulier P0-5 : quand `interface.cycle_epuise` est vrai, Info et
/// Avertissement restent cachés ; une Erreur TTL perce jusqu'à expiration,
/// puis le message d'épuisement (ambre, sans TTL) reprend, avec le bouton
/// de relance (étendu seulement).
pub(in crate::ui_bas) fn ligne_message(app: &mut App, ui: &mut egui::Ui) {
    let maintenant = std::time::Instant::now();
    let visible = app.interface.status.visible_a(maintenant);
    if afficher_statut_vivant(app.interface.cycle_epuise, visible.map(|(_, n)| n)) {
        let Some((texte, niveau)) = visible else {
            return;
        };
        let pal = palette_ui(ui);
        let (temoin_couleur_msg, encre) = match niveau {
            NiveauStatut::Info => (crate::ds::encre_faible(ui), crate::ds::encre_faible(ui)),
            NiveauStatut::Avertissement => (pal.lisible(AMBER), ui.visuals().text_color()),
            NiveauStatut::Erreur => (pal.oxide_label(), ui.visuals().text_color()),
        };
        ui.add_space(SPACING_XS);
        ligne_statut(
            ui,
            texte,
            temoin_couleur_msg,
            encre,
            tr(app.interface.lang, TrKey::StatusLigne),
        );
        if let Some(reste) = app.interface.status.reste_a(maintenant) {
            ui.ctx().request_repaint_after(reste);
        }
        return;
    }

    if !app.interface.cycle_epuise {
        return;
    }

    let texte = tr(app.interface.lang, TrKey::StatutToutesVues).to_owned();
    let nom_accessible = tr(app.interface.lang, TrKey::StatusLigne).to_owned();
    ui.add_space(SPACING_XS);
    let libelle_bouton = tr(app.interface.lang, TrKey::BtnRecommencerCycleInline).to_owned();
    let ambre = palette_ui(ui).lisible(AMBER);
    let relance = ligne_statut_action(
        ui,
        &texte,
        ambre,
        ui.visuals().text_color(),
        &nom_accessible,
        &libelle_bouton,
    );
    if relance {
        app.action_reset_cycle();
    }
}

/// Ce que la bande statut compacte doit peindre, hors pastille rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContenuBandeCompacte<'a> {
    Idle,
    Overlay {
        texte: &'a str,
        niveau: NiveauStatut,
    },
}

/// Décide Idle vs Overlay. `texte_epuisement` n'est lu que si `cycle_epuise`
/// et qu'aucune Erreur TTL ne perce. L'épuisement se mappe en
/// `NiveauStatut::Avertissement` (ambre, comme `ligne_message` aujourd'hui).
pub(crate) fn contenu_bande_compacte<'a>(
    cycle_epuise: bool,
    visible: Option<(&'a str, NiveauStatut)>,
    texte_epuisement: &'a str,
) -> ContenuBandeCompacte<'a> {
    if afficher_statut_vivant(cycle_epuise, visible.map(|(_, n)| n)) {
        let (texte, niveau) = visible.expect("afficher_statut_vivant exige un statut");
        return ContenuBandeCompacte::Overlay { texte, niveau };
    }
    if cycle_epuise {
        return ContenuBandeCompacte::Overlay {
            texte: texte_epuisement,
            niveau: NiveauStatut::Avertissement,
        };
    }
    ContenuBandeCompacte::Idle
}

/// Sous `cycle_epuise`, seule une Erreur TTL perce ; Info et Avertissement
/// restent caches. Hors epuisement, tout niveau encore vivant s'affiche.
fn afficher_statut_vivant(cycle_epuise: bool, niveau: Option<NiveauStatut>) -> bool {
    match niveau {
        Some(NiveauStatut::Erreur) => true,
        Some(_) => !cycle_epuise,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_interface::{NiveauStatut, Statut, STATUT_TTL_ERREUR};
    use std::time::Instant;

    const EPUISE: &str = "Toutes les images ont ete vues. Recommencer ?";

    #[test]
    fn bande_compacte_idle_sans_statut_ni_epuisement() {
        assert_eq!(
            contenu_bande_compacte(false, None, EPUISE),
            ContenuBandeCompacte::Idle
        );
    }

    #[test]
    fn bande_compacte_overlay_info_hors_epuisement() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Cycle reinitialise", NiveauStatut::Info, t0);
        assert_eq!(
            contenu_bande_compacte(false, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: "Cycle reinitialise",
                niveau: NiveauStatut::Info,
            }
        );
    }

    #[test]
    fn bande_compacte_overlay_avertissement_hors_epuisement() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("stock epuise", NiveauStatut::Avertissement, t0);
        assert_eq!(
            contenu_bande_compacte(false, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: "stock epuise",
                niveau: NiveauStatut::Avertissement,
            }
        );
    }

    #[test]
    fn bande_compacte_overlay_erreur_hors_epuisement() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("video.mp4 illisible", NiveauStatut::Erreur, t0);
        assert_eq!(
            contenu_bande_compacte(false, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: "video.mp4 illisible",
                niveau: NiveauStatut::Erreur,
            }
        );
    }

    #[test]
    fn bande_compacte_info_masquee_sous_cycle_epuise() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Cycle reinitialise", NiveauStatut::Info, t0);
        assert_eq!(
            contenu_bande_compacte(true, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: EPUISE,
                niveau: NiveauStatut::Avertissement,
            }
        );
    }

    #[test]
    fn bande_compacte_erreur_perce_cycle_epuise() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("mpv introuvable", NiveauStatut::Erreur, t0);
        assert_eq!(
            contenu_bande_compacte(true, s.visible_a(t0), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: "mpv introuvable",
                niveau: NiveauStatut::Erreur,
            }
        );
    }

    #[test]
    fn bande_compacte_epuisement_apres_ttl_erreur() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("mpv introuvable", NiveauStatut::Erreur, t0);
        let apres = t0 + STATUT_TTL_ERREUR;
        assert_eq!(
            contenu_bande_compacte(true, s.visible_a(apres), EPUISE),
            ContenuBandeCompacte::Overlay {
                texte: EPUISE,
                niveau: NiveauStatut::Avertissement,
            }
        );
    }

    #[test]
    fn une_erreur_est_visible_sous_cycle_epuise() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("mpv introuvable", NiveauStatut::Erreur, t0);
        let niveau = s.visible_a(t0).map(|(_, n)| n);
        assert!(afficher_statut_vivant(true, niveau));
    }

    #[test]
    fn une_info_reste_masquee_sous_cycle_epuise() {
        let t0 = Instant::now();
        let mut s = Statut::default();
        s.poser_a("Cycle reinitialise", NiveauStatut::Info, t0);
        let niveau = s.visible_a(t0).map(|(_, n)| n);
        assert!(!afficher_statut_vivant(true, niveau));
        assert!(afficher_statut_vivant(false, niveau));
    }
}
