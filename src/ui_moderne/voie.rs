//! Voie d'un ecran : ce qu'il montre, ce que Vitral en sait, ses commandes.

use std::path::Path;
use std::time::Instant;

use crate::app_media::{refus_pose, Refus, Verdict, VueVoie};
use crate::ds::*;
use crate::i18n::{tr, Lang, TrKey};
use crate::scanner;
use crate::ui_bas::{appliquer_verrou_stop, etats_ligne_ecran, EtatsLigneEcran};
use crate::{App, ReviewKind};

/// Deux voies par rangee ; la derniere d'un nombre impair prend la largeur.
pub(super) fn grille(app: &mut App, ui: &mut egui::Ui, ecrans: &[usize]) {
    for paire in ecrans.chunks(2) {
        if let [seul] = paire {
            poser(app, ui, *seul);
        } else {
            ui.columns(paire.len(), |cols| {
                for (col, &ecran) in cols.iter_mut().zip(paire) {
                    poser(app, col, ecran);
                }
            });
        }
    }
}

pub(super) fn poser(app: &mut App, ui: &mut egui::Ui, ecran: usize) {
    let vue = app.vue_voie(ecran);
    let echec = vue.verdict.is_some_and(Verdict::est_echec);
    ui.push_id(("voie", ecran), |ui| {
        panneau(ui, IN_GAP, |ui| {
            entete(app, ui, ecran, &vue);
            if echec {
                echec_de_pose(app, ui, &vue);
            } else {
                compteur(app, ui, ecran, &vue);
            }
            commandes(app, ui, ecran, &vue, echec);
            choix_en_attente(app, ui, ecran, &vue);
        });
    });
}

pub(super) fn etiquette_type(ui: &mut egui::Ui, lang: Lang, chemin: &Path) {
    let cle = if scanner::is_video(chemin) {
        TrKey::LabelVid
    } else {
        TrKey::LabelImg
    };
    etiquette(ui, tr(lang, cle));
}

fn entete(app: &App, ui: &mut egui::Ui, ecran: usize, vue: &VueVoie) {
    let ins = Instrument::de(ui);
    let lang = app.interface.lang;
    rangee(ui, IN_H_TEXTE, |ui| {
        donnee(ui, &format!("M{}", ecran + 1), IN_F_PETIT, ins.encre);
        a_droite(ui, |ui| {
            if vue.fichier.as_os_str().is_empty() {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    texte_borne(ui, tr(lang, TrKey::LabelAucunFond), IN_F_PETIT, ins.encre_2);
                });
                return;
            }
            etiquette_type(ui, lang, &vue.fichier);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                nom_fichier(ui, &vue.fichier, ins.encre);
            });
        });
    });
}

/// Mot et precision d'un verdict. Le mot porte l'etat, la couleur l'appuie.
fn mots(verdict: Verdict) -> (TrKey, TrKey) {
    match verdict {
        Verdict::EnCours => (TrKey::VerdictEnCours, TrKey::DetailEnCours),
        Verdict::Confirme => (TrKey::VerdictConfirme, TrKey::DetailConfirme),
        Verdict::NonRelu => (TrKey::VerdictNonRelu, TrKey::DetailNonRelu),
        Verdict::Lancee => (TrKey::VerdictLancee, TrKey::DetailLancee),
        Verdict::EchecImage => (TrKey::VerdictEchec, TrKey::DetailEchecImage),
        Verdict::EchecMoniteur => (TrKey::VerdictEchec, TrKey::DetailEchecMoniteur),
        Verdict::EchecVideo => (TrKey::VerdictEchec, TrKey::DetailEchecVideo),
    }
}

fn couleur(verdict: Verdict, ins: Instrument) -> egui::Color32 {
    match verdict {
        Verdict::EnCours | Verdict::NonRelu => ins.info,
        Verdict::Confirme => ins.ok,
        // mpv a demarre, sans preuve d'affichage : pas de vert.
        Verdict::Lancee => ins.encre,
        Verdict::EchecImage | Verdict::EchecMoniteur | Verdict::EchecVideo => ins.danger,
    }
}

fn mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// Heure du prochain changement, a la minute. Fixe entre deux changements :
/// un compte a rebours reveillerait l'interface chaque seconde.
fn heure_prochain_fond(app: &App) -> Option<String> {
    if !app.voies_actives() || app.rotation.pause_reste.is_some() {
        return None;
    }
    let reste = app
        .rotation
        .next_tick
        .saturating_duration_since(Instant::now());
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some(crate::historique::format_heure(
        (maintenant + reste).as_secs() as i64,
    ))
}

fn compteur(app: &App, ui: &mut egui::Ui, ecran: usize, vue: &VueVoie) {
    let ins = Instrument::de(ui);
    let lang = app.interface.lang;
    let video = app.media.videos.iter().find(|v| v.screen == ecran);
    rangee(ui, IN_H_COMPTEUR, |ui| {
        match video {
            Some(v) => {
                donnee(ui, &mmss(v.position_secs()), IN_F_COMPTEUR, ins.encre);
                let duree = v.duration_secs().map_or_else(|| "—:—".into(), mmss);
                donnee(ui, &format!("/ {duree}"), IN_F_COMPTEUR, ins.encre_2);
            }
            None => {
                let heure = heure_prochain_fond(app);
                let encre = if heure.is_some() {
                    ins.encre
                } else {
                    ins.encre_2
                };
                donnee(ui, heure.as_deref().unwrap_or("—:—"), IN_F_COMPTEUR, encre);
                texte(
                    ui,
                    tr(lang, TrKey::LabelProchainFond),
                    IN_F_PETIT,
                    ins.encre_2,
                );
            }
        }
        a_droite(ui, |ui| {
            if app.ecran_fige(ecran) {
                texte_borne(
                    ui,
                    tr(lang, TrKey::MentionFigePleinEcran),
                    IN_F_PETIT,
                    ins.encre_2,
                );
            } else if let Some(verdict) = vue.verdict {
                let (mot, detail) = mots(verdict);
                let (mot, detail) = (tr(lang, mot), tr(lang, detail));
                // Demi-voie etroite : le mot prime, la precision passe au survol.
                let place = ui.available_width() - IN_GAP;
                let entier = largeur_capitales(ui, mot) + largeur_petit(ui, detail) <= place;
                if entier {
                    texte(ui, detail, IN_F_PETIT, ins.encre_2);
                }
                let resp = capitales(ui, mot, couleur(verdict, ins));
                if !entier {
                    resp.on_hover_text(detail);
                }
            }
        });
    });
}

/// Echec : le fichier tente est en tete, le dernier enregistre est rappele.
/// Vitral ne sait pas ce que l'ecran montre, et le dit.
fn echec_de_pose(app: &App, ui: &mut egui::Ui, vue: &VueVoie) {
    let Some(verdict) = vue.verdict else {
        return;
    };
    let ins = Instrument::de(ui);
    let lang = app.interface.lang;
    let (mot, detail) = mots(verdict);
    rangee(ui, IN_H_TEXTE, |ui| {
        capitales(ui, tr(lang, mot), couleur(verdict, ins));
        texte_borne(ui, tr(lang, detail), IN_F_PETIT, ins.encre);
    });
    if let Some(dernier) = &vue.dernier {
        let nom = dernier
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let phrase = format!(
            "{}{nom}. {}",
            tr(lang, TrKey::PrefixeDernierEnregistre),
            tr(lang, TrKey::MentionAffichageNonRelu)
        );
        rangee(ui, IN_H_TEXTE, |ui| {
            texte_borne(ui, &phrase, IN_F_PETIT, ins.encre_2);
        });
    }
}

fn commandes(app: &mut App, ui: &mut egui::Ui, ecran: usize, vue: &VueVoie, echec: bool) {
    let lang = app.interface.lang;
    let actif = app.voies_actives() && vue.verdict != Some(Verdict::EnCours);
    rangee(ui, IN_H_S, |ui| {
        a_droite(ui, |ui| {
            // Apres un echec, ces actions porteraient sur le media enregistre
            // et non sur le fichier nomme en tete de voie.
            if !echec {
                actions_fichier(app, ui, ecran, actif);
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let place = ui.available_width() - IN_H_S - IN_GAP_XS;
                ui.spacing_mut().item_spacing.x = IN_GAP_XS;
                if Touche::texte(tr(lang, TrKey::BtnChoisir))
                    .au_plus(place)
                    .actif(actif)
                    .poser(ui)
                    .clicked()
                {
                    app.ouvrir_choix(ecran);
                }
                if Touche::icone(Icon::SkipForward, tr(lang, TrKey::BtnSuivantEcran))
                    .actif(actif && !app.ecran_fige(ecran))
                    .poser(ui)
                    .clicked()
                {
                    app.suivant_sur_ecran(ecran);
                }
            });
        });
    });
}

fn etats(app: &App, ecran: usize, actif: bool) -> EtatsLigneEcran {
    let a_un_fond = app
        .media
        .current_batch
        .get(ecran)
        .is_some_and(|p| !p.as_os_str().is_empty());
    let video = app
        .media
        .videos
        .iter()
        .find(|v| v.screen == ecran)
        .map(|v| (v.position_secs(), v.duration_secs()));
    appliquer_verrou_stop(etats_ligne_ecran(a_un_fond, video), !actif)
}

/// Pose de droite a gauche : corbeille, bannir, favori, puis les sauts.
fn actions_fichier(app: &mut App, ui: &mut egui::Ui, ecran: usize, actif: bool) {
    let ins = Instrument::de(ui);
    let lang = app.interface.lang;
    let e = etats(app, ecran, actif);
    let courant = app.media.current_batch.get(ecran).cloned();
    let courant = courant.filter(|p| !p.as_os_str().is_empty());
    let favori = courant
        .as_ref()
        .is_some_and(|p| crate::favoris::est_favori(&app.state.favoris, p));
    let banni = courant
        .as_ref()
        .is_some_and(|p| app.config.banned.contains(p));
    ui.spacing_mut().item_spacing.x = IN_GAP_XS;
    if bouton_corbeille(ui, lang, e.favori).clicked() {
        if let Some(chemin) = courant {
            app.recycle(chemin, ecran, ReviewKind::Current);
        }
    }
    if bouton_ban(ui, lang, e.ban, banni).clicked() {
        app.basculer_ban_ecran(ecran);
    }
    if bouton_favori(ui, lang, e.favori, favori).clicked() {
        app.basculer_favori_ecran(ecran);
    }
    if app.media.videos.iter().any(|v| v.screen == ecran) {
        ui.add_space(IN_GAP_XS);
        let unite = tr(lang, TrKey::LabelUniteMinutes);
        // Largeurs et ecarts serres : la rangee entiere tient dans une demi
        // vue etendue.
        ui.spacing_mut().item_spacing.x = 2.0;
        for (libelle, secs, permis, w) in [
            ("+10", 600, e.plus10, 32.0),
            ("+1", 60, e.plus1, 28.0),
            ("−1", -60, e.moins1, 28.0),
            ("−10", -600, e.moins10, 32.0),
        ] {
            let nom = format!("{libelle} {unite}");
            if Touche::texte(libelle)
                .mono()
                .large(w)
                .encre(ins.encre)
                .nom(&nom)
                .actif(permis)
                .poser(ui)
                .clicked()
            {
                app.seek_video_on(ecran, secs);
            }
        }
    }
}

pub(super) fn bouton_corbeille(ui: &mut egui::Ui, lang: Lang, actif: bool) -> egui::Response {
    Touche::icone(Icon::Trash2, tr(lang, TrKey::BtnCorbeille))
        .encre(Instrument::de(ui).danger)
        .actif(actif)
        .poser(ui)
}

pub(super) fn bouton_ban(
    ui: &mut egui::Ui,
    lang: Lang,
    actif: bool,
    banni: bool,
) -> egui::Response {
    let ins = Instrument::de(ui);
    let cle = if banni {
        TrKey::BtnDebannir
    } else {
        TrKey::BtnBannir
    };
    Touche::icone(Icon::Ban, tr(lang, cle))
        .encre(if banni { ins.alerte } else { ins.encre })
        .enfoncee(banni)
        .actif(actif)
        .poser(ui)
}

pub(super) fn bouton_favori(
    ui: &mut egui::Ui,
    lang: Lang,
    actif: bool,
    favori: bool,
) -> egui::Response {
    let ins = Instrument::de(ui);
    let cle = if favori {
        TrKey::TrayActionFavoriRetirer
    } else {
        TrKey::TrayActionFavoriAjouter
    };
    Touche::icone(Icon::Star, tr(lang, cle))
        .encre(if favori { ins.favori } else { ins.encre })
        .enfoncee(favori)
        .actif(actif)
        .poser(ui)
}

/// Mention qui precede le fichier choisi : pourquoi « Poser » est inactif,
/// sinon la provenance, sinon le rappel que rien n'est pose.
fn mention(refus: Option<Refus>, hors_dossiers: bool) -> TrKey {
    match refus {
        Some(Refus::DejaAffiche) => TrKey::MentionDejaAffiche,
        Some(Refus::AutreVideo) => TrKey::MentionUneSeuleVideo,
        Some(Refus::Inactif) | None if hors_dossiers => TrKey::MentionHorsDossiers,
        Some(Refus::Inactif) | None => TrKey::MentionNonPose,
    }
}

fn choix_en_attente(app: &mut App, ui: &mut egui::Ui, ecran: usize, vue: &VueVoie) {
    let Some(choix) = app.media.voies.choix(ecran) else {
        return;
    };
    let (chemin, hors_dossiers) = (choix.chemin.clone(), choix.hors_dossiers);
    let refus = refus_pose(app.voies_actives(), vue, &chemin, app.video_permise(ecran));
    let ins = Instrument::de(ui);
    let lang = app.interface.lang;
    ui.add_space(IN_GAP_XS);
    filet(ui);
    ui.add_space(IN_GAP_XS);
    rangee(ui, IN_H_S, |ui| {
        capitales(ui, tr(lang, TrKey::LabelChoisi), ins.encre);
        texte(
            ui,
            tr(lang, mention(refus, hors_dossiers)),
            IN_F_PETIT,
            ins.encre_2,
        );
        a_droite(ui, |ui| {
            if Touche::texte(tr(lang, TrKey::BtnPoser))
                .fond(Fond::Plein)
                .actif(refus.is_none())
                .poser(ui)
                .clicked()
            {
                app.demander_pose(ecran);
                ui.ctx().request_repaint();
            }
            if Touche::texte(tr(lang, TrKey::BtnAnnuler))
                .fond(Fond::Discret)
                .poser(ui)
                .clicked()
            {
                app.retirer_choix(ecran);
            }
            etiquette_type(ui, lang, &chemin);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                nom_fichier(ui, &chemin, ins.encre);
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_verdict_a_un_mot_et_les_echecs_partagent_le_leur() {
        for v in [
            Verdict::EchecImage,
            Verdict::EchecMoniteur,
            Verdict::EchecVideo,
        ] {
            assert_eq!(mots(v).0, TrKey::VerdictEchec);
            assert_eq!(couleur(v, Instrument::NUIT), Instrument::NUIT.danger);
        }
        assert_ne!(
            couleur(Verdict::Lancee, Instrument::NUIT),
            Instrument::NUIT.ok,
            "mpv lance ne prouve pas l'affichage"
        );
    }

    #[test]
    fn la_mention_explique_d_abord_le_refus() {
        assert_eq!(
            mention(Some(Refus::DejaAffiche), true),
            TrKey::MentionDejaAffiche
        );
        assert_eq!(
            mention(Some(Refus::AutreVideo), false),
            TrKey::MentionUneSeuleVideo
        );
        assert_eq!(mention(None, true), TrKey::MentionHorsDossiers);
        assert_eq!(mention(None, false), TrKey::MentionNonPose);
    }

    #[test]
    fn le_compteur_depasse_l_heure_sans_se_tronquer() {
        assert_eq!(mmss(134), "02:14");
        assert_eq!(mmss(3_725), "62:05");
    }
}
