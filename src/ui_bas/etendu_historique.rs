//! Composition des lignes d'historique étendu et piste d'onglets.
//! Extraite de `etendu.rs` pour le plafond de 800 lignes de production.
//! Ne pas toucher `CleHistorique` : hors favoris reste dans `historique`.

use std::path::{Path, PathBuf};

use crate::app_interface::FiltreEtendu;
use crate::ds::*;
use crate::historique::historique_session::HistoriqueSession;
use crate::i18n::{tr, TrKey};
use crate::scanner;
use crate::App;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntreeHistorique {
    pub ecran: Option<usize>,
    pub path: PathBuf,
    /// Horodatage de cette pose de session (`None` pour Favoris/Bannis hors journal).
    pub at: Option<i64>,
}

pub(crate) fn composer_lignes(
    filtre: FiltreEtendu,
    session: &HistoriqueSession,
    lot_courant: &[PathBuf],
    favoris: &[PathBuf],
    bannis: &[PathBuf],
    est_video: impl Fn(&Path) -> bool,
) -> Vec<EntreeHistorique> {
    match filtre {
        FiltreEtendu::Tout => lignes_session(session),
        FiltreEtendu::Vid => lignes_session(session)
            .into_iter()
            .filter(|e| est_video(&e.path))
            .collect(),
        FiltreEtendu::Img => lignes_session(session)
            .into_iter()
            .filter(|e| !est_video(&e.path))
            .collect(),
        FiltreEtendu::Favoris => favoris
            .iter()
            .rev()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| EntreeHistorique {
                ecran: ecran_de(p, session, lot_courant),
                path: p.clone(),
                at: None,
            })
            .collect(),
        FiltreEtendu::Bannis => bannis
            .iter()
            .rev()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| EntreeHistorique {
                ecran: ecran_de(p, session, lot_courant),
                path: p.clone(),
                at: None,
            })
            .collect(),
        // Le JOURNAL ne liste pas des fichiers : ses lignes sont composees et
        // dessinees a part (voir `table_journal`).
        FiltreEtendu::Journal => Vec::new(),
    }
}

fn lignes_session(session: &HistoriqueSession) -> Vec<EntreeHistorique> {
    session
        .entrees
        .iter()
        .map(|e| EntreeHistorique {
            ecran: Some(e.ecran),
            path: e.path.clone(),
            at: Some(e.at),
        })
        .collect()
}

fn ecran_de(path: &Path, session: &HistoriqueSession, lot_courant: &[PathBuf]) -> Option<usize> {
    lot_courant.iter().position(|p| p == path).or_else(|| {
        session
            .entrees
            .iter()
            .find(|e| e.path == path)
            .map(|e| e.ecran)
    })
}

pub(in crate::ui_bas) fn bande_onglets(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let journal_actif = app.interface.filtre_etendu == FiltreEtendu::Journal;
    let tout_actif = app.interface.filtre_etendu == FiltreEtendu::Tout;
    if !tout_actif {
        app.interface.confirm_effacer_session = false;
    }
    let n = if journal_actif {
        app.interface.status.journal().len()
    } else {
        composer_lignes(
            app.interface.filtre_etendu,
            &app.historique_state.session,
            &app.media.current_batch,
            &app.state.favoris,
            &app.config.banned,
            scanner::is_video,
        )
        .len()
    };
    bande(ui, |ui| {
        ui.horizontal(|ui| {
            titre_historique(ui, tr(lang, TrKey::BtnHistorique));
            // Maquette : les filtres vivent dans UNE piste segmentee, l'onglet
            // actif etant un puits oxide_dim a encre saumon -- pas un
            // soulignement oxide sous un bouton transparent.
            piste_onglets(ui, app, lang);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // JOURNAL : « Effacer le journal » au bord droit.
                // TOUT : « Effacer l'historique » au même bord, exclusif.
                if journal_actif
                    && bouton_action(ui, tr(lang, TrKey::BtnEffacerJournal), false).clicked()
                {
                    app.interface.status.vider_journal();
                }
                if tout_actif {
                    if app.interface.confirm_effacer_session {
                        ui.label(
                            egui::RichText::new(tr(lang, TrKey::EffacerHistoriqueTitre)).strong(),
                        );
                        // Message trop long pour la bande : tooltip sur Confirmer.
                        if bouton_action(ui, tr(lang, TrKey::EffacerHistorique), true)
                            .on_hover_text(tr(lang, TrKey::EffacerHistoriqueMessage))
                            .clicked()
                        {
                            app.historique_state.session.vider();
                            app.interface.confirm_effacer_session = false;
                        }
                        if bouton_action(ui, tr(lang, TrKey::BtnAnnuler), false).clicked() {
                            app.interface.confirm_effacer_session = false;
                        }
                    } else if bouton_action(ui, tr(lang, TrKey::EffacerHistorique), false)
                        .on_hover_text(tr(lang, TrKey::EffacerHistoriqueMessage))
                        .clicked()
                    {
                        app.interface.confirm_effacer_session = true;
                    }
                }
                ui.label(
                    egui::RichText::new(libelle_compteur_entrees(n, tr(lang, TrKey::LabelEntrees)))
                        .size(FONT_MONO_SMALL)
                        .color(ui.visuals().weak_text_color())
                        .monospace(),
                );
            });
        });
    });
}

fn libelle_compteur_entrees(n: usize, entrees: &str) -> String {
    format!("{n} {entrees}")
}

/// Titre « HISTORIQUE » : même corps et même médiane que les puces TOUT / FAVORIS.
fn titre_historique(ui: &mut egui::Ui, texte: &str) {
    let h = SEEK_H + 4.0;
    let couleur = ui.visuals().weak_text_color();
    let font = egui::FontId::monospace(FONT_MONO_SMALL);
    let galley = ui.fonts(|f| f.layout_no_wrap(texte.to_owned(), font, couleur));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(galley.size().x + 4.0, h), egui::Sense::hover());
    let pos = egui::pos2(rect.left(), rect.center().y - FONT_MONO_SMALL * 0.5);
    ui.painter().galley(pos, galley, couleur);
}

/// Piste segmentee des filtres d'historique (maquette : cadre au fond puits,
/// marge interne 2 px, ecart 2 px entre options).
fn piste_onglets(ui: &mut egui::Ui, app: &mut App, lang: crate::i18n::Lang) {
    let filtres = [
        (FiltreEtendu::Tout, tr(lang, TrKey::FiltreTout)),
        (FiltreEtendu::Favoris, tr(lang, TrKey::FiltreFavoris)),
        (FiltreEtendu::Bannis, tr(lang, TrKey::FiltreBannis)),
        (FiltreEtendu::Vid, tr(lang, TrKey::FiltreVideos)),
        (FiltreEtendu::Img, tr(lang, TrKey::FiltreImages)),
        // P2-2 : le JOURNAL vient en derniere puce, apres les filtres de
        // type -- il ne filtre pas les memes objets que les cinq autres.
        (FiltreEtendu::Journal, tr(lang, TrKey::FiltreJournal)),
    ];
    egui::Frame::none()
        .fill(ui.visuals().extreme_bg_color)
        .stroke(egui::Stroke::new(1.0, palette_ui(ui).hairline))
        .rounding(egui::Rounding::same(RADIUS))
        .inner_margin(egui::Margin::same(2.0))
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                for (valeur, lib) in filtres {
                    let actif = app.interface.filtre_etendu == valeur;
                    if onglet(ui, actif, lib, valeur).clicked() {
                        app.interface.filtre_etendu = valeur;
                    }
                }
            });
        });
}

/// Encre HISTORIQUE : VID/IMG toujours sable/cyan ; les autres suivent l'actif.
fn encre_filtre(
    filtre: FiltreEtendu,
    actif: bool,
    oxide_label: egui::Color32,
    weak: egui::Color32,
) -> egui::Color32 {
    match filtre {
        FiltreEtendu::Vid => MEDIA_VID,
        FiltreEtendu::Img => MEDIA_IMG,
        _ if actif => oxide_label,
        _ => weak,
    }
}

/// Puits oxide_dim + filet oxide à la sélection ; mot VID/IMG toujours teinté.
fn onglet(ui: &mut egui::Ui, actif: bool, lib: &str, filtre: FiltreEtendu) -> egui::Response {
    let pal = palette_ui(ui);
    let encre = encre_filtre(
        filtre,
        actif,
        pal.oxide_label(),
        ui.visuals().weak_text_color(),
    );
    let txt = egui::RichText::new(lib)
        .size(FONT_MONO_SMALL)
        .monospace()
        .color(encre);
    let (fill, stroke) = if actif {
        (pal.oxide_dim, egui::Stroke::new(1.0, pal.oxide))
    } else {
        (egui::Color32::TRANSPARENT, egui::Stroke::NONE)
    };
    ui.add(
        egui::Button::new(txt)
            .fill(fill)
            .stroke(stroke)
            .min_size(egui::vec2(0.0, SEEK_H))
            .rounding(egui::Rounding::same(RADIUS)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ds::{MEDIA_IMG, MEDIA_VID, SEEK_H};
    use crate::historique::historique_session::HistoriqueSession;
    use std::path::{Path, PathBuf};

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    fn est_vid(path: &Path) -> bool {
        path.extension().is_some_and(|e| e == "mp4")
    }

    fn session_avec(paths: &[(&str, usize, i64)]) -> HistoriqueSession {
        let mut session = HistoriqueSession::default();
        for &(path, ecran, at) in paths {
            session.pousser(ecran, p(path), at);
        }
        session
    }

    fn doit_afficher_effacer_session(filtre: FiltreEtendu) -> bool {
        filtre == FiltreEtendu::Tout
    }

    #[test]
    fn compteur_entrees_sans_suffixe_session() {
        assert_eq!(libelle_compteur_entrees(1, "entrées"), "1 entrées");
        assert_eq!(libelle_compteur_entrees(779, "entrées"), "779 entrées");
        assert_eq!(libelle_compteur_entrees(12345, "entrées"), "12345 entrées");
        for n in [1_usize, 779, 12345] {
            let s = libelle_compteur_entrees(n, "entrées");
            assert!(!s.contains("session"), "{s}");
            assert!(!s.contains('·'), "{s}");
        }
    }

    #[test]
    fn effacer_session_seulement_sur_tout() {
        assert!(doit_afficher_effacer_session(FiltreEtendu::Tout));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Journal));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Favoris));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Bannis));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Vid));
        assert!(!doit_afficher_effacer_session(FiltreEtendu::Img));
    }

    #[test]
    fn tout_rend_le_journal_session_antichronologique() {
        let session = session_avec(&[("old.jpg", 0, 1), ("b.mp4", 1, 2), ("a.jpg", 0, 3)]);
        let lignes = composer_lignes(FiltreEtendu::Tout, &session, &[], &[], &[], est_vid);
        assert_eq!(
            lignes.iter().map(|e| e.path.clone()).collect::<Vec<_>>(),
            vec![p("a.jpg"), p("b.mp4"), p("old.jpg")]
        );
        assert_eq!(lignes[0].at, Some(3));
        assert_eq!(lignes[2].ecran, Some(0));
    }

    #[test]
    fn meme_chemin_apparait_plusieurs_fois() {
        let session = session_avec(&[("a.jpg", 0, 1), ("a.jpg", 0, 2)]);
        let lignes = composer_lignes(FiltreEtendu::Tout, &session, &[], &[], &[], est_vid);
        assert_eq!(lignes.len(), 2);
        assert_eq!(lignes[0].at, Some(2));
        assert_eq!(lignes[1].at, Some(1));
    }

    #[test]
    fn vid_ne_garde_que_les_videos() {
        let session = session_avec(&[("a.jpg", 0, 1), ("c.mp4", 0, 2)]);
        let lignes = composer_lignes(FiltreEtendu::Vid, &session, &[], &[], &[], est_vid);
        assert_eq!(lignes.len(), 1);
        assert_eq!(lignes[0].path, p("c.mp4"));
    }

    #[test]
    fn img_ne_garde_que_les_images() {
        let session = session_avec(&[("a.jpg", 0, 1), ("c.mp4", 0, 2)]);
        let lignes = composer_lignes(FiltreEtendu::Img, &session, &[], &[], &[], est_vid);
        assert_eq!(lignes.len(), 1);
        assert_eq!(lignes[0].path, p("a.jpg"));
    }

    #[test]
    fn favoris_et_bannis_viennent_des_listes_existantes() {
        let fav = vec![p("fav.jpg")];
        let ban = vec![p("ban.jpg")];
        let session = session_avec(&[("fav.jpg", 1, 1)]);
        let favs = composer_lignes(FiltreEtendu::Favoris, &session, &[], &fav, &ban, est_vid);
        let bans = composer_lignes(FiltreEtendu::Bannis, &session, &[], &fav, &ban, est_vid);
        assert_eq!(favs[0].path, p("fav.jpg"));
        assert_eq!(favs[0].ecran, Some(1));
        assert_eq!(bans[0].path, p("ban.jpg"));
    }

    #[test]
    fn favoris_et_bannis_dernier_ajoute_en_tete() {
        let fav = vec![p("old-fav.jpg"), p("new-fav.jpg")];
        let ban = vec![p("old-ban.jpg"), p("new-ban.jpg")];
        let favs = composer_lignes(
            FiltreEtendu::Favoris,
            &HistoriqueSession::default(),
            &[],
            &fav,
            &ban,
            est_vid,
        );
        let bans = composer_lignes(
            FiltreEtendu::Bannis,
            &HistoriqueSession::default(),
            &[],
            &fav,
            &ban,
            est_vid,
        );
        assert_eq!(
            favs.iter().map(|e| e.path.clone()).collect::<Vec<_>>(),
            vec![p("new-fav.jpg"), p("old-fav.jpg")]
        );
        assert_eq!(
            bans.iter().map(|e| e.path.clone()).collect::<Vec<_>>(),
            vec![p("new-ban.jpg"), p("old-ban.jpg")]
        );
    }

    #[test]
    fn titre_historique_meme_hauteur_que_la_piste() {
        // Piste : marge interne 2 px de part et d'autre des puces SEEK_H.
        assert_eq!(SEEK_H + 4.0, 24.0);
    }

    #[test]
    fn encre_filtre_vid_img_toujours_teintes_autres_suivent_actif() {
        let s = egui::Color32::from_rgb(1, 2, 3);
        let g = egui::Color32::from_rgb(4, 5, 6);
        assert_eq!(encre_filtre(FiltreEtendu::Vid, false, s, g), MEDIA_VID);
        assert_eq!(encre_filtre(FiltreEtendu::Vid, true, s, g), MEDIA_VID);
        assert_eq!(encre_filtre(FiltreEtendu::Img, true, s, g), MEDIA_IMG);
        assert_eq!(encre_filtre(FiltreEtendu::Tout, true, s, g), s);
        assert_eq!(encre_filtre(FiltreEtendu::Tout, false, s, g), g);
        assert_eq!(encre_filtre(FiltreEtendu::Favoris, true, s, g), s);
        assert_eq!(encre_filtre(FiltreEtendu::Bannis, false, s, g), g);
    }

    #[test]
    fn journal_rend_aucune_ligne_fichier() {
        let session = session_avec(&[("a.jpg", 0, 1)]);
        let lignes = composer_lignes(FiltreEtendu::Journal, &session, &[], &[], &[], est_vid);
        assert!(lignes.is_empty());
    }
}
