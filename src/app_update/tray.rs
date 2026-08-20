//! Etapes de bookkeeping du tray : dispatch des raccourcis et actions du
//! menu, et synchronisation des caches (ecrans actifs, langue, icone/tooltip,
//! ban, historique, favoris, profils).

use std::time::Instant;

use crate::diag;
use crate::hotkeys;
use crate::rotation::indices_ecrans_actifs;
use crate::tray;
use crate::{App, ReviewKind};

pub(in crate::app_update) fn dispatcher_raccourcis(app: &mut App, ctx: &egui::Context) {
    // Draine les raccourcis en attente et dispatch.
    let actions: Vec<hotkeys::HotkeyAction> = app
        .interface
        .hotkeys
        .as_ref()
        .map(|m| m.poll())
        .unwrap_or_default();
    for action in actions {
        app.handle_hotkey(action, ctx);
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
            tray::TrayAction::Seek { screen, secs } => {
                app.seek_video_on(screen, secs);
            }
            tray::TrayAction::StartStop => {
                app.rotation.running = !app.rotation.running;
                diag::log(&format!(
                    "running={} cause=tray startstop",
                    app.rotation.running
                ));
                // Execution immediate : le menu tray est un menu Win32, il
                // se ferme de lui-meme au clic et n'a donc pas le probleme
                // d'absence de retour visuel du bouton de la fenetre.
                super::bascule::executer_bascule(app, app.rotation.running);
            }
            tray::TrayAction::Pause => {
                app.basculer_pause();
            }
            tray::TrayAction::ReviewCurrent => {
                app.review_state.review_dims =
                    app.compute_review_dims(app.media.current_batch.len());
                app.review_state.review = Some(ReviewKind::Current);
                app.show_from_tray(ctx);
            }
            tray::TrayAction::Show => {
                app.show_from_tray(ctx);
            }
            tray::TrayAction::Blackout => {
                // Arreter la rotation AVANT la mise au noir : sinon un
                // tick du au meme moment re-applique un lot dans cette
                // meme frame (le bloc timer tourne apres ce dispatch) et
                // annule l'ecran noir juste avant de quitter.
                app.rotation.running = false;
                diag::log("running=false cause=blackout");
                // Noircir AVANT de tuer les videos : le noir se pose
                // derriere les fenetres hotes encore visibles, leur
                // destruction revele alors du noir (pas l'ancienne image).
                app.blacken_all_screens();
                app.kill_all_videos();
                app.interface.quitting = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            tray::TrayAction::Quit => {
                // Meme protection que Blackout : plus aucun tick ne doit
                // s'appliquer une fois la fermeture demandee.
                app.action_quitter(ctx, "quit");
            }
            tray::TrayAction::ToggleBan { screen } => {
                app.basculer_ban_ecran(screen);
            }
            tray::TrayAction::Historique {
                screen,
                chemin,
                action,
            } => match action {
                tray::ActionHistorique::Afficher => {
                    app.action_historique(screen, &chemin);
                }
                tray::ActionHistorique::Favori => {
                    crate::favoris::basculer(&mut app.state.favoris, &chemin);
                    app.persist_state();
                }
                tray::ActionHistorique::Ban => {
                    let deja_banni = app.config.banned.contains(&chemin);
                    // Une video EN COURS DE LECTURE est la seule qui doit
                    // etre remplacee a l'ecran : la bannir tue sa session
                    // mpv (App::ban), un fond banni juste affiche (image,
                    // ou video pas encore/plus jouee) reste visible sans
                    // remplacement (clic annulable, voir EffetBan).
                    let ecran_video = app
                        .media
                        .videos
                        .iter()
                        .find(|v| v.path == chemin)
                        .map(|v| v.screen);
                    let est_video_en_cours = ecran_video.is_some();
                    match crate::app_media::decider_action_ban(
                        Some(chemin.as_path()),
                        deja_banni,
                        est_video_en_cours,
                    ) {
                        crate::app_media::ActionBan::Rien => {
                            diag::log("tray historique ban ignore: chemin vide");
                        }
                        crate::app_media::ActionBan::Debannir => {
                            app.debannir(&chemin);
                        }
                        crate::app_media::ActionBan::Bannir(effet) => {
                            let ecran_cible = ecran_video.unwrap_or(0);
                            app.ban(chemin.clone(), ecran_cible, effet);
                        }
                    }
                }
                tray::ActionHistorique::OuvrirEmplacement => {
                    if crate::app_media::historique_entree_disparue(
                        &chemin,
                        &|p: &std::path::Path| p.exists(),
                    ) {
                        diag::log(&format!(
                            "tray historique ouvrir emplacement ignore: fichier disparu {}",
                            chemin.display()
                        ));
                    } else {
                        crate::shellops::reveal_in_explorer(&chemin);
                    }
                }
            },
            tray::TrayAction::Favori { ecran } => {
                app.basculer_favori_ecran(ecran);
            }
            tray::TrayAction::Profil { cible } => {
                match cible {
                    tray::CibleProfil::Reel(nom) => app.basculer_profil(&nom),
                    tray::CibleProfil::Favoris => app.basculer_favoris(!app.config.favoris_actif),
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
        }
    }
}

pub(in crate::app_update) fn sync_ecrans_actifs(app: &mut App) {
    // Mise a jour des items de seek du menu tray : ne doivent lister que
    // les ecrans actifs (connectes ET non exclus par l'utilisateur), et
    // se mettre a jour quand cette liste change (case "Utiliser l'ecran N"
    // dans les Parametres, branchement/debranchement d'ecran).
    let actifs = indices_ecrans_actifs(app.media.monitor_count as usize, |i| {
        app.ecran_utilisable(i)
    });
    if app.interface.tray_ecrans_envoyes.as_deref() != Some(actifs.as_slice()) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_ecrans_actifs(&actifs);
        }
        app.interface.tray_ecrans_envoyes = Some(actifs.clone());
    }
}

pub(in crate::app_update) fn sync_langue(app: &mut App) {
    // Mise a jour de la langue du menu tray si elle a change (selecteur de
    // langue) : retexte tous les items conserves et reconstruit les items
    // de seek dans la nouvelle langue (Tray::set_lang). Le cache ne
    // connait pas le prochain fond exact (donnee qui vit dans App, pas
    // dans Tray) : on invalide tray_state_envoye pour forcer le
    // set_state qui suit a rafraichir le tooltip avec la bonne heure.
    if app.interface.tray_lang_envoyee != Some(app.interface.lang) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_lang(app.interface.lang);
        }
        app.interface.tray_lang_envoyee = Some(app.interface.lang);
        app.interface.tray_state_envoye = None;
        // Idem pour les libelles ban : ils portent des mots traduits
        // (TrayBanSuffixe/TrayDebanSuffixe), sinon ils resteraient dans
        // l'ancienne langue jusqu'a la prochaine rotation.
        app.interface.tray_ban_envoye = None;
        // Idem pour les libelles des sous-menus historique
        // (TrayHistoriqueSuffixe), meme motif.
        app.historique_state.tray_hist_envoye = None;
        // Idem pour le sous-menu Profils : le libelle du profil par
        // defaut est traduit (TrKey::ProfilDefaut), il resterait sinon
        // dans l'ancienne langue.
        app.profils_state.tray_profils_envoye = None;
        // Idem pour les libelles favoris : ils portent des mots traduits
        // (TrayFavoriSuffixe/TrayRetirerFavoriSuffixe), meme motif.
        app.profils_state.tray_favoris_envoye = None;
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

pub(in crate::app_update) fn sync_ban(app: &mut App) {
    // Mise a jour des libelles/icones ban du menu tray (fond courant de
    // chaque ecran actif). Tourne a chaque frame : le calcul des etats et
    // la comparaison au cache sont bon marche (une poignee d'ecrans), et
    // c'est la seule facon de detecter un changement de fond courant sans
    // dependre d'un appel explicite depuis apply_batch_on/replace_on_screen/
    // ban/debannir (nombreux points d'ecriture de current_batch). Aucun
    // appel au menu natif tant que rien n'a change.
    let actifs = indices_ecrans_actifs(app.media.monitor_count as usize, |i| {
        app.ecran_utilisable(i)
    });
    let etats_ban =
        crate::app_media::etats_ban_ecrans(&actifs, &app.media.current_batch, &app.config.banned);
    let cache_ban: Vec<(usize, String, bool)> = etats_ban
        .iter()
        .map(|e| (e.ecran, e.nom.clone(), e.deja_banni))
        .collect();
    if app.interface.tray_ban_envoye.as_ref() != Some(&cache_ban) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_ban_etats(app.interface.lang, &etats_ban);
        }
        app.interface.tray_ban_envoye = Some(cache_ban);
    }
}

pub(in crate::app_update) fn sync_historique(app: &mut App) {
    // Mise a jour des sous-menus historique du menu tray (5 derniers
    // medias affiches par ecran actif, lot 4 du chantier tray). Meme
    // motif exact que le bloc ban ci-dessus : recalcul bon marche a
    // chaque frame, comparaison au cache avant tout appel au menu natif.
    let actifs = indices_ecrans_actifs(app.media.monitor_count as usize, |i| {
        app.ecran_utilisable(i)
    });
    let entrees_hist = crate::app_media::etats_historique(
        &actifs,
        &app.historique_state.historique,
        &app.state.favoris,
        &app.config.banned,
    );
    let cache_hist: Vec<(usize, Vec<tray::MediaHistorique>)> = entrees_hist
        .iter()
        .map(|e| (e.ecran, e.medias.clone()))
        .collect();
    if app.historique_state.tray_hist_envoye.as_ref() != Some(&cache_hist) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_historique(app.interface.lang, &entrees_hist);
        }
        app.historique_state.tray_hist_envoye = Some(cache_hist);
    }
}

pub(in crate::app_update) fn sync_favoris(app: &mut App) {
    // Mise a jour des libelles/icones favoris du menu tray (fond courant
    // de chaque ecran actif). Meme motif exact que le bloc ban ci-dessus :
    // recalcul bon marche a chaque frame, comparaison au cache avant tout
    // appel au menu natif.
    let actifs = indices_ecrans_actifs(app.media.monitor_count as usize, |i| {
        app.ecran_utilisable(i)
    });
    let etats_favoris = crate::app_media::etats_favoris_ecrans(
        &actifs,
        &app.media.current_batch,
        &app.state.favoris,
    );
    if app.profils_state.tray_favoris_envoye.as_ref() != Some(&etats_favoris) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_favoris_etats(app.interface.lang, &etats_favoris);
        }
        app.profils_state.tray_favoris_envoye = Some(etats_favoris);
    }
}

pub(in crate::app_update) fn sync_profils(app: &mut App) {
    // Mise a jour du sous-menu Profils (sous-lot 3b). Meme motif exact
    // que le bloc historique ci-dessus : recalcul bon marche a chaque
    // frame, comparaison au cache avant tout appel au menu natif.
    // Contrairement aux blocs seek/ban/historique, ce sous-menu ne
    // depend pas des ecrans actifs.
    let profils_specs = tray::profil_specs(
        app.interface.lang,
        &app.config.profils,
        &app.config.profil_actif,
        app.config.favoris_actif,
    );
    if app.profils_state.tray_profils_envoye.as_ref() != Some(&profils_specs) {
        if let Some(t) = app.interface.tray.as_mut() {
            t.set_profils(
                app.interface.lang,
                &app.config.profils,
                &app.config.profil_actif,
                app.config.favoris_actif,
            );
        }
        app.profils_state.tray_profils_envoye = Some(profils_specs);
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
