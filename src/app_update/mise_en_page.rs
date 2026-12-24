//! Etape "mise_en_page" du cycle : dispatch du rendu des panneaux et
//! auto-resize/ancrage de la fenetre.

use crate::ds::{
    fenetre_en_gabarit_etendu, largeur_fenetre_console, COMPACT_PADDING_H, MODERNE_COMPACT_W,
    REVIEW_W, TRAY_MARGIN, WINDOW_MIN_H,
};
use crate::window::{
    ancrage_atteint, centre_a_bouge, centre_physique, coin_preserve, compensation_ancrage,
    consommer_demande_foreground_apres_tray, demander_foreground, pos_depuis_coin_opt,
    pos_si_hors_zone_selon_accrochage, position_ancrage, predicted_outer_size, rect_en_logique,
    tranche_systeme, work_area_rect, work_area_rect_pour_moniteur, work_area_rect_pour_point,
    work_area_rect_tray, zone_travail_pour_placement, TrancheBarre, TRAY_ANCHOR_MAX_FRAMES,
};
use crate::App;

pub(in crate::app_update) fn executer(app: &mut App, ctx: &egui::Context) {
    #[cfg(test)]
    super::tests_support::trace_etape("mise_en_page");

    // Barre de titre : outer - inner. Fallback 32 px si viewports pas encore remplis.
    let title_bar_h = ctx.input(|i| {
        i.viewport()
            .outer_rect
            .zip(i.viewport().inner_rect)
            .map(|(o, r)| (o.height() - r.height()).max(0.0))
            .unwrap_or(32.0)
    });

    // Mise a jour du cache des compteurs vues/total si necessaire.
    // Fait avant les panneaux pour eviter un emprunt mutable pendant les closures UI.
    if app.media.folder_infos_dirty {
        app.rebuild_folder_infos();
    }

    // Zone de travail de l'ecran qui porte la FENETRE (pas forcement le
    // primaire) : recherchee via le centre physique du rectangle outer
    // courant, pour que la fenetre deplacee par l'utilisateur sur un
    // ecran secondaire y reste lors des auto-resize (list_max_h et
    // clamp). Sans outer_rect mesure (viewport pas encore rempli), on
    // retombe sur la zone de travail primaire.
    let ppp_courant = ctx.pixels_per_point();
    let (centre_opt, zone_courante) = ctx.input(|i| i.viewport().outer_rect).map_or_else(
        || (None, work_area_rect()),
        |outer| {
            let (x, y) = centre_physique(outer, ppp_courant);
            (Some((x, y)), work_area_rect_pour_point(x, y))
        },
    );
    if let Some((x, y)) = centre_opt {
        if centre_a_bouge(app.interface.dernier_centre_physique, (x, y), 8) {
            crate::diag::log(&format!(
                "dpi compact ppp={ppp_courant} centre={x},{y} work_area=({},{},{},{}) inner={:?} outer={:?} compact={}",
                zone_courante.left,
                zone_courante.top,
                zone_courante.right,
                zone_courante.bottom,
                ctx.input(|i| i.viewport().inner_rect.map(|r| r.size())),
                ctx.input(|i| i.viewport().outer_rect.map(|r| r.size())),
                app.config.compact,
            ));
            app.interface.dernier_centre_physique = Some((x, y));
        }
    }
    let zone_pin = app.config.ecran_fenetre.and_then(|i| {
        crate::wallpaper::monitor_rect(&app.media.dw, i as u32)
            .ok()
            .map(work_area_rect_pour_moniteur)
    });
    let work_area = zone_travail_pour_placement(app.config.ecran_fenetre, zone_pin, zone_courante);

    // Largeur necessaire a la revue : remise a zero AVANT le rendu, puis
    // max-accumulee ligne par ligne par `ui_bas::revue::poser` -- et par lui
    // seul. Reinitialiser ici plutot que dans la revue est ce qui rend la
    // mesure honnete : si la revue n'est pas dessinee cette frame (page
    // Parametres, etat sans dossier, aucun ecran actif), la valeur reste None
    // et la fenetre ne s'elargit pas. C'est la correction de l'elargissement
    // fantome : `review.is_some()` suffisait a etirer une console qui ne
    // montrait rien.
    app.review_state.review_needed_w = None;

    if app.interface.show_settings {
        app.ui_page_parametres(ctx);
    } else if app.moderne() {
        let h = hauteur_max(work_area, ctx.pixels_per_point(), title_bar_h);
        app.ui_moderne(ctx, h);
    } else if app.config.compact {
        app.ui_panneau_bas(ctx);
        app.interface.central_used_h = 0.0;
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |_| {});
    } else {
        app.ui_panneau_bas(ctx);
        app.ui_panneau_etendu_central(ctx);
    }

    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if !app.interface.hidden && !is_maximized {
        let ppp = ctx.pixels_per_point();
        let bordure = compensation_ancrage(ppp);
        let (work_left, work_top, work_right, work_bottom) = rect_en_logique(work_area, ppp);
        let accrocher = app.config.accrocher_barre;
        let tranche = if accrocher {
            tranche_systeme()
        } else {
            TrancheBarre::Bas
        };
        let work_h = (work_bottom - work_top) as f32;
        let max_h = hauteur_max(work_area, ppp, title_bar_h);
        // Revue dessinee : la fenetre s'ajuste a sa ligne la plus longue.
        // Voir `largeur_avec_revue` pour la regle complete.
        let work_w = (work_right - work_left) as f32;
        let largeur =
            |base: f32| largeur_avec_revue(base, app.review_state.review_needed_w, work_w);
        // Largeur / hauteur Parametres : meme gabarit que l'etendu, y compris
        // ouverts depuis le compact (sinon mini-fenetre a la hauteur du pied).
        let base = if app.moderne() && app.config.compact && !app.interface.show_settings {
            MODERNE_COMPACT_W
        } else {
            largeur_fenetre_console(app.config.compact, app.interface.show_settings)
        };
        let desired = if !fenetre_en_gabarit_etendu(app.config.compact, app.interface.show_settings)
        {
            // Mode compact : hauteur au contenu (maquette 480×322 y compris
            // barre de titre native ~30 px). Auto-size, pas de hauteur fixe :
            // l'état vide (1d) et 1 ou 2 puits ne font pas la même hauteur.
            let compact_h =
                (app.interface.central_used_h + app.interface.bottom_used_h + COMPACT_PADDING_H)
                    .min(max_h)
                    .max(WINDOW_MIN_H);
            egui::vec2(largeur(base), compact_h)
        } else {
            // Mode etendu : du HAUT au BAS de la zone de travail (retour
            // utilisateur 2026-07-19), quel que soit le nombre de dossiers.
            // inner = zone - barre de titre + compensation de bordure :
            // l'ancrage bas-droite (bas visible 2-3 px en dedans, valide au
            // point 11) remonte alors la barre de titre exactement au bord
            // haut. `desired` etant constant d'une frame a l'autre, un
            // redimensionnement manuel n'est pas combattu.
            let etendu_h = (work_h - title_bar_h + bordure).max(WINDOW_MIN_H);
            egui::vec2(largeur(base), etendu_h)
        };
        let size_stable = Some(desired) == app.interface.last_auto_size;
        if !size_stable {
            let (outer, inner) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));
            if !app.interface.wants_clamp {
                // Debut d'une sequence de resize : memorise le coin qui doit
                // rester en place (bas-droit, ou la tranche de la barre).
                app.interface.clamp_anchor_br = outer.map(|r| coin_preserve(r, accrocher, tranche));
                app.interface.wants_clamp = true;
            }
            // Position PREDITE envoyee dans la MEME frame que le resize
            // (taille outer estimee = inner desiree + decorations
            // mesurees) : la fenetre bouge en un seul mouvement au lieu
            // de deux (resize a la frame N, repositionnement a la frame
            // N+1, visiblement saccade). Les branches de stabilisation
            // ci-dessous restent comme correctif si la prediction differe
            // du resultat reel (arrondi DPI, contraintes de l'OS).
            let predicted = predicted_outer_size(desired, outer, inner, title_bar_h);
            let pin_actif = app.config.ecran_fenetre.is_some();
            let pos = if app.interface.wants_tray_anchor || pin_actif {
                // Pin : écran choisi. Sinon : écran du tray. Le coin suit la
                // barre si l'accrochage est coché.
                let zone_ancrage = if pin_actif {
                    work_area
                } else {
                    work_area_rect_tray()
                };
                let (zl, zt, zr, zb) = rect_en_logique(zone_ancrage, ppp);
                Some(position_ancrage(
                    accrocher, tranche, zl, zt, zr, zb, predicted, bordure,
                ))
            } else {
                outer.map(|o| {
                    pos_si_hors_zone_selon_accrochage(
                        accrocher,
                        tranche,
                        work_left,
                        work_top,
                        work_right,
                        work_bottom,
                        predicted,
                        pos_depuis_coin_opt(
                            o.min,
                            predicted,
                            app.interface.clamp_anchor_br,
                            accrocher,
                            tranche,
                        ),
                        bordure,
                    )
                })
            };
            if let Some(pos) = pos {
                if outer.is_none_or(|o| pos != o.min) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(desired));
            app.interface.last_auto_size = Some(desired);
        } else if app.interface.wants_tray_anchor {
            // Taille stabilisee : outer_rect reflete la vraie hauteur finale.
            // On peut maintenant placer la fenetre avec precision. Le flag
            // n'est rendu que lorsque la position OBSERVEE atteint la cible
            // (voir `ancrage_atteint`) : le consommer des le premier envoi
            // laissait une course ou un changement tardif de `desired`
            // (mesure reelle de la barre de titre remplacant le fallback,
            // hauteurs compactes ou logo stabilises apres coup) re-entrait
            // dans la branche clamp avec un outer_rect encore a la position
            // d'avant l'ancrage, et la restaurait -- la fenetre repartait
            // la ou l'utilisateur l'avait laissee au lieu du coin bas-droit.
            let win_size = ctx
                .input(|i| i.viewport().outer_rect.map(|r| r.size()))
                .unwrap_or(egui::vec2(crate::ds::WINDOW_MIN_W, crate::ds::WINDOW_MIN_H));
            let pos = if app.config.ecran_fenetre.is_some() {
                position_ancrage(
                    accrocher,
                    tranche,
                    work_left,
                    work_top,
                    work_right,
                    work_bottom,
                    win_size,
                    bordure,
                )
            } else {
                let (zl, zt, zr, zb) = rect_en_logique(work_area_rect_tray(), ppp);
                position_ancrage(accrocher, tranche, zl, zt, zr, zb, win_size, bordure)
            };
            let outer_min = ctx.input(|i| i.viewport().outer_rect).map(|r| r.min);
            let ancrage_termine = ancrage_atteint(outer_min, pos)
                || app.interface.tray_anchor_frames >= TRAY_ANCHOR_MAX_FRAMES;
            if ancrage_termine {
                app.interface.wants_tray_anchor = false;
                app.interface.wants_clamp = false;
                app.interface.clamp_anchor_br = None;
                app.interface.tray_anchor_frames = 0;
                if consommer_demande_foreground_apres_tray(
                    &mut app.interface.wants_foreground_apres_tray,
                    true,
                ) {
                    if let Some(hwnd) = app.interface.hwnd {
                        demander_foreground(hwnd);
                    }
                }
            } else {
                app.interface.tray_anchor_frames =
                    app.interface.tray_anchor_frames.saturating_add(1);
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                // Une frame supplementaire pour verifier que la position a pris.
                ctx.request_repaint();
            }
        } else if app.interface.wants_clamp {
            // Auto-resize stabilise (ex : section depliee ou repliee en
            // mode compact, revue ouverte ou fermee) : restitue le coin
            // bas-droit memorise (la fenetre grandit et retrecit par le
            // haut et par la gauche) puis clampe dans la zone de travail.
            app.interface.wants_clamp = false;
            if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                let pos = if app.config.ecran_fenetre.is_some() {
                    position_ancrage(
                        accrocher,
                        tranche,
                        work_left,
                        work_top,
                        work_right,
                        work_bottom,
                        outer.size(),
                        bordure,
                    )
                } else {
                    pos_si_hors_zone_selon_accrochage(
                        accrocher,
                        tranche,
                        work_left,
                        work_top,
                        work_right,
                        work_bottom,
                        outer.size(),
                        pos_depuis_coin_opt(
                            outer.min,
                            outer.size(),
                            app.interface.clamp_anchor_br,
                            accrocher,
                            tranche,
                        ),
                        bordure,
                    )
                };
                if pos != outer.min {
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                }
            }
            app.interface.clamp_anchor_br = None;
        }
    }
}

/// Hauteur interieure maximale : zone de travail - barre de titre - marges.
/// Garantit que la fenetre (inner + barre de titre) tient dans la zone et que
/// l'ancrage tray ne produit pas de position negative.
fn hauteur_max(zone: windows::Win32::Foundation::RECT, ppp: f32, title_bar_h: f32) -> f32 {
    let (_, haut, _, bas) = rect_en_logique(zone, ppp);
    ((bas - haut) as f32 - title_bar_h - TRAY_MARGIN * 2.0).max(WINDOW_MIN_H)
}

/// Largeur interieure a demander pour la fenetre : `base` est la largeur du
/// mode (compact 480, etendu / Parametres 760).
///
/// `revue_mesuree` est la largeur de la ligne la plus longue de la revue,
/// mesuree PENDANT le rendu de la frame courante ; `None` signifie que la
/// revue n'a rien dessine cette frame. Dans ce cas la fenetre garde la
/// largeur de son mode : une revue ouverte mais non rendue (page Parametres,
/// aucun dossier, aucun ecran actif) n'etire plus une console vide, et la
/// premiere frame apres l'ouverture ne bondit plus a `REVIEW_W` en attendant
/// la mesure.
///
/// Quand la mesure existe, elle est bornee entre `base` et `REVIEW_W`, cette
/// derniere ramenee a la zone de travail : jamais plus etroit que le mode,
/// jamais plus large que l'ecran.
fn largeur_avec_revue(base: f32, revue_mesuree: Option<f32>, work_w: f32) -> f32 {
    match revue_mesuree {
        Some(w) => {
            let cap = REVIEW_W.min(work_w - TRAY_MARGIN * 2.0).max(base);
            w.clamp(base, cap)
        }
        None => base,
    }
}

#[cfg(test)]
mod tests_largeur_revue {
    use super::largeur_avec_revue;
    use crate::ds::REVIEW_W;

    /// Zone de travail large : le plafond vaut REVIEW_W, pas l'ecran.
    const WORK_W: f32 = 2560.0;

    #[test]
    fn revue_non_dessinee_ne_change_pas_la_largeur_du_mode() {
        assert_eq!(largeur_avec_revue(480.0, None, WORK_W), 480.0);
        assert_eq!(largeur_avec_revue(760.0, None, WORK_W), 760.0);
    }

    #[test]
    fn mesure_plus_etroite_que_le_mode_ne_retrecit_pas_la_fenetre() {
        assert_eq!(largeur_avec_revue(480.0, Some(300.0), WORK_W), 480.0);
    }

    #[test]
    fn mesure_intermediaire_est_appliquee_telle_quelle() {
        assert_eq!(largeur_avec_revue(480.0, Some(620.0), WORK_W), 620.0);
    }

    #[test]
    fn mesure_geante_est_bornee_a_review_w() {
        assert_eq!(largeur_avec_revue(480.0, Some(5000.0), WORK_W), REVIEW_W);
    }

    #[test]
    fn ecran_etroit_borne_sous_review_w_sans_passer_sous_le_mode() {
        // Zone de travail 600 : plafond 600 - 2*8 = 584.
        assert_eq!(largeur_avec_revue(480.0, Some(5000.0), 600.0), 584.0);
        // Meme ecran etroit, mode etendu 760 : on ne descend pas sous le mode.
        assert_eq!(largeur_avec_revue(760.0, Some(5000.0), 600.0), 760.0);
    }
}
