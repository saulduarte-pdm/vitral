//! Bande THÈME de la page Paramètres.
//!
//! Une seule rangée : la piste des modes (Clair / Sombre / Auto), la piste des
//! habillages sombres (Graphite / Ardoise / Perso) et le bouton d'aperçu des
//! couleurs. Les trois pièces font exactement `PISTE_H` de haut, et les puces
//! se partagent la largeur restante de la bande pour que la rangée aille
//! jusqu'au bord au lieu de laisser un vide après le bouton.

use crate::config::{Coquille, CouleursModerne, SombreVariante, ThemeMode};
use crate::ds::*;
use crate::i18n::{tr, TrKey};
use crate::App;

/// Ce que l'utilisateur a demandé sur cette frame. Aucun effet n'est appliqué
/// dans la closure de rendu : `App` y est déjà emprunté pour la lecture.
pub(in crate::ui_parametres) struct Choix {
    pub mode: Option<ThemeMode>,
    pub variante: Option<SombreVariante>,
    pub bascule_jetons: bool,
    /// Moderne : passer aux couleurs personnalisees.
    pub perso_moderne: bool,
    /// Moderne : fond et couleur principale en cours d'edition.
    pub couleurs: Option<super::couleurs::Edition>,
}

/// Répartit `surplus` sur `n` puces. Fonction pure, extraite pour être
/// testable : c'est elle qui décide que la rangée occupe toute la bande.
/// Aucun élargissement quand la rangée déborde déjà (surplus négatif).
pub(in crate::ui_parametres) fn part_par_puce(surplus: f32, n: usize) -> f32 {
    if n == 0 || surplus <= 0.0 {
        0.0
    } else {
        surplus / n as f32
    }
}

/// Largeur hors-tout d'une piste : ses puces, leurs écarts, ses deux marges.
pub(in crate::ui_parametres) fn largeur_piste(puces: &[f32]) -> f32 {
    if puces.is_empty() {
        return 0.0;
    }
    let gaps = PUCE_GAP * (puces.len() - 1) as f32;
    puces.iter().sum::<f32>() + gaps + 2.0 * PISTE_MARGE
}

/// Pose la bande et rend les intentions de l'utilisateur. Le séparateur de
/// section qui la précède reste à la charge du parent.
pub(in crate::ui_parametres) fn poser(app: &App, ui: &mut egui::Ui) -> Choix {
    let lang = app.interface.lang;
    let cur = app.config.theme;
    let cur_var = app.config.sombre_variante;
    let ouvert = app.interface.jetons_ouverts;
    let mut choix = Choix {
        mode: None,
        variante: None,
        bascule_jetons: false,
        perso_moderne: false,
        couleurs: None,
    };

    bande_section(ui, tr(lang, TrKey::TitreBandeTheme), |ui| {
        // L'habillage ne se choisit que si le rendu courant est sombre : les
        // trois habillages sont des variantes de nuit. Moderne ne les connait
        // pas : seuls ses modes sont proposes.
        let moderne = app.moderne();
        let perso = moderne && app.config.couleurs_moderne().is_some();
        let sombre_visible = !moderne
            && (matches!(cur, ThemeMode::Dark)
                || (cur == ThemeMode::Auto && ui.visuals().dark_mode));
        let modes: [(ThemeMode, &str); 3] = [
            (ThemeMode::Light, tr(lang, TrKey::PilleClair)),
            (ThemeMode::Dark, tr(lang, TrKey::PilleSombre)),
            (ThemeMode::Auto, tr(lang, TrKey::PilleAuto)),
        ];
        let habillages: [(SombreVariante, &str); 3] = [
            (SombreVariante::Graphite, tr(lang, TrKey::HabillageGraphite)),
            (SombreVariante::Ardoise, tr(lang, TrKey::HabillageArdoise)),
            (SombreVariante::Perso, tr(lang, TrKey::HabillagePerso)),
        ];
        let lib_jetons = tr(lang, TrKey::BtnJetons);

        // Mesure AVANT de poser : largeurs naturelles, puis répartition du
        // surplus. Sans cette passe, les puces gardent leur largeur de texte
        // et la rangée s'arrête au milieu de la bande.
        let mut nat: Vec<f32> = modes.iter().map(|(_, t)| largeur_puce(ui, t)).collect();
        if sombre_visible {
            nat.extend(habillages.iter().map(|(_, t)| largeur_puce(ui, t)));
        }
        let n_pistes: f32 = if sombre_visible { 2.0 } else { 1.0 };
        let gap = ui.spacing().item_spacing.x;
        let occupe = largeur_piste(&nat[..3])
            + if sombre_visible {
                largeur_piste(&nat[3..])
            } else {
                0.0
            }
            + largeur_bouton_action_temoin(ui, lib_jetons)
            + gap * n_pistes;
        let part = if moderne {
            0.0
        } else {
            part_par_puce(ui.available_width() - occupe, nat.len())
        };

        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), PISTE_H),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                piste_segmentee(ui, |ui| {
                    for (i, (mode, texte)) in modes.iter().enumerate() {
                        let choisi = cur == *mode && !perso;
                        if puce(ui, choisi, texte, nat[i] + part).clicked() {
                            choix.mode = Some(*mode);
                        }
                    }
                    if moderne {
                        let texte = tr(lang, TrKey::HabillagePerso);
                        let w = largeur_puce(ui, texte);
                        if puce(ui, perso, texte, w).clicked() && !perso {
                            choix.perso_moderne = true;
                        }
                    }
                });
                if sombre_visible {
                    piste_segmentee(ui, |ui| {
                        for (i, (v, texte)) in habillages.iter().enumerate() {
                            if puce(ui, cur_var == *v, texte, nat[3 + i] + part).clicked() {
                                choix.variante = Some(*v);
                            }
                        }
                    });
                }
                // Encre saumon quand l'éditeur est déplié : même signal
                // « armé » que le reste de la console.
                if !moderne && bouton_action_temoin(ui, lib_jetons, ouvert).clicked() {
                    choix.bascule_jetons = true;
                }
            },
        );
        if moderne {
            choix.couleurs = super::couleurs::poser(app, ui);
        }
    });
    choix
}

/// Applique les intentions rendues par `poser`. Séparé du rendu : `App` y est
/// emprunté en mutable, ce que la closure de rendu ne permet pas.
pub(in crate::ui_parametres) fn appliquer(app: &mut App, choix: Choix, sys_dark: bool) {
    if let Some(edition) = choix.couleurs {
        app.config.couleurs_moderne = Some(edition.couleurs);
        if edition.ecrire {
            app.persist();
        }
    }
    if let Some(t) = choix.mode {
        app.config.theme = t;
        // Les couleurs de Moderne restent en reserve pour « Perso ».
        if let Some(couleurs) = app.config.couleurs_moderne.as_mut() {
            if app.interface.coquille == Coquille::Moderne {
                couleurs.actif = false;
            }
        }
        app.persist();
    }
    if choix.perso_moderne {
        // Premiere fois : partir des couleurs a l'ecran.
        let mut couleurs = app
            .config
            .couleurs_moderne
            .take()
            .filter(|c| c.lire().is_some())
            .unwrap_or_else(|| CouleursModerne::du_theme(sys_dark));
        couleurs.actif = true;
        app.config.couleurs_moderne = Some(couleurs);
        app.persist();
    }
    if let Some(v) = choix.variante {
        // Passer sur Perso sans jetons enregistrés ne doit pas rendre une
        // palette vide : on amorce l'habillage manuel avec les couleurs
        // actuellement à l'écran.
        if v == SombreVariante::Perso && app.config.palette_perso.is_none() {
            let base = Palette::depuis_config(&app.config, sys_dark);
            app.config.palette_perso = Some(base.vers_perso());
        }
        app.config.sombre_variante = v;
        app.persist();
    }
    if choix.bascule_jetons {
        app.interface.jetons_ouverts = !app.interface.jetons_ouverts;
    }
}

/// Libellés des six puces, pour le test d'unicité.
#[cfg(test)]
fn libelles(lang: crate::i18n::Lang) -> [&'static str; 6] {
    [
        tr(lang, TrKey::PilleClair),
        tr(lang, TrKey::PilleSombre),
        tr(lang, TrKey::PilleAuto),
        tr(lang, TrKey::HabillageGraphite),
        tr(lang, TrKey::HabillageArdoise),
        tr(lang, TrKey::HabillagePerso),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    #[test]
    fn part_par_puce_repartit_le_surplus() {
        assert_eq!(part_par_puce(60.0, 6), 10.0);
        assert_eq!(part_par_puce(60.0, 3), 20.0);
    }

    #[test]
    fn part_par_puce_n_elargit_jamais_une_rangee_qui_deborde() {
        // Surplus negatif ou nul : les puces gardent leur largeur naturelle
        // plutot que de retrecir sous leur texte.
        assert_eq!(part_par_puce(-40.0, 6), 0.0);
        assert_eq!(part_par_puce(0.0, 6), 0.0);
        assert_eq!(part_par_puce(60.0, 0), 0.0);
    }

    #[test]
    fn largeur_piste_compte_les_ecarts_et_les_deux_marges() {
        // Trois puces de 30 : 90 + 2 ecarts + 2 marges.
        assert_eq!(
            largeur_piste(&[30.0, 30.0, 30.0]),
            90.0 + 2.0 * PUCE_GAP + 2.0 * PISTE_MARGE
        );
        assert_eq!(largeur_piste(&[30.0]), 30.0 + 2.0 * PISTE_MARGE);
        assert_eq!(largeur_piste(&[]), 0.0);
    }

    #[test]
    fn les_six_puces_ont_des_libelles_distincts_dans_chaque_langue() {
        for lang in Lang::TOUTES.iter().copied() {
            let l = libelles(lang);
            for (i, a) in l.iter().enumerate() {
                assert!(!a.trim().is_empty(), "{lang:?} puce {i}");
                assert_eq!(l.iter().filter(|b| *b == a).count(), 1, "{a} en double");
            }
        }
    }

    fn choix_vide() -> Choix {
        Choix {
            mode: None,
            variante: None,
            bascule_jetons: false,
            perso_moderne: false,
            couleurs: None,
        }
    }

    #[test]
    fn perso_de_moderne_ne_touche_pas_aux_couleurs_de_legacy() {
        let mut app = crate::app_update::tests_support::fixture_test();
        app.interface.coquille = Coquille::Moderne;
        let legacy = Palette::ardoise().vers_perso();
        app.config.palette_perso = Some(legacy.clone());
        app.config.sombre_variante = SombreVariante::Perso;

        let perso = Choix {
            perso_moderne: true,
            ..choix_vide()
        };
        appliquer(&mut app, perso, true);
        assert_eq!(
            app.config.couleurs_moderne,
            Some(CouleursModerne::du_theme(true))
        );
        assert_eq!(app.config.palette_perso, Some(legacy));
        assert_eq!(app.config.sombre_variante, SombreVariante::Perso);

        // Revenir a un theme garde les couleurs en reserve.
        let clair = Choix {
            mode: Some(ThemeMode::Light),
            ..choix_vide()
        };
        appliquer(&mut app, clair, true);
        assert!(app.config.couleurs_moderne().is_none());
        let relue = crate::config::Config::load(&app.config_path);
        assert!(relue.couleurs_moderne.is_some_and(|c| !c.actif));
        let _ = std::fs::remove_file(&app.config_path);
    }

    #[test]
    fn legacy_ignore_les_couleurs_de_moderne() {
        let config = crate::config::Config {
            couleurs_moderne: Some(CouleursModerne {
                actif: true,
                fond: "#102040".into(),
                accent: "#40C0FF".into(),
                libre: None,
            }),
            theme: ThemeMode::Dark,
            ..Default::default()
        };
        assert_eq!(
            Palette::pour_coquille(Coquille::Legacy, &config, true),
            Palette::graphite()
        );
        assert!(Palette::pour_coquille(Coquille::Moderne, &config, true).accent_libre);
    }
}
