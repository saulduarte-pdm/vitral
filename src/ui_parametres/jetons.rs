//! Editeur des sept jetons de couleur (bouton « Apercu des couleurs » de la
//! bande THEME).
//!
//! Deplie la table des jetons DANS la page Parametres -- aucune quatrieme
//! fenetre (maquette Claude Design, section 3a). Toute modification d'une
//! pastille ecrit l'habillage manuel (`config.palette_perso`) et bascule
//! `sombre_variante` sur `Perso` : l'ecran se repeint aussitot avec la
//! nouvelle couleur. Revenir a Graphite ou Ardoise depuis la bande THEME
//! suffit a annuler l'essai, les jetons manuels restant en reserve.

use crate::config::{PalettePerso, SombreVariante};
use crate::ds::*;
use crate::i18n::{tr, Lang, TrKey};
use crate::App;

/// Nombre de jetons d'un habillage. Sert de garde : ajouter un jeton a
/// `PalettePerso` sans completer `NOMS`, `champ` et `usage` casse la
/// compilation ou l'assertion de coherence du test.
pub(in crate::ui_parametres) const N_JETONS: usize = 7;

/// Noms des jetons, dans l'ordre de la maquette. Non traduits : ce sont les
/// identifiants du design system, pas des libelles d'interface.
const NOMS: [&str; N_JETONS] = [
    "bg",
    "surface",
    "hairline",
    "ink",
    "ink-muted",
    "oxide",
    "oxide-dim",
];

/// Largeur de la colonne « nom du jeton » (le plus long : `ink-muted`).
const COL_NOM_W: f32 = 84.0;
/// Largeur de la colonne « valeur » (sept caracteres mono : `#RRGGBB`).
const COL_HEX_W: f32 = 72.0;

/// Acces mutable au champ hex du i-eme jeton. Un `match` exhaustif plutot
/// qu'un tableau : `PalettePerso` est une structure nommee, pas un vecteur,
/// et ses champs doivent le rester (serde, lisibilite du JSON persiste).
fn champ(p: &mut PalettePerso, i: usize) -> &mut String {
    match i {
        0 => &mut p.bg,
        1 => &mut p.surface,
        2 => &mut p.hairline,
        3 => &mut p.ink,
        4 => &mut p.ink_muted,
        5 => &mut p.oxide,
        _ => &mut p.oxide_dim,
    }
}

/// Libelle d'usage du i-eme jeton (colonne de droite de la maquette).
fn usage(lang: Lang, i: usize) -> &'static str {
    let key = match i {
        0 => TrKey::JetonUsageBg,
        1 => TrKey::JetonUsageSurface,
        2 => TrKey::JetonUsageHairline,
        3 => TrKey::JetonUsageInk,
        4 => TrKey::JetonUsageInkMuted,
        5 => TrKey::JetonUsageOxide,
        _ => TrKey::JetonUsageOxideDim,
    };
    tr(lang, key)
}

/// Pose l'editeur. Le separateur de section qui le precede reste a la charge
/// du parent, comme pour les autres bandes de la page.
pub(in crate::ui_parametres) fn poser(app: &mut App, ui: &mut egui::Ui) {
    let lang = app.interface.lang;
    // Point de depart : l'habillage manuel s'il existe, sinon les couleurs
    // actuellement a l'ecran -- l'utilisateur part de ce qu'il voit.
    let base = Palette::depuis_config(&app.config, ui.visuals().dark_mode);
    let mut perso = app
        .config
        .palette_perso
        .clone()
        .unwrap_or_else(|| base.vers_perso());
    let mut modifie = false;
    let mut fermer = false;

    bande_section(ui, tr(lang, TrKey::TitreEditeurJetons), |ui| {
        for (i, nom) in NOMS.iter().enumerate() {
            let hexa = champ(&mut perso, i).clone();
            // Hex illisible (fichier edite a la main) : on retombe sur le fond
            // plutot que de paniquer ; la premiere edition le reecrira propre.
            let mut couleur = parse_hex(&hexa).unwrap_or(base.bg);
            ui.horizontal(|ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                ui.add_sized(
                    [COL_NOM_W, ACTION_BTN_H],
                    egui::Label::new(egui::RichText::new(*nom).size(FONT_MONO_SMALL).monospace()),
                );
                ui.add_sized(
                    [COL_HEX_W, ACTION_BTN_H],
                    egui::Label::new(
                        egui::RichText::new(&hexa)
                            .size(FONT_MONO_SMALL)
                            .monospace()
                            .color(ui.visuals().weak_text_color()),
                    ),
                );
                if ui.color_edit_button_srgba(&mut couleur).changed() {
                    *champ(&mut perso, i) = hex(couleur);
                    modifie = true;
                }
                ui.label(
                    egui::RichText::new(usage(lang, i))
                        .size(FONT_UI_SMALL)
                        .color(ui.visuals().weak_text_color()),
                );
            });
        }
        ui.add_space(SPACING_XS);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if bouton_action(ui, tr(lang, TrKey::BtnFermer), false).clicked() {
                    fermer = true;
                }
            });
        });
    });

    if modifie {
        app.config.palette_perso = Some(perso);
        app.config.sombre_variante = SombreVariante::Perso;
        app.persist();
    }
    if fermer {
        app.interface.jetons_ouverts = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perso_temoin() -> PalettePerso {
        Palette::graphite().vers_perso()
    }

    #[test]
    fn champ_couvre_les_sept_jetons_sans_doublon() {
        // Chaque indice doit viser un champ DIFFERENT : un `match` mal ecrit
        // (deux bras vers le meme champ) rendrait deux pastilles solidaires.
        let mut p = perso_temoin();
        for i in 0..N_JETONS {
            *champ(&mut p, i) = format!("#00000{i}");
        }
        let valeurs = [
            p.bg.clone(),
            p.surface.clone(),
            p.hairline.clone(),
            p.ink.clone(),
            p.ink_muted.clone(),
            p.oxide.clone(),
            p.oxide_dim.clone(),
        ];
        for (i, v) in valeurs.iter().enumerate() {
            assert_eq!(v, &format!("#00000{i}"), "jeton {i}");
        }
    }

    #[test]
    fn champ_lit_bien_la_palette_de_depart() {
        let mut p = perso_temoin();
        assert_eq!(champ(&mut p, 0), "#111315");
        assert_eq!(champ(&mut p, 5), "#D8624A");
        assert_eq!(champ(&mut p, 6), "#2B1C19");
    }

    #[test]
    fn les_sept_noms_sont_distincts_et_non_vides() {
        for (i, n) in NOMS.iter().enumerate() {
            assert!(!n.is_empty(), "jeton {i}");
            assert_eq!(NOMS.iter().filter(|m| *m == n).count(), 1, "{n} en double");
        }
    }

    #[test]
    fn chaque_jeton_a_un_usage_traduit_et_distinct() {
        for lang in Lang::TOUTES.iter().copied() {
            let usages: Vec<&str> = (0..N_JETONS).map(|i| usage(lang, i)).collect();
            for (i, u) in usages.iter().enumerate() {
                assert!(!u.trim().is_empty(), "{lang:?} jeton {i}");
                assert_eq!(
                    usages.iter().filter(|v| *v == u).count(),
                    1,
                    "{u} en double"
                );
            }
        }
    }
}
