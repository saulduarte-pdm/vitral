//! Liste des bannissements, pleine hauteur sous la barre d'onglets.

use crate::ds::*;
use crate::folders::ordre_bans;
use crate::i18n::{tr, TrKey};
use crate::{shellops, App};

use super::hauteur_liste_bannis;

/// Pose la bande Bannis. Le parent ne l'enveloppe pas d'un ScrollArea
/// page : la liste prend le reste de la fenêtre, plancher `SCROLL_BAN_H`.
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    let n_ban = app.config.banned.len();
    let titre_ban = tr(app.interface.lang, TrKey::TitreBannissements);
    let ban_header = if n_ban == 0 {
        titre_ban.to_string()
    } else {
        format!("{titre_ban} ({n_ban})")
    };
    let mut to_unban: Option<usize> = None;
    let mut to_recycle: Option<usize> = None;
    bande_section(ui, &ban_header, |ui| {
        if app.config.banned.is_empty() {
            ui.label(tr(app.interface.lang, TrKey::LabelAucuneImageBannie));
        } else {
            let ordre = ordre_bans(&app.config.banned);
            let h = hauteur_liste_bannis(ui.available_height());
            bounded_scroll(ui, "ban_scroll", h, |ui| {
                for &idx_reel in &ordre {
                    let path = &app.config.banned[idx_reel];
                    let full = path.display().to_string();
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if bouton_action(ui, tr(app.interface.lang, TrKey::BtnSupprimer), true)
                                .clicked()
                            {
                                to_recycle = Some(idx_reel);
                            }
                            if bouton_action(ui, tr(app.interface.lang, TrKey::BtnDebannir), false)
                                .clicked()
                            {
                                to_unban = Some(idx_reel);
                            }
                            if bouton_action(ui, tr(app.interface.lang, TrKey::BtnOuvrir), false)
                                .clicked()
                            {
                                shellops::open_in_viewer(path);
                            }
                            label_elide_px(ui, &full, &full);
                        });
                    });
                }
            });
        }
    });
    if let Some(i) = to_unban {
        app.config.banned.remove(i);
        app.persist();
        app.refresh();
    }
    if let Some(i) = to_recycle {
        let path = app.config.banned[i].clone();
        match shellops::recycle(&path) {
            Ok(()) => {
                app.config.banned.remove(i);
                app.persist();
                app.refresh();
            }
            Err(e) => app.interface.status.poser(
                format!(
                    "{}{e}",
                    tr(app.interface.lang, TrKey::PrefixeErreurCorbeille)
                ),
                crate::app_interface::NiveauStatut::Erreur,
            ),
        }
    }
}
