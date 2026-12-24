//! Interface Moderne : seconde presentation, choisie dans Parametres ou le
//! menu tray. Elle ne porte aucune regle : les actions et les etats sont ceux
//! de Legacy (`ui_bas`) et du moteur par ecran (`app_media::voies`).
//!
//! Spec : docs/specs/2026-10-02-interface-moderne-v2.md.

mod choix;
mod etendu;
mod voie;

use std::time::Instant;

use crate::app_interface::NiveauStatut;
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::ui_bas::{
    bump_interval, contenu_bande_compacte, libelle_profil_courant, lignes_amorce, poser_revue,
    poser_valeur, zaps_transport_actifs, ContenuBandeCompacte,
};
use crate::App;

/// Rangees toujours visibles en compact : statut, transport, pied, et les
/// ecarts qui les separent des voies.
const HORS_VOIES_H: f32 = IN_H + IN_H_L + IN_H + 3.0 * IN_GAP;

impl App {
    /// Panneaux de l'interface Moderne. `hauteur_max` : hauteur interieure
    /// que la fenetre compacte ne doit pas depasser ; au-dela, les voies
    /// defilent et le transport reste en place.
    pub(crate) fn ui_moderne(&mut self, ctx: &egui::Context, hauteur_max: f32) {
        self.rafraichir_ecrans_actifs();
        let ecrans = self.media.ecrans_actifs.clone();
        // Rotation arretee : plus rien a choisir ni a poser.
        if !self.rotation.running {
            self.annuler_choix();
        }
        if self.config.compact {
            let place = (hauteur_max - COMPACT_PADDING_H - HORS_VOIES_H).max(120.0);
            egui::CentralPanel::default()
                .frame(cadre_fenetre(ctx))
                .show(ctx, |ui| {
                    poser_compact(self, ui, &ecrans, place);
                    // `min_rect` couvre tout le panneau central : seul le curseur
                    // donne la hauteur du contenu, donc de quoi retrecir.
                    let bas = ui.cursor().top() - ui.spacing().item_spacing.y;
                    self.interface.central_used_h = bas - ui.max_rect().top();
                    self.interface.bottom_used_h = 0.0;
                });
        } else {
            etendu::poser(self, ctx, &ecrans);
        }
    }
}

fn cadre_fenetre(ctx: &egui::Context) -> egui::Frame {
    egui::Frame::none()
        .fill(ctx.style().visuals.panel_fill)
        .inner_margin(egui::Margin::same(IN_MARGE))
}

fn poser_compact(app: &mut App, ui: &mut egui::Ui, ecrans: &[usize], place: f32) {
    ui.spacing_mut().item_spacing = egui::vec2(IN_GAP, IN_GAP);
    statut(app, ui);
    if app.config.folders.is_empty() {
        etat_vide(app, ui);
    } else {
        transport(app, ui);
        zone_voies(app, ui, ecrans, place);
    }
    pied(app, ui);
}

/// Revue, liste de choix, voies ou prochain demarrage, selon l'etat.
fn zone_voies(app: &mut App, ui: &mut egui::Ui, ecrans: &[usize], place: f32) {
    if app.media.voies.ouvert.is_some() {
        choix::poser(app, ui, place);
        return;
    }
    defilant(ui, "moderne_voies", place, |ui| {
        poser_revue(app, ui, ecrans);
        if !app.rotation.running {
            prochain_demarrage(app, ui, ecrans);
        } else {
            voie::liste(app, ui, ecrans);
        }
    });
}

/// Zone defilante haute comme son contenu, `max` au plus. `min_scrolled`
/// suit `max` : sans cela elle se limiterait a la hauteur actuelle de la
/// fenetre, qui ne pourrait plus grandir.
fn defilant(ui: &mut egui::Ui, id: &str, max: f32, add: impl FnOnce(&mut egui::Ui)) {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(max)
        .min_scrolled_height(max)
        .auto_shrink([false, true])
        .show(ui, add);
}

fn statut(app: &mut App, ui: &mut egui::Ui) {
    let ins = Instrument::de(ui);
    let lang = app.interface.lang;
    let maintenant = Instant::now();
    let epuise = app.interface.cycle_epuise;
    let message = match contenu_bande_compacte(
        epuise,
        app.interface.status.visible_a(maintenant),
        tr(lang, TrKey::StatutToutesVues),
    ) {
        ContenuBandeCompacte::Overlay { texte, niveau } => Some((texte.to_owned(), niveau)),
        ContenuBandeCompacte::Idle => None,
    };
    if let Some((texte, niveau)) = message {
        let etat = match niveau {
            NiveauStatut::Info => Voyant::Info,
            NiveauStatut::Avertissement => Voyant::Alerte,
            NiveauStatut::Erreur => Voyant::Erreur,
        };
        let mut relancer = false;
        panneau(ui, 0.0, |ui| {
            rangee(ui, IN_H, |ui| {
                voyant(ui, etat);
                a_droite(ui, |ui| {
                    if epuise && niveau != NiveauStatut::Erreur {
                        relancer = Touche::texte(tr(lang, TrKey::BtnRecommencerCycleInline))
                            .fond(Fond::Discret)
                            .poser(ui)
                            .clicked();
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        texte_borne(ui, &texte, IN_F_PETIT, ins.encre);
                    });
                });
            });
        });
        if let Some(reste) = app.interface.status.reste_a(maintenant) {
            ui.ctx().request_repaint_after(reste);
        }
        if relancer {
            app.action_reset_cycle();
        }
        return;
    }

    let vide = app.config.folders.is_empty();
    let (cle, etat) = if vide {
        (TrKey::LabelAucuneSource, Voyant::Eteint)
    } else if !app.rotation.running {
        (TrKey::LabelArrete, Voyant::Eteint)
    } else if app.rotation.pause_reste.is_some() {
        (TrKey::LabelEnPause, Voyant::Pause)
    } else {
        (TrKey::LabelEnLecture, Voyant::Allume)
    };
    let (vues, total) = crate::favoris::compteur_vues_total(
        app.config.favoris_actif,
        &app.media.folder_infos,
        app.media.playlist.as_ref(),
    );
    let n_dossiers = app.media.folder_infos.len();
    let cle_dossiers = if n_dossiers == 1 {
        TrKey::LabelDossier
    } else {
        TrKey::LabelDossiers
    };
    let dossiers = format!("{n_dossiers} {}", tr(lang, cle_dossiers));
    let comptes = format!("{vues} / {total} {}", tr(lang, TrKey::ChipVues));
    let profil = format!(
        "{}{}",
        tr(lang, TrKey::PrefixeProfil),
        libelle_profil_courant(app)
    );
    panneau(ui, 0.0, |ui| {
        rangee(ui, IN_H, |ui| {
            voyant(ui, etat);
            let encre = match etat {
                Voyant::Allume => ins.signal_temoin,
                Voyant::Pause => ins.alerte,
                _ => ins.encre,
            };
            capitales(ui, tr(lang, cle), encre);
            if vide {
                return;
            }
            texte(ui, &dossiers, IN_F_PETIT, ins.encre_2);
            donnee(ui, &comptes, IN_F_PETIT, ins.encre);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Nom de profil libre : borne pour ne pas pousser les comptes.
                ui.set_max_width(ui.available_width());
                texte_borne(ui, &profil, IN_F_PETIT, ins.encre);
            });
        });
    });
}

fn transport(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let running = app.rotation.running;
    let en_pause = app.rotation.pause_reste.is_some();
    let en_noir = app.rotation.ecran_noir;
    let zaps = zaps_transport_actifs(running, en_noir);
    let bascule = app.bascule_disponible();
    let noir_w = largeur_bouton(ui, tr(lang, TrKey::BtnNoir), IN_H_L);
    let ecart = Instrument::de(ui).ecart_touches;
    let reste = noir_w + 3.0 * IN_H_L + 3.0 * ecart + IN_GAP;
    rangee(ui, IN_H_L, |ui| {
        let cta = if running {
            Touche::texte(tr(lang, TrKey::BtnArreter)).avec_icone(Icon::Square)
        } else {
            Touche::texte(tr(lang, TrKey::BtnDemarrer)).avec_icone(Icon::Play)
        };
        let cta = cta
            .haute(IN_H_L)
            .large(ui.available_width() - reste)
            .fond(Fond::Cerne)
            .actif(bascule)
            .poser(ui);
        if cta.clicked() {
            let _ = app.set_rotation_enabled(!running);
            ui.ctx().request_repaint();
        }
        // `Arreter` garde l'ecart courant : il ouvre un autre groupe.
        ui.spacing_mut().item_spacing.x = ecart;
        let precedent = Touche::icone(Icon::Rewind, tr(lang, TrKey::BtnFondPrecedent))
            .haute(IN_H_L)
            .actif(zaps)
            .poser(ui);
        if precedent.clicked() {
            app.action_previous();
        }
        // L'icone dit ce que fera le clic, comme l'infobulle.
        let (icone, cle) = if en_pause {
            (Icon::Play, TrKey::TrayReprendre)
        } else {
            (Icon::Pause, TrKey::TrayPause)
        };
        let pause = Touche::icone(icone, tr(lang, cle))
            .engagee(en_pause)
            .haute(IN_H_L)
            .actif(zaps)
            .poser(ui);
        if pause.clicked() {
            app.basculer_pause();
        }
        let suivant = Touche::icone(Icon::FastForward, tr(lang, TrKey::BtnFondSuivant))
            .haute(IN_H_L)
            .actif(zaps)
            .poser(ui);
        if suivant.clicked() {
            app.action_next();
        }
        let noir = Touche::texte(tr(lang, TrKey::BtnNoir))
            .nom(tr(lang, TrKey::TooltipEcranNoirSansQuitter))
            .engagee(en_noir)
            .haute(IN_H_L)
            .actif(running)
            .poser(ui);
        if noir.clicked() {
            crate::app_update::action_stop(app);
        }
    });
}

fn pied(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let ins = Instrument::de(ui);
    let compact = app.config.compact;
    rangee(ui, IN_H, |ui| {
        ui.spacing_mut().item_spacing.x = IN_GAP_XS;
        texte(
            ui,
            tr(lang, TrKey::TitreIntervalle),
            IN_F_PETIT,
            ins.encre_2,
        );
        if let Some(valeur) = poser_valeur(app, ui, IN_H_S) {
            anneau_focus(ui, valeur.rect.shrink(2.0), &valeur);
        }
        for (signe, delta) in [("−", -1), ("+", 1)] {
            let nom = format!("{} {signe}1", tr(lang, TrKey::TitreIntervalle));
            if Touche::texte(signe).mono().nom(&nom).poser(ui).clicked() {
                bump_interval(app, delta);
            }
        }
        let (quitter, reinit) = (
            tr(lang, TrKey::BtnQuitter),
            tr(lang, TrKey::BtnReinitialiserCycle),
        );
        let vue = tr(
            lang,
            if compact {
                TrKey::BtnVueEtendue
            } else {
                TrKey::BtnVueCompacte
            },
        );
        // Les libelles longs cedent la place : Quitter et l'engrenage restent.
        let fixe = largeur_bouton(ui, quitter, IN_H_S) + IN_H_S + 2.0 * IN_GAP_XS;
        let place = (ui.available_width() - fixe).max(IN_H_S);
        let vue_w = largeur_bouton(ui, vue, IN_H_S).min(place);
        let reinit_w = if compact {
            0.0
        } else {
            largeur_bouton(ui, reinit, IN_H_S)
                .min(place - vue_w - IN_GAP_XS)
                .max(IN_H_S)
        };
        let ecart = if compact { 0.0 } else { IN_GAP_XS };
        a_droite(ui, |ui| {
            groupe(ui, reinit_w + ecart + vue_w + fixe, |ui| {
                let bouton = |texte, w| Touche::texte(texte).large(w);
                if !compact && bouton(reinit, reinit_w).poser(ui).clicked() {
                    app.action_reset_cycle();
                }
                if bouton(vue, vue_w).poser(ui).clicked() {
                    app.action_basculer_vue(!compact);
                }
                if Touche::icone(Icon::SlidersHorizontal, tr(lang, TrKey::BtnParametres))
                    .poser(ui)
                    .clicked()
                {
                    app.interface.ouvrir_parametres();
                }
                if Touche::texte(quitter)
                    .fond(Fond::Danger)
                    .poser(ui)
                    .clicked()
                {
                    let ctx = ui.ctx().clone();
                    app.action_quitter(&ctx, "quit-bouton");
                }
            });
        });
    });
}

fn paragraphe(ui: &mut egui::Ui, texte: &str, taille: f32, couleur: egui::Color32) {
    ui.add(
        egui::Label::new(egui::RichText::new(texte).size(taille).color(couleur))
            .selectable(false)
            .wrap(),
    );
}

fn etat_vide(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    let ins = Instrument::de(ui);
    panneau(ui, 2.0 * IN_MARGE, |ui| {
        ui.spacing_mut().item_spacing.y = 16.0;
        paragraphe(
            ui,
            tr(lang, TrKey::TexteAucuneSource),
            IN_F_CORPS,
            ins.encre,
        );
        if Touche::texte(tr(lang, TrKey::BtnAjouterDossier))
            .haute(IN_H)
            .poser(ui)
            .clicked()
        {
            app.pick_folders();
        }
        paragraphe(
            ui,
            tr(lang, TrKey::AideEtatVideMasquer),
            IN_F_PETIT,
            ins.encre_2,
        );
    });
}

fn prochain_demarrage(app: &mut App, ui: &mut egui::Ui, ecrans: &[usize]) {
    let lignes = lignes_amorce(
        &app.state.amorce,
        ecrans,
        &|p| p.exists(),
        false,
        app.config.folders.is_empty(),
    );
    if lignes.is_empty() {
        return;
    }
    let lang = app.interface.lang;
    let ins = Instrument::de(ui);
    panneau(ui, IN_GAP, |ui| {
        texte(ui, tr(lang, TrKey::AmorceProchain), IN_F_PETIT, ins.encre_2);
        for ligne in &lignes {
            rangee(ui, IN_H_COMPTEUR, |ui| {
                donnee(
                    ui,
                    &format!("M{}", ligne.ecran_affiche),
                    IN_F_PETIT,
                    ins.encre,
                );
                a_droite(ui, |ui| {
                    etiquette(ui, tr(lang, TrKey::LabelImg), ins.info);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        nom_fichier(ui, std::path::Path::new(&ligne.chemin_tooltip), ins.encre);
                    });
                });
            });
        }
    });
}
