//! Voie d'un ecran : une seule rangee, dans l'ordre de Legacy. Ecran, type,
//! fichier ou position, actions, sauts. Les colonnes gardent leur place d'un
//! ecran a l'autre, et un etat particulier remplace le fichier sans ajouter
//! de rangee.

use std::path::Path;

use crate::app_media::{refus_pose, Refus, Verdict, VueVoie};
use crate::ds::*;
use crate::i18n::{tr, Lang, TrKey};
use crate::scanner;
use crate::ui_bas::{appliquer_verrou_stop, etats_ligne_ecran, EtatsLigneEcran};
use crate::{App, ReviewKind};

/// Largeur des sauts « -10 -1 +1 +10 » avec leurs ecarts.
const SAUTS_W: f32 = 2.0 * SAUT_10_W + 2.0 * SAUT_1_W + 3.0 * SAUT_ECART;
const SAUT_10_W: f32 = 30.0;
const SAUT_1_W: f32 = IN_H_S;
const SAUT_ECART: f32 = 2.0;
/// Cinq boutons, un ecart double, puis les sauts.
const COMMANDES_W: f32 = 5.0 * IN_H_S + 6.0 * IN_GAP_XS + SAUTS_W;
const NUMERO_W: f32 = 20.0;

/// Toutes les voies dans un seul panneau, separees par un filet : un ecran
/// de plus coute une rangee.
pub(super) fn liste(app: &mut App, ui: &mut egui::Ui, ecrans: &[usize]) {
    panneau(ui, 2.0, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, &ecran) in ecrans.iter().enumerate() {
            if i > 0 {
                filet(ui);
            }
            ui.push_id(("voie", ecran), |ui| poser(app, ui, ecran));
        }
    });
}

fn poser(app: &mut App, ui: &mut egui::Ui, ecran: usize) {
    let vue = app.vue_voie(ecran);
    let encre = Instrument::de(ui).encre;
    rangee(ui, IN_H, |ui| {
        ui.scope(|ui| {
            ui.set_width(NUMERO_W);
            donnee(ui, &format!("M{}", ecran + 1), IN_F_PETIT, encre);
        });
        if app.media.voies.choix(ecran).is_some() {
            choix_en_attente(app, ui, ecran, &vue);
            return;
        }
        if !vue.fichier.as_os_str().is_empty() {
            let mut detail = vue.fichier.display().to_string();
            if app.ecran_fige(ecran) {
                detail.push('\n');
                detail.push_str(tr(app.interface.lang, TrKey::MentionFigePleinEcran));
            }
            etiquette_type(ui, app.interface.lang, &vue.fichier).on_hover_text(detail);
        }
        a_droite(ui, |ui| {
            groupe(ui, COMMANDES_W, |ui| commandes(app, ui, ecran, &vue));
            ui.add_space(IN_GAP_XS);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                contenu(app, ui, ecran, &vue);
            });
        });
    });
}

pub(super) fn etiquette_type(ui: &mut egui::Ui, lang: Lang, chemin: &Path) -> egui::Response {
    let ins = Instrument::de(ui);
    let (cle, couleur) = if scanner::is_video(chemin) {
        (TrKey::LabelVid, ins.signal_temoin)
    } else {
        (TrKey::LabelImg, ins.info)
    };
    etiquette(ui, tr(lang, cle), couleur)
}

/// Mot et precision d'un verdict. Une pose reussie ne dit rien : seuls
/// l'attente et l'echec s'affichent.
fn mots(verdict: Verdict) -> Option<(TrKey, TrKey)> {
    match verdict {
        Verdict::Confirme | Verdict::NonRelu | Verdict::Lancee => None,
        Verdict::EnCours => Some((TrKey::VerdictEnCours, TrKey::DetailEnCours)),
        Verdict::EchecImage => Some((TrKey::VerdictEchec, TrKey::DetailEchecImage)),
        Verdict::EchecMoniteur => Some((TrKey::VerdictEchec, TrKey::DetailEchecMoniteur)),
        Verdict::EchecVideo => Some((TrKey::VerdictEchec, TrKey::DetailEchecVideo)),
    }
}

fn mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// Ce que montre l'ecran : echec, pose en cours, position de la video ou nom
/// du fichier. Le detail complet est au survol.
fn contenu(app: &App, ui: &mut egui::Ui, ecran: usize, vue: &VueVoie) {
    let ins = Instrument::de(ui);
    let lang = app.interface.lang;
    if let Some((mot, detail)) = vue.verdict.and_then(mots) {
        let echec = vue.verdict.is_some_and(Verdict::est_echec);
        let encre = if echec { ins.danger } else { ins.info };
        let resp = capitales(ui, tr(lang, mot), encre);
        let resp = resp.union(texte_borne(ui, tr(lang, detail), IN_F_PETIT, ins.encre));
        resp.on_hover_text(if echec {
            phrase_echec(lang, vue)
        } else {
            tr(lang, detail).to_owned()
        });
        return;
    }
    if vue.fichier.as_os_str().is_empty() {
        texte_borne(ui, tr(lang, TrKey::LabelAucunFond), IN_F_PETIT, ins.encre_2);
        return;
    }
    let fige = app.ecran_fige(ecran);
    let encre = if fige { ins.encre_2 } else { ins.encre };
    let resp = match app.media.videos.iter().find(|v| v.screen == ecran) {
        Some(v) => {
            let duree = v.duration_secs().map_or_else(|| "—:—".into(), mmss);
            let position = format!("{} / {duree}", mmss(v.position_secs()));
            donnee(ui, &position, IN_F_PETIT, encre)
                .on_hover_text(vue.fichier.display().to_string())
        }
        // Compact : une fin de nom coupe n'apprend rien. Le chemin reste au
        // survol de l'etiquette.
        None if app.config.compact && !nom_tient(ui, &vue.fichier) => return,
        None => nom_fichier(ui, &vue.fichier, encre),
    };
    if fige {
        resp.on_hover_text(tr(lang, TrKey::MentionFigePleinEcran));
    }
}

/// Fichier tente, puis dernier media enregistre. Vitral ne sait pas ce que
/// l'ecran montre, et le dit.
fn phrase_echec(lang: Lang, vue: &VueVoie) -> String {
    let mut phrase = vue.fichier.display().to_string();
    if let Some(dernier) = &vue.dernier {
        let nom = dernier
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        phrase.push_str(&format!(
            "\n{}{nom}. {}",
            tr(lang, TrKey::PrefixeDernierEnregistre),
            tr(lang, TrKey::MentionAffichageNonRelu)
        ));
    }
    phrase
}

/// Actions d'un seul tenant : choisir, suivant, favori, bannir, corbeille,
/// sauts.
fn commandes(app: &mut App, ui: &mut egui::Ui, ecran: usize, vue: &VueVoie) {
    let lang = app.interface.lang;
    let actif = app.voies_actives() && vue.verdict != Some(Verdict::EnCours);
    // Apres un echec, les actions de fichier porteraient sur le media
    // enregistre et non sur celui qui a ete tente.
    let echec = vue.verdict.is_some_and(Verdict::est_echec);
    ui.spacing_mut().item_spacing.x = IN_GAP_XS;
    if Touche::icone(Icon::FolderOpen, tr(lang, TrKey::BtnChoisir))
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
    actions_fichier(app, ui, ecran, actif && !echec);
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

fn actions_fichier(app: &mut App, ui: &mut egui::Ui, ecran: usize, actif: bool) {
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
    if bouton_favori(ui, lang, e.favori, favori).clicked() {
        app.basculer_favori_ecran(ecran);
    }
    if bouton_ban(ui, lang, e.ban, banni).clicked() {
        app.basculer_ban_ecran(ecran);
    }
    if bouton_corbeille(ui, lang, e.favori).clicked() {
        if let Some(chemin) = courant {
            app.recycle(chemin, ecran, ReviewKind::Current);
        }
    }
    ui.add_space(IN_GAP_XS);
    sauts(app, ui, ecran, &e);
}

/// Toujours presents, inactifs hors video : les autres boutons ne bougent pas
/// quand un ecran passe d'une image a une video.
fn sauts(app: &mut App, ui: &mut egui::Ui, ecran: usize, e: &EtatsLigneEcran) {
    let ins = Instrument::de(ui);
    let unite = tr(app.interface.lang, TrKey::LabelUniteMinutes);
    let taille = egui::vec2(SAUTS_W, IN_H_S);
    let sens = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(taille, sens, |ui| {
        ui.spacing_mut().item_spacing.x = SAUT_ECART;
        for (libelle, secs, permis, w) in [
            ("−10", -600, e.moins10, SAUT_10_W),
            ("−1", -60, e.moins1, SAUT_1_W),
            ("+1", 60, e.plus1, SAUT_1_W),
            ("+10", 600, e.plus10, SAUT_10_W),
        ] {
            let nom = format!("{libelle} {unite}");
            if Touche::texte(libelle)
                .mono()
                .large(w)
                .encre(if secs < 0 {
                    ins.info
                } else {
                    ins.signal_temoin
                })
                .nom(&nom)
                .actif(permis)
                .poser(ui)
                .clicked()
            {
                app.seek_video_on(ecran, secs);
            }
        }
    });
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
        .encre(ins.alerte)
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
        .encre(ins.favori)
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

/// Le choix prend la place de la voie jusqu'a « Poser » ou « Annuler ».
fn choix_en_attente(app: &mut App, ui: &mut egui::Ui, ecran: usize, vue: &VueVoie) {
    let Some(choix) = app.media.voies.choix(ecran) else {
        return;
    };
    let (chemin, hors_dossiers) = (choix.chemin.clone(), choix.hors_dossiers);
    let refus = refus_pose(app.voies_actives(), vue, &chemin, app.video_permise(ecran));
    let ins = Instrument::de(ui);
    let lang = app.interface.lang;
    etiquette_type(ui, lang, &chemin);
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
        texte(
            ui,
            tr(lang, mention(refus, hors_dossiers)),
            IN_F_PETIT,
            ins.encre_2,
        );
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            nom_fichier(ui, &chemin, ins.encre);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_pose_reussie_se_tait_un_echec_parle() {
        for v in [Verdict::Confirme, Verdict::NonRelu, Verdict::Lancee] {
            assert_eq!(mots(v), None);
        }
        for v in [
            Verdict::EchecImage,
            Verdict::EchecMoniteur,
            Verdict::EchecVideo,
        ] {
            assert!(v.est_echec());
            assert_eq!(mots(v).map(|m| m.0), Some(TrKey::VerdictEchec));
        }
        assert!(mots(Verdict::EnCours).is_some());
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
