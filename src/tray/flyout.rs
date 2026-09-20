//! Flyout egui au clic gauche sur l'icone tray (P2-5).
//!
//! Fenetre borderless secondaire, ancree sous l'icone de la zone de
//! notification. Reprend le contenu des sous-menus tray par ecran (lot P2-1)
//! via `specs_sous_menus_ecrans`, sans dupliquer la logique de calcul.

use egui::{Pos2, Vec2, ViewportBuilder, ViewportId};

use crate::i18n::Lang;
use crate::window::{clamp_pos_to_work_area, rect_en_logique, work_area_rect_pour_point};

use super::{specs_sous_menus_ecrans, ActionEcran, EtatEcran};

/// Largeur fixe du flyout (spec P2-5).
pub(crate) const FLYOUT_LARGEUR: f32 = 300.0;
/// Hauteur minimale du flyout.
pub(crate) const FLYOUT_HAUTEUR_MIN: f32 = 200.0;
/// Hauteur maximale avant scroll interne.
pub(crate) const FLYOUT_HAUTEUR_MAX: f32 = 520.0;

/// Identifiant stable du viewport flyout.
pub(crate) fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("vitral_tray_flyout")
}

/// Position logique du coin haut-gauche du flyout, ancre au clic tray
/// (coin bas-droit du panneau sur le curseur, comme un menu contextuel).
pub(crate) fn position_flyout(x_physique: i32, y_physique: i32, taille: Vec2, ppp: f32) -> Pos2 {
    let zone = work_area_rect_pour_point(x_physique, y_physique);
    let (work_left, work_top, work_right, work_bottom) = rect_en_logique(zone, ppp);
    let ancre_x = x_physique as f32 / ppp;
    let ancre_y = y_physique as f32 / ppp;
    let pos = Pos2::new(ancre_x - taille.x, ancre_y - taille.y);
    clamp_pos_to_work_area(
        work_left,
        work_top,
        work_right,
        work_bottom,
        taille,
        pos,
        0.0,
    )
}

/// Estime la hauteur inner du flyout a partir du contenu.
pub(crate) fn hauteur_flyout(etats: &[EtatEcran], lang: Lang) -> f32 {
    let specs = specs_sous_menus_ecrans(lang, etats);
    let mut lignes = 0usize;
    for (spec, etat) in specs.iter().zip(etats.iter()) {
        lignes += 1; // titre ecran
        if !etat.nom.is_empty() {
            lignes += 1; // fond courant
        }
        lignes += spec.items.len();
        lignes += 1; // separateur
    }
    let h = 12.0 + lignes as f32 * 22.0;
    h.clamp(FLYOUT_HAUTEUR_MIN, FLYOUT_HAUTEUR_MAX)
}

/// Action declenchee par un item du flyout, ou fermeture demandee.
pub(crate) enum ResultatFlyout {
    Fermer,
    Action { ecran: usize, action: ActionEcran },
}

/// Vrai si un clic a eu lieu dans ce viewport mais hors de sa zone outer
/// (bord transparent ou marge). Les clics sur le bureau sont couverts par
/// `perte_focus`.
pub(crate) fn clic_exterieur(ctx: &egui::Context) -> bool {
    ctx.input(|i| {
        let outer = i.viewport().outer_rect;
        i.events.iter().any(|ev| {
            matches!(
                ev,
                egui::Event::PointerButton {
                    pos,
                    pressed: true,
                    ..
                } if outer.is_none_or(|r| !r.contains(*pos))
            )
        })
    })
}

/// Vrai quand le flyout n'a plus le focus (clic sur le bureau ou une autre
/// fenetre native). Ignore la premiere frame d'ouverture.
pub(crate) fn perte_focus(ctx: &egui::Context, frames_ouvert: u8) -> bool {
    frames_ouvert > 1 && ctx.input(|i| i.viewport().focused == Some(false))
}

/// Dessine le contenu du flyout. Renvoie `Some(action)` si l'utilisateur a
/// clique un item, `Fermer` si Echap ou clic hors zone.
pub(crate) fn dessiner_contenu(
    ctx: &egui::Context,
    lang: Lang,
    etats: &[EtatEcran],
    frames_ouvert: u8,
) -> Option<ResultatFlyout> {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return Some(ResultatFlyout::Fermer);
    }
    if clic_exterieur(ctx) || perte_focus(ctx, frames_ouvert) {
        return Some(ResultatFlyout::Fermer);
    }

    let specs = specs_sous_menus_ecrans(lang, etats);
    let mut action: Option<ResultatFlyout> = None;

    egui::CentralPanel::default()
        .frame(
            egui::Frame::window(&ctx.style())
                .inner_margin(egui::Margin::same(8.0))
                .rounding(egui::Rounding::same(4.0)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    for (spec, etat) in specs.iter().zip(etats.iter()) {
                        ui.label(egui::RichText::new(&spec.titre).strong().size(13.0));
                        if etat.nom.is_empty() {
                            ui.label(
                                egui::RichText::new("—")
                                    .italics()
                                    .color(ui.visuals().weak_text_color()),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new(&etat.nom)
                                    .size(12.0)
                                    .color(ui.visuals().weak_text_color()),
                            );
                        }
                        let actif = !etat.nom.is_empty();
                        for item in &spec.items {
                            if ui
                                .add_enabled(actif, egui::Button::new(&item.libelle))
                                .clicked()
                            {
                                action = Some(ResultatFlyout::Action {
                                    ecran: spec.ecran,
                                    action: item.action.clone(),
                                });
                            }
                        }
                        ui.separator();
                    }
                });
        });

    action
}

/// Construit le `ViewportBuilder` du flyout pour la frame courante.
pub(crate) fn viewport_builder(
    x_physique: i32,
    y_physique: i32,
    etats: &[EtatEcran],
    lang: Lang,
    ppp: f32,
) -> ViewportBuilder {
    let taille = Vec2::new(FLYOUT_LARGEUR, hauteur_flyout(etats, lang));
    let pos = position_flyout(x_physique, y_physique, taille, ppp);
    ViewportBuilder::default()
        .with_title(crate::APP_NAME)
        .with_decorations(false)
        .with_resizable(false)
        .with_inner_size(taille)
        .with_position(pos)
        .with_always_on_top()
        .with_taskbar(false)
        .with_active(true)
}

#[cfg(test)]
mod tests {
    use super::{hauteur_flyout, position_flyout, FLYOUT_HAUTEUR_MIN, FLYOUT_LARGEUR};

    use crate::i18n::Lang;
    use crate::tray::EtatEcran;
    use crate::window::{clamp_pos_to_work_area, rect_en_logique, work_area_rect_pour_point};

    #[test]
    fn position_ancre_coin_bas_droit_puis_clamp_zone_travail() {
        let taille = egui::vec2(FLYOUT_LARGEUR, FLYOUT_HAUTEUR_MIN);
        let x_physique = 1920;
        let y_physique = 1080;
        let ppp = 1.0;
        let pos = position_flyout(x_physique, y_physique, taille, ppp);
        // Ne pas figer 1920 px de large : la CI Windows est souvent 1024
        // (1620 vs 724 = 1024 - FLYOUT_LARGEUR).
        let zone = work_area_rect_pour_point(x_physique, y_physique);
        let (work_left, work_top, work_right, work_bottom) = rect_en_logique(zone, ppp);
        let attendu = clamp_pos_to_work_area(
            work_left,
            work_top,
            work_right,
            work_bottom,
            taille,
            egui::pos2(
                x_physique as f32 / ppp - taille.x,
                y_physique as f32 / ppp - taille.y,
            ),
            0.0,
        );
        assert_eq!(pos, attendu);
        assert!(pos.y <= work_bottom as f32 - FLYOUT_HAUTEUR_MIN);
    }

    #[test]
    fn hauteur_minimale_respectee_sans_ecran() {
        assert_eq!(hauteur_flyout(&[], Lang::Fr), FLYOUT_HAUTEUR_MIN);
    }

    #[test]
    fn hauteur_croit_avec_un_ecran_video() {
        let etats = vec![EtatEcran {
            ecran: 0,
            nom: "clip.mp4".to_owned(),
            deja_banni: false,
            deja_favori: false,
            est_video: true,
            plus10_possible: true,
        }];
        assert!(hauteur_flyout(&etats, Lang::Fr) > FLYOUT_HAUTEUR_MIN);
    }
}
