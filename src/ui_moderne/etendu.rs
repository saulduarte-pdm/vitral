//! Vue etendue Moderne, dans l'ordre de Legacy : historique de session au
//! centre, puis transport, voies et pied. Memes lignes et memes actions que la table Legacy.

use crate::app_interface::FiltreEtendu;
use crate::app_media::EffetBan;
use crate::ds::*;
use crate::historique;
use crate::i18n::{tr, Lang, TrKey};
use crate::scanner;
use crate::ui_bas::{composer_lignes, EntreeHistorique};
use crate::{shellops, App, ReviewKind};

use super::voie::{bouton_ban, bouton_corbeille, bouton_favori, etiquette_type};
use super::{cadre_fenetre, etat_vide, pied, statut, transport, zone_voies};

const FILTRES: [(FiltreEtendu, TrKey); 6] = [
    (FiltreEtendu::Tout, TrKey::FiltreTout),
    (FiltreEtendu::Favoris, TrKey::FiltreFavoris),
    (FiltreEtendu::Bannis, TrKey::FiltreBannis),
    (FiltreEtendu::Vid, TrKey::FiltreVideos),
    (FiltreEtendu::Img, TrKey::FiltreImages),
    (FiltreEtendu::Journal, TrKey::FiltreJournal),
];

/// Part de largeur des colonnes : heure, ecran, fichier, type, vue, actions.
const PARTS: [f32; 6] = [0.09, 0.08, 0.35, 0.09, 0.12, 0.27];
/// Part de la hauteur laissee aux voies avant qu'elles defilent.
const PART_VOIES: f32 = 0.45;

pub(super) fn poser(app: &mut App, ctx: &egui::Context, ecrans: &[usize]) {
    let vide = app.config.folders.is_empty();
    let place = ctx.screen_rect().height() * PART_VOIES;
    let cadre = cadre_fenetre(ctx);
    let bas = cadre.inner_margin(egui::Margin {
        top: 0.0,
        ..egui::Margin::same(IN_MARGE)
    });
    let haut = cadre.inner_margin(egui::Margin {
        bottom: IN_GAP,
        ..egui::Margin::same(IN_MARGE)
    });
    egui::TopBottomPanel::bottom("moderne_bas")
        .frame(bas)
        .show_separator_line(false)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(IN_GAP, IN_GAP);
            if !vide {
                transport(app, ui);
                zone_voies(app, ui, ecrans, place);
            }
            pied(app, ui);
            app.interface.bottom_used_h = ui.min_rect().height();
        });
    egui::CentralPanel::default().frame(haut).show(ctx, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(IN_GAP, IN_GAP);
        statut(app, ui);
        if vide {
            etat_vide(app, ui);
            return;
        }
        filtres(app, ui);
        panneau(ui, 0.0, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if app.interface.filtre_etendu == FiltreEtendu::Journal {
                journal(app, ui);
            } else {
                table(app, ui);
            }
        });
    });
}

fn filtres(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let ins = Instrument::de(ui);
    let filtre = app.interface.filtre_etendu;
    if filtre != FiltreEtendu::Tout {
        app.interface.confirm_effacer_session = false;
    }
    rangee(ui, IN_H, |ui| {
        a_droite(ui, |ui| {
            let effacer = |ui: &mut egui::Ui, cle| {
                Touche::texte(tr(lang, cle))
                    .fond(Fond::Discret)
                    .encre(ins.danger)
                    .poser(ui)
            };
            let confirmer = app.interface.confirm_effacer_session;
            if filtre == FiltreEtendu::Journal {
                if effacer(ui, TrKey::BtnEffacerJournal).clicked() {
                    app.interface.status.vider_journal();
                }
            } else if filtre == FiltreEtendu::Tout && !confirmer {
                app.interface.confirm_effacer_session =
                    effacer(ui, TrKey::EffacerHistorique).clicked();
            } else if filtre == FiltreEtendu::Tout {
                let efface = effacer(ui, TrKey::EffacerHistoriqueTitre)
                    .on_hover_text(tr(lang, TrKey::EffacerHistoriqueMessage))
                    .clicked();
                let annule = Touche::texte(tr(lang, TrKey::BtnAnnuler))
                    .poser(ui)
                    .clicked();
                if efface {
                    app.historique_state.session.vider();
                }
                app.interface.confirm_effacer_session = !(efface || annule);
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let libelles = FILTRES.map(|(_, cle)| tr(lang, cle));
                let actuel = FILTRES.iter().position(|(f, _)| *f == filtre).unwrap_or(0);
                if let Some(i) = segments(ui, &libelles, actuel) {
                    app.interface.filtre_etendu = FILTRES[i].0;
                }
            });
        });
    });
}

/// Bords gauches et largeurs des six colonnes dans `w`.
fn colonnes(w: f32) -> [(f32, f32); 6] {
    let mut x = 0.0;
    PARTS.map(|part| {
        let colonne = (x, w * part);
        x += w * part;
        colonne
    })
}

fn cellule(ui: &mut egui::Ui, rect: egui::Rect, col: (f32, f32), add: impl FnOnce(&mut egui::Ui)) {
    let zone = egui::Rect::from_min_size(
        egui::pos2(rect.left() + col.0, rect.top()),
        egui::vec2((col.1 - IN_GAP).max(0.0), rect.height()),
    );
    let mut cellule = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(zone)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    cellule.spacing_mut().item_spacing.x = IN_GAP_XS;
    add(&mut cellule);
}

fn ligne(ui: &mut egui::Ui, h: f32) -> egui::Rect {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::hover());
    let ins = Instrument::de(ui);
    if resp.hovered() && h == IN_H_TABLE {
        ui.painter()
            .rect_filled(rect.expand2(egui::vec2(IN_MARGE, 0.0)), 0.0, ins.releve);
    }
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        egui::Stroke::new(1.0, ins.filet),
    );
    rect
}

fn table(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let ins = Instrument::de(ui);
    let entete = ligne(ui, IN_H_S);
    let titres = [
        TrKey::ColHeure,
        TrKey::ColEcr,
        TrKey::ColFichier,
        TrKey::ColType,
        TrKey::ColVue,
        TrKey::ColActions,
    ];
    for (cle, col) in titres.into_iter().zip(colonnes(entete.width())) {
        cellule(ui, entete, col, |ui| {
            // ACTIONS se cale a droite, comme les boutons qu'elle titre.
            if matches!(cle, TrKey::ColActions) {
                a_droite(ui, |ui| capitales(ui, tr(lang, cle), ins.encre_2));
            } else {
                capitales(ui, tr(lang, cle), ins.encre_2);
            }
        });
    }
    let lignes = composer_lignes(
        app.interface.filtre_etendu,
        &app.historique_state.session,
        &app.media.current_batch,
        &app.state.favoris,
        &app.config.banned,
        scanner::is_video,
    );
    if lignes.is_empty() {
        let cle = match app.interface.filtre_etendu {
            FiltreEtendu::Favoris => TrKey::LabelAucunFavori,
            FiltreEtendu::Bannis => TrKey::LabelAucuneImageBannie,
            _ => TrKey::AucunePose,
        };
        vide(ui, tr(lang, cle));
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("moderne_table")
        .auto_shrink([false, false])
        .show_rows(ui, IN_H_TABLE, lignes.len(), |ui, visibles| {
            for i in visibles {
                ui.push_id(i, |ui| ligne_table(app, ui, &lignes[i]));
            }
        });
}

fn vide(ui: &mut egui::Ui, phrase: &str) {
    let encre = Instrument::de(ui).encre_2;
    rangee(ui, IN_H_TABLE, |ui| {
        texte_borne(ui, phrase, IN_F_PETIT, encre);
    });
}

fn journal(app: &App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let ins = Instrument::de(ui);
    let evenements = app.interface.status.journal();
    let heure_w = |w: f32| colonnes(w)[0];
    let entete = ligne(ui, IN_H_S);
    let col = heure_w(entete.width());
    let reste = (col.1, entete.width() - col.1);
    cellule(ui, entete, col, |ui| {
        capitales(ui, tr(lang, TrKey::ColHeure), ins.encre_2);
    });
    cellule(ui, entete, reste, |ui| {
        capitales(ui, tr(lang, TrKey::ColEvenement), ins.encre_2);
    });
    if evenements.is_empty() {
        vide(ui, tr(lang, TrKey::JournalVide));
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("moderne_journal")
        .auto_shrink([false, false])
        .show_rows(ui, IN_H_TABLE, evenements.len(), |ui, visibles| {
            for evenement in &evenements[visibles] {
                let rect = ligne(ui, IN_H_TABLE);
                cellule(ui, rect, col, |ui| {
                    let heure = historique::format_heure(evenement.at);
                    donnee(ui, &heure, IN_F_PETIT, ins.encre_2);
                });
                cellule(ui, rect, reste, |ui| {
                    texte_borne(ui, &evenement.evenement, IN_F_PETIT, ins.encre);
                });
            }
        });
}

/// Colonne VUE : banni, en cours, nombre de poses, ou deja vue.
fn mention_vue(app: &App, lang: Lang, entree: &EntreeHistorique, en_cours: bool) -> String {
    let n = historique::meta(&app.state.poses, &entree.path).map_or(0, |m| m.n);
    if app.config.banned.contains(&entree.path) {
        tr(lang, TrKey::LabelBanni).into()
    } else if en_cours {
        tr(lang, TrKey::LabelEnCours).into()
    } else if n >= 2 {
        format!("×{n}")
    } else if app.media.seen.contains(&entree.path) {
        tr(lang, TrKey::LabelVueFaite).into()
    } else {
        "—".into()
    }
}

fn ligne_table(app: &mut App, ui: &mut egui::Ui, entree: &EntreeHistorique) {
    let lang = app.interface.lang;
    let ins = Instrument::de(ui);
    let chemin = &entree.path;
    let banni = app.config.banned.contains(chemin);
    let favori = crate::favoris::est_favori(&app.state.favoris, chemin);
    let en_cours = entree
        .ecran
        .and_then(|i| app.media.current_batch.get(i))
        .is_some_and(|p| p == chemin);
    let vue = mention_vue(app, lang, entree, en_cours);
    let rect = ligne(ui, IN_H_TABLE);
    if en_cours {
        let fond = rect.expand2(egui::vec2(IN_MARGE, 0.0));
        ui.painter().rect_filled(fond, 0.0, ins.trace);
        let barre = egui::Rect::from_min_size(fond.min, egui::vec2(3.0, fond.height()));
        ui.painter().rect_filled(barre, 0.0, ins.signal);
    }
    let [heure, ecr, fichier, typ, col_vue, actions] = colonnes(rect.width());
    cellule(ui, rect, heure, |ui| {
        let h = entree
            .at
            .map_or_else(|| "—".into(), historique::format_heure);
        donnee(ui, &h, IN_F_PETIT, ins.encre_2);
    });
    cellule(ui, rect, ecr, |ui| {
        if en_cours {
            voyant(ui, Voyant::Allume);
        }
        let numero = entree
            .ecran
            .map_or_else(|| "—".into(), |i| format!("M{}", i + 1));
        donnee(ui, &numero, IN_F_PETIT, ins.encre);
    });
    cellule(ui, rect, fichier, |ui| {
        let encre = if banni { ins.encre_2 } else { ins.encre };
        nom_fichier(ui, chemin, encre);
    });
    cellule(ui, rect, typ, |ui| {
        etiquette_type(ui, lang, chemin);
    });
    cellule(ui, rect, col_vue, |ui| {
        texte_borne(ui, &vue, IN_F_PETIT, ins.encre_2);
    });
    let (x, w) = actions;
    cellule(ui, rect, (x, w + IN_GAP), |ui| {
        a_droite(ui, |ui| {
            if banni {
                if bouton_ban(ui, lang, true, true).clicked() {
                    app.debannir(chemin);
                }
            } else {
                groupe(ui, 3.0 * IN_H_S + 2.0 * IN_GAP_XS, |ui| {
                    actions_ligne(app, ui, lang, entree, en_cours, favori);
                });
            }
            if Touche::texte(tr(lang, TrKey::BtnOuvrir))
                .fond(Fond::Discret)
                .au_plus(ui.available_width())
                .poser(ui)
                .clicked()
            {
                shellops::open_in_viewer(chemin);
            }
        });
    });
}

fn actions_ligne(
    app: &mut App,
    ui: &mut egui::Ui,
    lang: Lang,
    entree: &EntreeHistorique,
    en_cours: bool,
    favori: bool,
) {
    let ecran = entree.ecran.unwrap_or(0);
    if bouton_favori(ui, lang, true, favori).clicked() {
        app.basculer_favori(&entree.path);
    }
    if bouton_ban(ui, lang, true, false).clicked() {
        let effet = if en_cours {
            EffetBan::Remplacer
        } else {
            EffetBan::Laisser
        };
        app.ban(entree.path.clone(), ecran, effet);
    }
    if bouton_corbeille(ui, lang, true).clicked() {
        let kind = if en_cours {
            ReviewKind::Current
        } else {
            ReviewKind::Previous
        };
        app.recycle(entree.path.clone(), ecran, kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_colonnes_remplissent_la_table_sans_se_chevaucher() {
        let cols = colonnes(712.0);
        for paire in cols.windows(2) {
            assert!((paire[0].0 + paire[0].1 - paire[1].0).abs() < 0.01);
        }
        let (x, w) = cols[5];
        assert!((x + w - 712.0).abs() < 0.1);
        // Trois icones de 28 px, « Ouvrir » et les ecarts tiennent.
        assert!(w >= 3.0 * IN_H_S + 3.0 * IN_GAP_XS + 70.0);
    }

    #[test]
    fn chaque_filtre_a_une_seule_case() {
        for (i, (f, _)) in FILTRES.iter().enumerate() {
            assert_eq!(FILTRES.iter().position(|(g, _)| g == f), Some(i));
        }
    }
}
