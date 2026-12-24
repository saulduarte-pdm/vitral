//! Liste de choix d'un ecran. Elle prend la place des voies : choisir ne
//! pose rien, Echap ou « Annuler » revient sans rien changer.

use crate::app_media::SourceChoix;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

use super::voie::etiquette_type;

/// Titre, aide, sources et marges de la liste, hors lignes.
const ENTETE_H: f32 = IN_H + IN_H_TEXTE + IN_H + 3.0 * IN_GAP + 2.0 * IN_GAP;
const HEURE_W: f32 = 44.0;

pub(super) fn poser(app: &mut App, ui: &mut egui::Ui, place: f32) {
    // `capturing` et la saisie de l'intervalle consomment Echap avant nous.
    let echap = app.interface.capturing.is_none()
        && !app.interface.saisie_intervalle
        && ui.input(|i| i.key_pressed(egui::Key::Escape));
    if echap {
        app.media.voies.ouvert = None;
        return;
    }
    let Some(ouvert) = app.media.voies.ouvert.as_ref() else {
        return;
    };
    let (ecran, source) = (ouvert.ecran, ouvert.source);
    let lignes = ouvert.lignes.clone();
    let vue = app.vue_voie(ecran);
    let affiche = (!vue.verdict.is_some_and(|v| v.est_echec())).then_some(vue.fichier);
    let lang = app.interface.lang;
    let ins = Instrument::de(ui);
    let numero = format!("M{}", ecran + 1);

    panneau(ui, IN_GAP, |ui| {
        ui.spacing_mut().item_spacing.y = IN_GAP;
        rangee(ui, IN_H, |ui| {
            a_droite(ui, |ui| {
                if Touche::texte(tr(lang, TrKey::BtnAnnuler))
                    .fond(Fond::Discret)
                    .poser(ui)
                    .clicked()
                {
                    app.media.voies.ouvert = None;
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let titre = format!("{}{numero}", tr(lang, TrKey::PrefixeChoisirPour));
                    texte_borne(ui, &titre, IN_F_TITRE, ins.encre);
                });
            });
        });
        rangee(ui, IN_H_TEXTE, |ui| {
            texte_borne(ui, tr(lang, TrKey::AideChoisir), IN_F_PETIT, ins.encre_2);
        });
        rangee(ui, IN_H, |ui| {
            a_droite(ui, |ui| {
                if Touche::texte(tr(lang, TrKey::BtnParcourir))
                    .haute(IN_H)
                    .poser(ui)
                    .clicked()
                {
                    app.parcourir_choix();
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let historique = format!("{}{numero}", tr(lang, TrKey::PrefixeHistoriqueDe));
                    let sources = [SourceChoix::Historique, SourceChoix::Favoris];
                    let libelles = [historique.as_str(), tr(lang, TrKey::ProfilFavoris)];
                    let actuel = sources.iter().position(|s| *s == source).unwrap_or(0);
                    if let Some(i) = segments(ui, &libelles, actuel) {
                        app.changer_source_choix(sources[i]);
                    }
                });
            });
        });
        if lignes.is_empty() {
            rangee(ui, IN_H_TABLE, |ui| {
                texte_borne(ui, tr(lang, TrKey::ListeChoixVide), IN_F_PETIT, ins.encre_2);
            });
            return;
        }
        let max = (place - ENTETE_H).max(2.0 * IN_H_TABLE);
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .id_salt(("moderne_choix", ecran, source == SourceChoix::Favoris))
            .max_height(max)
            .min_scrolled_height(max.min(8.0 * IN_H_TABLE))
            .auto_shrink([false, true])
            .show_rows(ui, IN_H_TABLE, lignes.len(), |ui, visibles| {
                for ligne in &lignes[visibles] {
                    let courant = affiche.as_deref() == Some(ligne.chemin.as_path());
                    let nom = ligne
                        .chemin
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let clic = ligne_choix(ui, !courant, &nom, |ui| {
                        let heure = ligne
                            .at
                            .map_or_else(|| "—".into(), crate::historique::format_heure);
                        ui.scope(|ui| {
                            ui.set_width(HEURE_W);
                            donnee(ui, &heure, IN_F_PETIT, ins.encre_2);
                        });
                        a_droite(ui, |ui| {
                            etiquette_type(ui, lang, &ligne.chemin);
                            if courant {
                                texte(ui, tr(lang, TrKey::MentionAffiche), IN_F_PETIT, ins.encre_2);
                            }
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    let encre = if courant { ins.encre_2 } else { ins.encre };
                                    nom_fichier(ui, &ligne.chemin, encre);
                                },
                            );
                        });
                    });
                    if clic.clicked() {
                        app.choisir(ligne.chemin.clone());
                    }
                }
            });
    });
}
