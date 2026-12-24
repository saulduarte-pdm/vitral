//! Etapes de bookkeeping du tray : dispatch des raccourcis et actions du
//! menu, réenregistrement des raccourcis, et synchronisation des caches
//! (langue, icone/tooltip, profils).

use std::time::Instant;

use crate::diag;
use crate::hotkeys;
use crate::tray;
use crate::App;

pub(in crate::app_update) fn dispatcher_raccourcis(app: &mut App, ctx: &egui::Context) {
    let actions: Vec<hotkeys::HotkeyAction> = app
        .interface
        .hotkeys
        .as_ref()
        .map(|m| m.poll())
        .unwrap_or_default();
    if actions.is_empty() {
        return;
    }
    for action in actions {
        app.handle_hotkey(action, ctx);
    }
    ctx.request_repaint();
}

impl App {
    /// Réenregistre les raccourcis depuis la config et sauvegarde.
    pub(crate) fn reapply_hotkeys(&mut self) {
        if let Some(mgr) = self.interface.hotkeys.as_mut() {
            self.interface.hotkey_conflicts = mgr.apply(&self.config.hotkeys);
        }
        self.persist();
    }
}

pub(in crate::app_update) fn dispatcher_tray(app: &mut App, ctx: &egui::Context) {
    // Draine et dispatch les actions du menu tray.
    let tray_actions: Vec<tray::TrayAction> = app
        .interface
        .tray
        .as_ref()
        .map(|t| t.poll())
        .unwrap_or_default();
    for action in tray_actions {
        match action {
            tray::TrayAction::Next => {
                app.action_next();
            }
            tray::TrayAction::Previous => {
                app.action_previous();
            }
            tray::TrayAction::StartStop => {
                let cible = !app.rotation.running;
                let _ = app.set_rotation_enabled(cible);
            }
            tray::TrayAction::Pause => {
                app.basculer_pause();
            }
            tray::TrayAction::Show => {
                app.interface.fermer_flyout_tray();
                app.show_from_tray(ctx);
            }
            tray::TrayAction::ToggleFlyout {
                x_physique,
                y_physique,
            } => {
                app.interface.basculer_flyout_tray(x_physique, y_physique);
                ctx.request_repaint();
            }
            tray::TrayAction::Blackout => {
                app.action_blackout(ctx);
            }
            tray::TrayAction::Quit => {
                // Meme protection que Blackout : plus aucun tick ne doit
                // s'appliquer une fois la fermeture demandee.
                app.action_quitter(ctx, "quit");
            }
            tray::TrayAction::Coquille(coquille) => {
                app.choisir_coquille(coquille);
                // Windows a deja bascule la coche de l'item clique : meme
                // invalidation que pour les profils ci-dessous.
                app.interface.tray_coquille_envoyee = None;
                ctx.request_repaint();
            }
            tray::TrayAction::Profil { cible } => {
                match cible {
                    tray::CibleProfil::Reel(nom) => {
                        app.basculer_profil(&nom);
                    }
                    tray::CibleProfil::Favoris => {
                        app.basculer_favoris(!app.config.favoris_actif);
                    }
                    tray::CibleProfil::HorsFavoris => {
                        app.basculer_hors_favoris(!app.config.hors_favoris_actif);
                    }
                }
                // Piege muda/Windows : un CheckMenuItem coche/decoche SA
                // PROPRE case au clic, sans rien demander a l'appli. Si
                // l'utilisateur clique sur une cible DEJA active (profil
                // reel deja actif, ou Favoris deja actif), notre etat ne
                // change pas -> le cache tray_profils_envoye reste
                // identique -> set_profils ne serait pas rappele -> l'item
                // resterait decoche alors qu'il est actif. Invalidation
                // inconditionnelle du cache (valable pour les DEUX cibles)
                // pour forcer le bloc de mise a jour de cette meme frame a
                // recocher l'etat correct.
                app.profils_state.tray_profils_envoye = None;
            }
            tray::TrayAction::Ecran { ecran, action } => {
                executer_action_ecran(app, ecran, action, ctx);
            }
        }
    }
}

/// Execute une action tray sur le fond courant d'un ecran (menu natif ou flyout).
pub(in crate::app_update) fn executer_action_ecran(
    app: &mut App,
    ecran: usize,
    action: tray::ActionEcran,
    ctx: &egui::Context,
) {
    match action {
        tray::ActionEcran::Bannir => {
            diag::log(&format!("tray ecran {ecran}: bannir/debannir"));
            app.basculer_ban_ecran(ecran);
        }
        tray::ActionEcran::Favori => {
            diag::log(&format!("tray ecran {ecran}: favori/retirer favori"));
            app.basculer_favori_ecran(ecran);
        }
        tray::ActionEcran::Seek(secs) => {
            diag::log(&format!("tray ecran {ecran}: seek {secs}s"));
            app.seek_video_on(ecran, secs);
        }
        tray::ActionEcran::Corbeille => {
            let chemin = app.media.current_batch.get(ecran).cloned();
            match chemin {
                Some(chemin) if !chemin.as_os_str().is_empty() => {
                    diag::log(&format!("tray ecran {ecran}: corbeille"));
                    app.recycle(chemin, ecran, crate::ReviewKind::Current);
                }
                _ => {
                    diag::log(&format!("tray ecran {ecran}: corbeille ignoree, sans fond"));
                }
            }
        }
        tray::ActionEcran::Ouvrir => {
            let chemin = app.media.current_batch.get(ecran).cloned();
            match chemin {
                Some(chemin) if !chemin.as_os_str().is_empty() => {
                    diag::log(&format!("tray ecran {ecran}: ouvrir"));
                    crate::shellops::open_in_viewer(&chemin);
                }
                _ => {
                    diag::log(&format!("tray ecran {ecran}: ouvrir ignore, sans fond"));
                }
            }
        }
    }
    ctx.request_repaint();
}

pub(in crate::app_update) fn sync_langue(app: &mut App) {
    // Mise a jour de la langue du menu tray si elle a change (selecteur de
    // langue) : retexte tous les items conserves (Tray::set_lang). Le cache
    // ne connait pas le prochain fond exact (donnee qui vit dans App, pas
    // dans Tray) : on invalide tray_state_envoye pour forcer le
    // set_state qui suit a rafraichir le tooltip avec la bonne heure.
    if app.interface.tray_lang_envoyee != Some(app.interface.lang) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_lang(app.interface.lang);
        }
        app.interface.tray_lang_envoyee = Some(app.interface.lang);
        app.interface.tray_state_envoye = None;
        // Idem pour le sous-menu Profils : le libelle du profil par
        // defaut est traduit (TrKey::ProfilDefaut), il resterait sinon
        // dans l'ancienne langue.
        app.profils_state.tray_profils_envoye = None;
        // Idem pour les sous-menus par ecran : leurs titres et libelles sont
        // traduits, ils resteraient sinon dans l'ancienne langue tant que le
        // contenu (nom de fichier, ban, favori, video) ne change pas.
        app.interface.tray_ecrans_envoye = None;
    }
}

pub(in crate::app_update) fn sync_etat_icone(app: &mut App) {
    // Mise a jour de l'icone et du tooltip tray si l'etat a change.
    // On compare (running, next_tick, en_pause) : tout changement de
    // bascule, de rearmement du timer ou de pause est couvert sans
    // toucher aux blocs individuels.
    let en_pause = app.rotation.pause_reste.is_some();
    if app.interface.tray_state_envoye
        != Some((app.rotation.running, app.rotation.next_tick, en_pause))
    {
        if let Some(t) = app.interface.tray.as_mut() {
            let prochain = if app.rotation.running && !en_pause {
                let remaining = app
                    .rotation
                    .next_tick
                    .saturating_duration_since(Instant::now());
                Some(heure_locale_dans(remaining.as_secs()))
            } else {
                None
            };
            t.set_state(app.rotation.running, prochain, app.interface.lang);
            t.set_pause(en_pause, app.interface.lang);
        }
        app.interface.tray_state_envoye =
            Some((app.rotation.running, app.rotation.next_tick, en_pause));
    }
}

pub(in crate::app_update) fn sync_profils(app: &mut App) {
    // Mise a jour du sous-menu Profils (sous-lot 3b). Recalcul bon marche
    // a chaque frame, comparaison au cache avant tout appel au menu natif.
    let profils_specs = tray::profil_specs(
        app.interface.lang,
        &app.config.profils,
        &app.config.profil_actif,
        app.config.favoris_actif,
        app.config.hors_favoris_actif,
    );
    if app.profils_state.tray_profils_envoye.as_ref() != Some(&profils_specs) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_profils(
                app.interface.lang,
                &app.config.profils,
                &app.config.profil_actif,
                app.config.favoris_actif,
                app.config.hors_favoris_actif,
            );
        }
        app.profils_state.tray_profils_envoye = Some(profils_specs);
    }
}

pub(in crate::app_update) fn sync_coquille(app: &mut App) {
    if app.interface.tray_coquille_envoyee != Some(app.interface.coquille) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_coquille(app.interface.coquille);
        }
        app.interface.tray_coquille_envoyee = Some(app.interface.coquille);
    }
}

pub(in crate::app_update) fn sync_ecrans(app: &mut App) {
    // Mise a jour des sous-menus tray par ecran (lot 2). Cache TTL 500 ms
    // interne (bon marche a appeler chaque frame), comparaison au cache
    // envoye avant tout appel au menu natif.
    app.rafraichir_ecrans_actifs();
    let etats = app.etats_ecrans();
    if app.interface.tray_ecrans_envoye.as_ref() != Some(&etats) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_ecrans(app.interface.lang, &etats);
        }
        app.interface.tray_ecrans_envoye = Some(etats);
    }
}

/// Calcule l'heure locale dans `secs` secondes a partir de maintenant.
///
/// Utilise GetLocalTime (Win32) pour obtenir l'heure locale courante, ajoute
/// `secs` secondes, et renvoie (heures, minutes) modulo 24h.
fn heure_locale_dans(secs: u64) -> (u32, u32) {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY : GetLocalTime n'a aucune precondition et renvoie la valeur directement.
    let st = unsafe { GetLocalTime() };
    let secondes_jour = (st.wHour as u64) * 3600 + (st.wMinute as u64) * 60 + (st.wSecond as u64);
    let total = (secondes_jour + secs) % 86400;
    ((total / 3600) as u32, ((total % 3600) / 60) as u32)
}
