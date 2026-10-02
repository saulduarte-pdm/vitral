//! Bande ÉCRANS de l'onglet Général : utilisation des moniteurs et pin
//! de la fenêtre (hors écran du tray).

use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Pose la bande ÉCRANS. Le séparateur de section qui la précède reste à
/// la charge du parent.
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    bande_section(ui, tr(app.interface.lang, TrKey::TitreEcrans), |ui| {
        let n = app.media.monitor_count as usize;
        let mut a_persister = false;
        let mut ecran_desactive: Option<usize> = None;
        let mut pin_change = false;
        let mut accrocher = app.config.accrocher_barre;
        if setting_checkbox(
            ui,
            &mut accrocher,
            tr(app.interface.lang, TrKey::ChkAccrocherBarre),
        ) {
            app.config.accrocher_barre = accrocher;
            pin_change = true;
            a_persister = true;
        }
        ui.columns(2, |colonnes| {
            colonnes[0].vertical(|ui| {
                for i in 0..n {
                    let actuellement_utilise = !app.config.disabled_screens.contains(&i);
                    let nb_actifs = (0..n)
                        .filter(|j| !app.config.disabled_screens.contains(j))
                        .count();
                    let derniere_case = actuellement_utilise && nb_actifs <= 1;
                    let mut utilise = actuellement_utilise;
                    ui.add_enabled_ui(!derniere_case, |ui| {
                        if setting_checkbox(
                            ui,
                            &mut utilise,
                            &format!(
                                "{} {}",
                                tr(app.interface.lang, TrKey::ChkUtiliserEcranPrefixe),
                                i + 1
                            ),
                        ) {
                            if utilise {
                                app.config.disabled_screens.retain(|&x| x != i);
                            } else {
                                app.config.disabled_screens.push(i);
                                ecran_desactive = Some(i);
                            }
                            a_persister = true;
                        }
                    });
                }
            });
            colonnes[1].vertical(|ui| {
                let tray = crate::window::work_area_rect_tray();
                let ecran_tray = (0..n).find(|&i| {
                    crate::wallpaper::monitor_rect(&app.media.dw, i as u32)
                        .ok()
                        .map(crate::window::work_area_rect_pour_moniteur)
                        .is_some_and(|z| crate::window::meme_ecran(z, tray))
                });
                for i in 0..n {
                    if !crate::window::doit_proposer_pin(i, ecran_tray) {
                        continue;
                    }
                    let mut fixer = app.config.ecran_fenetre == Some(i);
                    if setting_checkbox(
                        ui,
                        &mut fixer,
                        &format!(
                            "{} {}",
                            tr(app.interface.lang, TrKey::ChkFixerFenetreEcranPrefixe),
                            i + 1
                        ),
                    ) {
                        app.config.ecran_fenetre = crate::window::bascule_ecran_fenetre(
                            app.config.ecran_fenetre,
                            i,
                            fixer,
                        );
                        pin_change = true;
                        a_persister = true;
                    }
                }
            });
        });
        if pin_change {
            app.interface.wants_tray_anchor = true;
            app.interface.tray_anchor_frames = 0;
            app.interface.wants_clamp = false;
            app.interface.clamp_anchor_br = None;
            app.interface.last_auto_size = None;
        }
        if a_persister {
            app.persist();
        }
        if let Some(i) = ecran_desactive {
            app.kill_video_on_screen(i);
        }
    });
}
