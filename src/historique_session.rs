//! Journal de session illimite pour la table Historique (vue etendue).
//!
//! Memoire seule : jamais serialise dans `state.json`. Chaque pose reussie
//! produit une entree distincte (pas de deduplication). Index 0 = plus recent.

use std::path::PathBuf;

/// Une pose reussie pendant la session courante.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntreeHistoriqueSession {
    pub(crate) ecran: usize,
    pub(crate) path: PathBuf,
    /// Horodatage Unix de cette pose (meme convention que `PoseMeta::at`).
    pub(crate) at: i64,
}

/// Journal antichronologique de la session : non borne, non persiste.
#[derive(Default)]
pub(crate) struct HistoriqueSession {
    /// Index 0 : pose la plus recente.
    pub(crate) entrees: Vec<EntreeHistoriqueSession>,
}

impl HistoriqueSession {
    /// Insere une entree en tete. Ignore les chemins vides (ecran noir).
    pub(crate) fn pousser(&mut self, ecran: usize, path: PathBuf, at: i64) {
        if path.as_os_str().is_empty() {
            return;
        }
        self.entrees
            .insert(0, EntreeHistoriqueSession { ecran, path, at });
    }

    pub(crate) fn vider(&mut self) {
        self.entrees.clear();
    }
}

/// Hauteur du corps scrollable de la table Historique (vue etendue).
///
/// Du haut du scroll jusqu'au panneau bas, sans s'appuyer sur
/// `Ui::available_height()` (peu fiable dans le CentralPanel). `above_scroll_h`
/// est le chrome au-dessus du corps (statut + onglets + en-tête), mesuré à
/// l'écran : plus il est bas, plus la table s'étire.
pub(crate) fn hauteur_corps_table(
    work_h: f32,
    title_bar_h: f32,
    bordure: f32,
    bottom_used_h: f32,
    above_scroll_h: f32,
    ligne_h: f32,
) -> f32 {
    (work_h - title_bar_h + bordure - bottom_used_h - above_scroll_h).max(ligne_h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn insertion_5000_sans_troncature() {
        let mut session = HistoriqueSession::default();
        for i in 0..5000 {
            session.pousser(0, p(&format!("f{i}.jpg")), i64::from(i));
        }
        assert_eq!(session.entrees.len(), 5000);
    }

    #[test]
    fn ordre_antichronologique() {
        let mut session = HistoriqueSession::default();
        session.pousser(0, p("a.jpg"), 10);
        session.pousser(1, p("b.jpg"), 20);
        session.pousser(0, p("c.jpg"), 30);
        assert_eq!(session.entrees[0].path, p("c.jpg"));
        assert_eq!(session.entrees[0].at, 30);
        assert_eq!(session.entrees[1].path, p("b.jpg"));
        assert_eq!(session.entrees[2].path, p("a.jpg"));
    }

    #[test]
    fn meme_chemin_plusieurs_fois() {
        let mut session = HistoriqueSession::default();
        session.pousser(0, p("a.jpg"), 1);
        session.pousser(0, p("a.jpg"), 2);
        assert_eq!(session.entrees.len(), 2);
        assert_eq!(session.entrees[0].at, 2);
        assert_eq!(session.entrees[1].at, 1);
    }

    #[test]
    fn ecrans_differents() {
        let mut session = HistoriqueSession::default();
        session.pousser(0, p("a.jpg"), 1);
        session.pousser(1, p("b.jpg"), 2);
        assert_eq!(session.entrees[0].ecran, 1);
        assert_eq!(session.entrees[1].ecran, 0);
    }

    #[test]
    fn chemin_vide_ignore() {
        let mut session = HistoriqueSession::default();
        session.pousser(0, PathBuf::new(), 1);
        assert!(session.entrees.is_empty());
    }

    /// Garde-fou C (Grok) : blacken COM pose un chemin vide — pas d'entree session.
    #[test]
    fn blacken_n_ajoute_pas_au_journal() {
        let mut session = HistoriqueSession::default();
        const N: usize = 2;
        session.pousser(0, p("a.jpg"), 1);
        session.pousser(1, p("b.jpg"), 2);
        // Simule `blacken_*` : `noter_pose_session` / `pousser` ignorent le vide.
        session.pousser(0, PathBuf::new(), 3);
        assert_eq!(session.entrees.len(), N);
    }

    #[test]
    fn vidage() {
        let mut session = HistoriqueSession::default();
        session.pousser(0, p("a.jpg"), 1);
        session.vider();
        assert!(session.entrees.is_empty());
    }

    #[test]
    fn vider_ne_touche_pas_state_json() {
        let mut session = HistoriqueSession::default();
        session.pousser(0, p("a.jpg"), 1);
        session.vider();
        let state = crate::state::State::default();
        let json = serde_json::to_string(&state).unwrap();
        assert!(!json.contains("historique_session"));
        assert!(session.entrees.is_empty());
    }

    #[test]
    fn hauteur_corps_table_remplit_jusqu_au_panneau_bas() {
        let h = 28.0;
        let work = 1000.0;
        let title = 32.0;
        let bordure = 8.0;
        let bottom = 180.0;
        // 11 lignes (~308 px) : le scroll occupe tout l'espace restant, pas 308.
        assert_eq!(
            hauteur_corps_table(work, title, bordure, bottom, 120.0, h),
            676.0
        );
        assert_eq!(
            hauteur_corps_table(work, title, bordure, bottom, 900.0, h),
            h
        );
    }

    #[test]
    fn retrait_bande_dossiers_rend_la_hauteur_au_corps() {
        // Lot 4 : la liste dossiers (160 px + écart) quitte le CentralPanel.
        // `above_scroll` baisse d'autant ; le corps de table grandit d'autant.
        let h = 28.0;
        let work = 1000.0;
        let title = 32.0;
        let bordure = 8.0;
        let bottom = 180.0;
        let avec = 120.0 + 160.0 + 8.0;
        let sans = 120.0;
        let h_avec = hauteur_corps_table(work, title, bordure, bottom, avec, h);
        let h_sans = hauteur_corps_table(work, title, bordure, bottom, sans, h);
        assert_eq!(h_sans - h_avec, avec - sans);
        assert!(h_sans > h_avec);
    }

    #[test]
    fn session_absente_de_state_json() {
        let state = crate::state::State::default();
        let json = serde_json::to_string(&state).unwrap();
        assert!(!json.contains("HistoriqueSession"));
        assert!(!json.contains("historique_session"));
    }
}
