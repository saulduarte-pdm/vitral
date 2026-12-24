//! Saisie clavier de l'intervalle dans le pied compact / étendu.
//!
//! La décision (valider / annuler) est pure et testée sans egui.
//! Le widget vit dans ce module pour ne pas grossir `compact.rs`.

use crate::config::MIN_INTERVAL_SECS;
use crate::ds::{largeur_valeur_intervalle, FONT_MONO_SMALL, PASTILLE_INTERVALLE_W};
use crate::i18n::{tr, TrKey};
use crate::App;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui_bas) enum FinSaisie {
    Valider(u64),
    Annuler,
}

/// Parse le brouillon. `"0"` et toute valeur < `min` → `Valider(min)`.
/// Vide / non numérique → `Annuler` (l'appelant resynchronise sur `actuel`).
pub(in crate::ui_bas) fn fin_saisie(brouillon: &str, _actuel: u64, min: u64) -> FinSaisie {
    match brouillon.trim().parse::<u64>() {
        Ok(v) => FinSaisie::Valider(v.max(min)),
        Err(_) => FinSaisie::Annuler,
    }
}

pub(in crate::ui_bas) fn intervalle_apres_delta(actuel: u64, delta: i64) -> u64 {
    (actuel as i64 + delta).max(MIN_INTERVAL_SECS as i64) as u64
}

/// Si une saisie est ouverte : commit le brouillon (parse OK) ou l'ignore (KO),
/// puis applique `delta` sur `interval_secs` persisté.
pub(in crate::ui_bas) fn appliquer_delta_apres_saisie(
    saisie_ouverte: bool,
    brouillon: &str,
    actuel: u64,
    delta: i64,
    min: u64,
) -> (u64, bool) {
    let base = if saisie_ouverte {
        match fin_saisie(brouillon, actuel, min) {
            FinSaisie::Valider(v) => v,
            FinSaisie::Annuler => actuel,
        }
    } else {
        actuel
    };
    (intervalle_apres_delta(base, delta), false)
}

pub(crate) fn bump_interval(app: &mut App, delta: i64) {
    let (v, ouverte) = appliquer_delta_apres_saisie(
        app.interface.saisie_intervalle,
        &app.rotation.interval_input,
        app.config.interval_secs,
        delta,
        MIN_INTERVAL_SECS,
    );
    app.interface.saisie_intervalle = ouverte;
    app.config.interval_secs = v;
    app.rotation.interval_input = v.to_string();
    app.persist();
}

/// Rend la valeur au repos, `None` pendant la saisie.
pub(crate) fn poser_valeur(
    app: &mut App,
    ui: &mut egui::Ui,
    hauteur: f32,
) -> Option<egui::Response> {
    let n = app.config.interval_secs;
    let suffixe = tr(app.interface.lang, TrKey::LabelSecondes);
    if app.interface.saisie_intervalle {
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            app.rotation.interval_input = n.to_string();
            app.interface.saisie_intervalle = false;
            return None;
        }
        let galley_w = ui.fonts(|f| {
            f.layout_no_wrap(
                app.rotation.interval_input.clone(),
                egui::FontId::monospace(FONT_MONO_SMALL),
                egui::Color32::WHITE,
            )
            .size()
            .x
        });
        let field_w = largeur_valeur_intervalle(galley_w).max(PASTILLE_INTERVALLE_W);
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.rotation.interval_input)
                .desired_width(field_w)
                .font(egui::FontId::monospace(FONT_MONO_SMALL))
                .margin(egui::Margin::symmetric(5.0, 0.0))
                .horizontal_align(egui::Align::Center),
        );
        let entree = ui.input(|i| i.key_pressed(egui::Key::Enter));
        if entree || resp.lost_focus() {
            match fin_saisie(&app.rotation.interval_input, n, MIN_INTERVAL_SECS) {
                FinSaisie::Valider(v) => {
                    app.config.interval_secs = v;
                    app.persist();
                }
                FinSaisie::Annuler => {}
            }
            app.rotation.interval_input = app.config.interval_secs.to_string();
            app.interface.saisie_intervalle = false;
        } else if !resp.has_focus() {
            resp.request_focus();
        }
        None
    } else {
        let valeur = format!("{n} {suffixe}");
        let font = egui::FontId::monospace(FONT_MONO_SMALL);
        let couleur = ui.visuals().text_color();
        let galley = ui.fonts(|f| f.layout_no_wrap(valeur.clone(), font, couleur));
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(galley.size().x + 4.0, hauteur),
            egui::Sense::click(),
        );
        let pos = egui::pos2(rect.left() + 2.0, rect.center().y - FONT_MONO_SMALL * 0.5);
        ui.painter().galley(pos, galley, couleur);
        if resp.clicked() {
            app.rotation.interval_input = n.to_string();
            app.interface.saisie_intervalle = true;
        }
        Some(resp)
    }
}

#[cfg(test)]
mod fin_saisie_tests {
    use super::{fin_saisie, FinSaisie};

    #[test]
    fn quarante_cinq_valide() {
        assert_eq!(fin_saisie("45", 300, 1), FinSaisie::Valider(45));
    }

    #[test]
    fn zero_clamp_au_plancher() {
        assert_eq!(fin_saisie("0", 300, 1), FinSaisie::Valider(1));
    }

    #[test]
    fn lettres_annulent() {
        assert_eq!(fin_saisie("abc", 300, 1), FinSaisie::Annuler);
    }

    #[test]
    fn vide_annule() {
        assert_eq!(fin_saisie("", 12, 1), FinSaisie::Annuler);
    }

    #[test]
    fn espaces_autour_d_un_nombre() {
        assert_eq!(fin_saisie("  8  ", 300, 1), FinSaisie::Valider(8));
    }
}

#[cfg(test)]
mod bump_pendant_saisie_tests {
    use super::appliquer_delta_apres_saisie;

    #[test]
    fn plus_pendant_saisie_valide_commit_puis_bump() {
        let (v, ouverte) = appliquer_delta_apres_saisie(true, "12", 300, 1, 1);
        assert_eq!(v, 13);
        assert!(!ouverte);
    }

    #[test]
    fn plus_pendant_saisie_invalide_ignore_le_brouillon() {
        let (v, ouverte) = appliquer_delta_apres_saisie(true, "abc", 300, 1, 1);
        assert_eq!(v, 301);
        assert!(!ouverte);
    }

    #[test]
    fn plus_sans_saisie_bump_seulement() {
        let (v, ouverte) = appliquer_delta_apres_saisie(false, "999", 10, -1, 1);
        assert_eq!(v, 9);
        assert!(!ouverte);
    }
}

#[cfg(test)]
mod encombrement_tests {
    use crate::ds::{largeur_valeur_intervalle, COMPACT_W, PASTILLE_INTERVALLE_W};

    #[test]
    fn champ_intervalle_a_une_largeur_minimale_cliquable() {
        assert_eq!(largeur_valeur_intervalle(0.0), PASTILLE_INTERVALLE_W);
        const { assert!(PASTILLE_INTERVALLE_W >= 38.0) };
        const { assert!(COMPACT_W >= 480.0) };
    }
}
