//! Etape "mise_en_page" du cycle : dispatch du rendu des panneaux et
//! auto-resize/ancrage de la fenetre.

use crate::ds::{
    COMPACT_PADDING_H, COMPACT_W, PARAMS_MIN_W, REVIEW_W, TRAY_MARGIN, WINDOW_MIN_H, WINDOW_MIN_W,
};
use crate::window::{
    ancrage_atteint, centre_physique, clamp_pos_to_work_area, compensation_ancrage,
    pos_preserving_bottom_right, predicted_outer_size, rect_en_logique, tray_anchor_pos,
    tray_anchor_pos_from_rect, work_area_rect, work_area_rect_pour_point, work_area_rect_tray,
    TRAY_ANCHOR_MAX_FRAMES,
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
    let work_area = ctx
        .input(|i| i.viewport().outer_rect)
        .map_or_else(work_area_rect, |outer| {
            let (x, y) = centre_physique(outer, ppp_courant);
            work_area_rect_pour_point(x, y)
        });

    if app.interface.show_settings {
        app.ui_page_parametres(ctx);
    } else {
        app.ui_panneau_bas(ctx);
        app.ui_panneau_central(ctx, work_area, title_bar_h);
    }

    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if !app.interface.hidden && !is_maximized {
        let ppp = ctx.pixels_per_point();
        let bordure = compensation_ancrage(ppp);
        let (work_left, work_top, work_right, work_bottom) = rect_en_logique(work_area, ppp);
        let work_h = (work_bottom - work_top) as f32;
        // max_h = zone de travail - barre de titre - marges : garantit que la
        // fenetre (inner + title_bar) tient dans la zone et que l'ancrage tray
        // ne produit pas de position negative.
        let max_h = (work_h - title_bar_h - TRAY_MARGIN * 2.0).max(WINDOW_MIN_H);
        // Revue ouverte : la fenetre s'ajuste a la ligne la plus longue de
        // la revue (review_needed_w, mesuree au rendu), entre la largeur du
        // mode et REVIEW_W bornee a la zone de travail -- lisible sans
        // redimensionnement manuel ni espace vide superflu.
        let work_w = (work_right - work_left) as f32;
        let largeur = |base: f32| {
            if app.review_state.review.is_some() {
                let cap = REVIEW_W.min(work_w - TRAY_MARGIN * 2.0).max(base);
                app.review_state
                    .review_needed_w
                    .map_or(cap, |w| w.clamp(base, cap))
            } else {
                base
            }
        };
        // Largeur contextuelle de la page Parametres (Phase 9, audit du
        // 2026-08-17) : carte Profils et lignes Raccourcis ont besoin de
        // plus de largeur que COMPACT_W/WINDOW_MIN_W ne leur en laissent.
        // Plancher applique uniquement sur la largeur, jamais sur la
        // hauteur ni sur COMPACT_W/WINDOW_MIN_W eux-memes.
        let base_compact = if app.interface.show_settings {
            COMPACT_W.max(PARAMS_MIN_W)
        } else {
            COMPACT_W
        };
        let base_etendu = if app.interface.show_settings {
            WINDOW_MIN_W.max(PARAMS_MIN_W)
        } else {
            WINDOW_MIN_W
        };
        let desired = if app.config.compact {
            // Mode compact : la fenetre se retracte a la hauteur reellement
            // occupee par les deux panels (central + bas) plus les marges.
            let compact_h =
                (app.interface.central_used_h + app.interface.bottom_used_h + COMPACT_PADDING_H)
                    .min(max_h)
                    .max(WINDOW_MIN_H);
            egui::vec2(largeur(base_compact), compact_h)
        } else {
            // Mode etendu : du HAUT au BAS de la zone de travail (retour
            // utilisateur 2026-07-19), quel que soit le nombre de dossiers.
            // inner = zone - barre de titre + compensation de bordure :
            // l'ancrage bas-droite (bas visible 2-3 px en dedans, valide au
            // point 11) remonte alors la barre de titre exactement au bord
            // haut. `desired` etant constant d'une frame a l'autre, un
            // redimensionnement manuel n'est pas combattu.
            let etendu_h = (work_h - title_bar_h + bordure).max(WINDOW_MIN_H);
            egui::vec2(largeur(base_etendu), etendu_h)
        };
        let size_stable = Some(desired) == app.interface.last_auto_size;
        if !size_stable {
            let (outer, inner) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));
            if !app.interface.wants_clamp {
                // Debut d'une sequence de resize : memorise le coin
                // bas-droit actuel, il sera restitue une fois la taille
                // stabilisee.
                app.interface.clamp_anchor_br = outer.map(|r| r.max);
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
            let pos = if app.interface.wants_tray_anchor {
                // Rectangle d'ancrage tray calcule seulement ici : c'est le
                // seul chemin (avec `tray_anchor_pos` plus bas) qui en a
                // besoin, pas question de faire cet appel systeme a
                // chaque frame de la boucle idle.
                let (_, _, tray_right, tray_bottom) = rect_en_logique(work_area_rect_tray(), ppp);
                Some(tray_anchor_pos_from_rect(
                    tray_right,
                    tray_bottom,
                    predicted,
                    bordure,
                ))
            } else {
                outer.map(|o| {
                    clamp_pos_to_work_area(
                        work_left,
                        work_top,
                        work_right,
                        work_bottom,
                        predicted,
                        pos_preserving_bottom_right(
                            egui::Rect::from_min_size(o.min, predicted),
                            app.interface.clamp_anchor_br,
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
            let pos = tray_anchor_pos(ctx);
            let outer_min = ctx.input(|i| i.viewport().outer_rect).map(|r| r.min);
            if ancrage_atteint(outer_min, pos)
                || app.interface.tray_anchor_frames >= TRAY_ANCHOR_MAX_FRAMES
            {
                app.interface.wants_tray_anchor = false;
                app.interface.wants_clamp = false;
                app.interface.clamp_anchor_br = None;
                app.interface.tray_anchor_frames = 0;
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
                let pos = clamp_pos_to_work_area(
                    work_left,
                    work_top,
                    work_right,
                    work_bottom,
                    outer.size(),
                    pos_preserving_bottom_right(outer, app.interface.clamp_anchor_br),
                    bordure,
                );
                if pos != outer.min {
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                }
            }
            app.interface.clamp_anchor_br = None;
        }
    }
}
