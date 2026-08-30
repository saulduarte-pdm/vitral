//! Bande LANGUE de la page Parametres.
//!
//! Une seule rangee : un selecteur texte des six langues de l'interface. Le
//! choix s'applique immediatement (repeint de l'interface, retexte du menu
//! tray a la frame suivante via `app_update::tray::sync_langue`) et est
//! persiste dans `config.language` : plus besoin d'editer le JSON a la main.
//!
//! Selecteur TEXTE, pas drapeaux : le popup drapeaux historique
//! (`App::ui_selecteur_langue`) n'est pas rebranche ici.

use crate::ds::*;
use crate::i18n::{tr, Lang, TrKey};
use crate::App;

/// Largeur du selecteur : tient le plus long libelle (« PT · Português »)
/// sans s'etirer sur toute la largeur de la bande.
const LANGUE_COMBO_W: f32 = 170.0;

/// Libelle d'une langue dans le selecteur : code puis endonyme.
///
/// Les six endonymes sont rendus dans leur propre ecriture : `app_update::fontes`
/// charge les six fontes tant que cet onglet est affiche. Le code reste devant
/// comme repli lisible sur une machine ou la fonte de l'ecriture manque
/// (`C:\Windows\Fonts\Nirmala.ttc` ou `msyh.ttc` absents) : sans lui, ces deux
/// lignes du menu seraient vides et l'utilisateur ne pourrait plus revenir.
pub(in crate::ui_parametres) fn libelle(lang: Lang) -> String {
    format!("{} · {}", lang.code(), lang.nom_natif())
}

/// Pose la bande et rend la langue demandee sur cette frame, ou `None`.
/// Aucun effet n'est applique dans la closure de rendu : `App` y est deja
/// emprunte pour la lecture (meme motif que la bande THEME).
pub(in crate::ui_parametres) fn poser(app: &App, ui: &mut egui::Ui) -> Option<Lang> {
    let courante = app.interface.lang;
    let choix_possibles: Vec<(Lang, String)> = Lang::TOUTES
        .iter()
        .copied()
        .map(|l| (l, libelle(l)))
        .collect();
    let mut choix = None;

    bande_section(ui, tr(courante, TrKey::TitreBandeLangue), |ui| {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("langue_ui_combo")
                .width(LANGUE_COMBO_W)
                .selected_text(libelle(courante))
                .show_ui(ui, |ui| {
                    for (l, texte) in &choix_possibles {
                        let selectionne = *l == courante;
                        if ui.selectable_label(selectionne, texte.as_str()).clicked()
                            && !selectionne
                        {
                            choix = Some(*l);
                        }
                    }
                });
        });
    });
    choix
}

/// Applique la langue choisie. Separe du rendu : `App` y est emprunte en
/// mutable, ce que la closure de rendu ne permet pas.
pub(in crate::ui_parametres) fn appliquer(app: &mut App, choix: Option<Lang>) {
    let Some(nouvelle) = choix else { return };
    if nouvelle == app.interface.lang {
        return;
    }
    app.interface.lang = nouvelle;
    app.config.language = Some(nouvelle);
    app.persist();
    // Aucune installation de fonte ici : tant que cet onglet est affiche, les
    // six ecritures sont deja chargees (`app_update::fontes`), et c'est cette
    // etape de cycle qui rendra la seule ecriture de la nouvelle langue en
    // quittant la page. Reinstaller ici liberait les cinq autres et rendrait
    // le selecteur illisible sous les yeux de l'utilisateur.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_langue_a_un_libelle_lisible_et_unique() {
        let libelles: Vec<String> = Lang::TOUTES.iter().copied().map(libelle).collect();
        for (i, a) in libelles.iter().enumerate() {
            assert!(!a.trim().is_empty(), "langue {i}");
            assert_eq!(
                libelles.iter().filter(|b| *b == a).count(),
                1,
                "{a} en double"
            );
        }
    }

    #[test]
    fn le_libelle_commence_par_le_code_toujours_rendu() {
        // Repli lisible quand la fonte de l'ecriture n'est pas chargee.
        assert!(libelle(Lang::Hi).starts_with("HI"));
        assert!(libelle(Lang::Zh).starts_with("ZH"));
        assert!(libelle(Lang::Fr).ends_with("Français"));
    }

    #[test]
    fn le_titre_de_bande_est_traduit_partout() {
        for lang in Lang::TOUTES.iter().copied() {
            assert!(!tr(lang, TrKey::TitreBandeLangue).trim().is_empty());
        }
    }
}
