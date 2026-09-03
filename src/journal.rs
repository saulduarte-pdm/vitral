//! JOURNAL de session : lignes horodatees de la bande HISTORIQUE (P2-2).
//!
//! Memoire seule, jamais serialise dans `state.json` : le journal repart vide
//! a chaque lancement, comme l'historique de session (decision A1). Il est
//! alimente par un point unique -- `Statut::poser_a` -- de sorte que tout
//! message deja ecrit par le produit (scan, ban, corbeille, mpv, cycle
//! epuise, profils) y atterrit sans instrumenter chaque appelant.
//!
//! Index 0 = ligne la plus recente, comme `HistoriqueSession`.

/// Nombre de lignes conservees. Au-dela, les plus anciennes tombent : le
/// journal est une trace de session, pas un fichier de log (celui-ci vit
/// dans `diag`).
pub(crate) const JOURNAL_MAX: usize = 200;

/// Une ligne du journal : « HH:MM · evenement » une fois formatee.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LigneJournal {
    /// Horodatage Unix (meme convention que `PoseMeta::at`).
    pub(crate) at: i64,
    pub(crate) evenement: String,
}

/// Journal antichronologique de la session : borne, non persiste.
#[derive(Clone, Debug, Default)]
pub(crate) struct Journal {
    lignes: Vec<LigneJournal>,
}

impl Journal {
    /// Insere une ligne en tete. Ignore les evenements vides et les repetitions
    /// immediates : un meme message repose plusieurs fois de suite (relance de
    /// scan, erreur qui persiste) n'empile pas de doublons illisibles.
    pub(crate) fn ajouter_a(&mut self, evenement: &str, at: i64) {
        if evenement.is_empty() {
            return;
        }
        if self
            .lignes
            .first()
            .is_some_and(|l| l.evenement == evenement)
        {
            return;
        }
        self.lignes.insert(
            0,
            LigneJournal {
                at,
                evenement: evenement.to_owned(),
            },
        );
        self.lignes.truncate(JOURNAL_MAX);
    }

    /// Variante horloge : `ajouter_a` avec l'heure courante.
    pub(crate) fn ajouter(&mut self, evenement: &str) {
        self.ajouter_a(evenement, crate::historique::maintenant_unix());
    }

    pub(crate) fn lignes(&self) -> &[LigneJournal] {
        &self.lignes
    }

    pub(crate) fn vider(&mut self) {
        self.lignes.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_ligne_la_plus_recente_est_en_tete() {
        let mut j = Journal::default();
        j.ajouter_a("Analyse des dossiers...", 100);
        j.ajouter_a("Analyse terminee", 200);
        assert_eq!(j.lignes().len(), 2);
        assert_eq!(j.lignes()[0].evenement, "Analyse terminee");
        assert_eq!(j.lignes()[0].at, 200);
        assert_eq!(j.lignes()[1].evenement, "Analyse des dossiers...");
    }

    #[test]
    fn repetition_immediate_ignoree_mais_pas_une_reprise_plus_tard() {
        let mut j = Journal::default();
        j.ajouter_a("Fond banni : photo.jpg", 10);
        j.ajouter_a("Fond banni : photo.jpg", 11);
        assert_eq!(j.lignes().len(), 1);
        j.ajouter_a("Analyse terminee", 12);
        j.ajouter_a("Fond banni : photo.jpg", 13);
        assert_eq!(j.lignes().len(), 3);
    }

    #[test]
    fn evenement_vide_ignore() {
        let mut j = Journal::default();
        j.ajouter_a("", 1);
        assert!(j.lignes().is_empty());
    }

    #[test]
    fn le_journal_est_borne_et_garde_les_plus_recentes() {
        let mut j = Journal::default();
        for i in 0..(JOURNAL_MAX as i64 + 20) {
            j.ajouter_a(&format!("evenement {i}"), i);
        }
        assert_eq!(j.lignes().len(), JOURNAL_MAX);
        assert_eq!(
            j.lignes()[0].evenement,
            format!("evenement {}", JOURNAL_MAX + 19)
        );
    }

    #[test]
    fn vider_rend_le_journal_vide() {
        let mut j = Journal::default();
        j.ajouter_a("Analyse terminee", 1);
        j.vider();
        assert!(j.lignes().is_empty());
    }
}
