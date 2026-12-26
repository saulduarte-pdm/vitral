//! Couleurs personnalisees de Moderne : un fond et une couleur principale,
//! dont tous les autres jetons se deduisent.
//!
//! Les couleurs de sens (pause, favori, danger, image) gardent leur teinte.
//! Toute encre est ajustee jusqu'au contraste de texte (4,5) : aucun choix ne
//! peut rendre l'interface illisible.

use egui::Color32;

use super::instrument::Instrument;
use super::palette::{luminance, melanger, parse_hex, Palette};
use crate::config::CouleursModerne;

/// Entre ces deux luminances, ni le blanc ni le noir ne laissent de marge aux
/// textes secondaires : le fond est ramene a la borne la plus proche.
const FOND_SOMBRE_MAX: f32 = 0.03;
const FOND_CLAIR_MIN: f32 = 0.6;
const CONTRASTE_TEXTE: f32 = 4.5;
const CONTRASTE_FILET: f32 = 3.0;
const PAS: u8 = 50;

/// Modeles proposes sous la puce « Perso » : (fond, couleur principale). Les
/// fonds sont deja lisibles tels quels, `fond_retenu` ne les change pas.
pub const MODELES: [(&str, &str); 6] = [
    ("#0E1A2B", "#3FA9FF"),
    ("#1B1230", "#C38BFF"),
    ("#0F1F17", "#3DDC84"),
    ("#F6EBD8", "#C2410C"),
    ("#E3ECF7", "#1D4ED8"),
    ("#CCCCCC", "#E11D74"),
];

/// Premiere nuance entre `depart` et `vers` qui satisfait `ok`.
fn avancer(depart: Color32, vers: Color32, ok: impl Fn(Color32) -> bool) -> Color32 {
    (0..=PAS)
        .map(|pas| melanger(depart, vers, f32::from(pas) / f32::from(PAS)))
        .find(|c| ok(*c))
        .unwrap_or(vers)
}

/// Fond retenu : la teinte demandee, assombrie ou eclaircie si elle est
/// moyenne.
pub fn fond_retenu(fond: Color32) -> Color32 {
    let l = luminance(fond);
    // Milieu perceptif : a egale distance de contraste du noir et du blanc.
    if l <= 0.18 {
        avancer(fond, Color32::BLACK, |c| luminance(c) <= FOND_SOMBRE_MAX)
    } else {
        avancer(fond, Color32::WHITE, |c| luminance(c) >= FOND_CLAIR_MIN)
    }
}

/// Vrai si l'interface doit suivre le theme sombre d'egui.
pub fn fond_sombre(fond: Color32) -> bool {
    luminance(fond) <= 0.18
}

/// `encre` eclaircie (fond sombre) ou foncee (fond clair) jusqu'au contraste
/// `seuil` avec chacun des `fonds`.
pub fn ajuster(encre: Color32, fonds: &[Color32], sombre: bool, seuil: f32) -> Color32 {
    let lums = fonds.iter().map(|f| luminance(*f));
    if sombre {
        let pire = lums.fold(0.0, f32::max);
        avancer(encre, Color32::WHITE, |c| {
            (luminance(c) + 0.05) / (pire + 0.05) >= seuil
        })
    } else {
        let pire = lums.fold(1.0, f32::min);
        avancer(encre, Color32::BLACK, |c| {
            (pire + 0.05) / (luminance(c) + 0.05) >= seuil
        })
    }
}

impl CouleursModerne {
    /// Couleurs de depart : celles du theme `sombre` ou clair d'Instrument.
    pub fn du_theme(sombre: bool) -> Self {
        let ins = if sombre {
            Instrument::NUIT
        } else {
            Instrument::JOUR
        };
        Self {
            actif: true,
            fond: super::palette::hex(ins.sol),
            accent: super::palette::hex(ins.signal_temoin),
            libre: None,
        }
    }

    /// Vrai si ces couleurs sont exactement `fond` et `accent`.
    pub fn est(&self, fond: &str, accent: &str) -> bool {
        self.fond.eq_ignore_ascii_case(fond) && self.accent.eq_ignore_ascii_case(accent)
    }

    /// Numero du modele utilise, a partir de 1 comme dans les Parametres.
    pub fn modele(&self) -> Option<usize> {
        MODELES
            .iter()
            .position(|(f, a)| self.est(f, a))
            .map(|i| i + 1)
    }

    /// Passe a un autre couple. Des couleurs composees a la main (ni modele,
    /// ni couleurs d'origine) sont mises de cote dans `libre`.
    pub fn remplacer(&mut self, fond: &str, accent: &str) {
        let connu = MODELES.iter().any(|(f, a)| self.est(f, a))
            || [true, false].into_iter().any(|sombre| {
                let origine = Self::du_theme(sombre);
                self.est(&origine.fond, &origine.accent)
            });
        let (fond, accent) = (fond.to_owned(), accent.to_owned());
        let ancien = (
            std::mem::replace(&mut self.fond, fond),
            std::mem::replace(&mut self.accent, accent),
        );
        if !connu {
            self.libre = Some(ancien);
        }
    }

    /// Fond et couleur principale ; `None` si un hex est illisible.
    pub fn lire(&self) -> Option<(Color32, Color32)> {
        Some((parse_hex(&self.fond)?, parse_hex(&self.accent)?))
    }
}

impl Instrument {
    /// Tous les jetons deduits du fond et de la couleur principale.
    pub fn perso(fond: Color32, accent: Color32) -> Self {
        let sombre = fond_sombre(fond);
        let sol = fond_retenu(fond);
        let base = if sombre { Self::NUIT } else { Self::JOUR };
        let blanc = |part| melanger(sol, Color32::WHITE, part);
        let noir = |part| melanger(sol, Color32::BLACK, part);
        let (panneau, releve, releve_survol, enfonce, filet) = if sombre {
            (
                blanc(0.03),
                blanc(0.10),
                blanc(0.155),
                blanc(0.20),
                blanc(0.185),
            )
        } else {
            (
                blanc(0.5),
                Color32::WHITE,
                noir(0.02),
                noir(0.06),
                noir(0.17),
            )
        };
        let (trace, trace_survol) = if sombre {
            (
                melanger(panneau, accent, 0.15),
                melanger(panneau, accent, 0.22),
            )
        } else {
            (
                melanger(panneau, accent, 0.12),
                melanger(panneau, accent, 0.07),
            )
        };
        let fonds = [sol, panneau, releve, releve_survol, trace, trace_survol];
        let lisible = |c| ajuster(c, &fonds, sombre, CONTRASTE_TEXTE);
        let encre = lisible(base.encre);
        let signal = lisible(accent);
        // Le survol s'eloigne de l'encre posee sur l'aplat.
        let (sur_vif, pole) = if sombre {
            (Color32::BLACK, Color32::WHITE)
        } else {
            (Color32::WHITE, Color32::BLACK)
        };
        Self {
            sol,
            panneau,
            releve,
            releve_survol,
            enfonce,
            filet,
            filet_fort: ajuster(filet, &[sol, panneau, releve], sombre, CONTRASTE_FILET),
            encre,
            encre_2: lisible(base.encre_2),
            encre_3: melanger(encre, panneau, 0.55),
            signal,
            signal_survol: melanger(signal, pole, 0.12),
            signal_enfonce: melanger(signal, pole, 0.22),
            sur_signal: sur_vif,
            signal_temoin: signal,
            alerte: lisible(base.alerte),
            danger: lisible(base.danger),
            ok: lisible(base.ok),
            info: lisible(base.info),
            avant: lisible(base.avant),
            favori: lisible(base.favori),
            sur_vif,
            trace,
            trace_survol,
            ecart_touches: base.ecart_touches,
        }
    }

    /// Jetons partages avec les widgets egui et la page Parametres.
    pub fn palette_perso(self) -> Palette {
        Palette {
            bg: self.sol,
            surface: self.panneau,
            hairline: self.filet,
            ink: self.encre,
            ink_muted: self.encre_2,
            oxide: self.signal_temoin,
            oxide_dim: self.trace,
            accent_libre: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ds::palette::contraste;

    /// Cube RVB regulier : couleurs vives, ternes, extremes et moyennes.
    fn echantillon() -> impl Iterator<Item = Color32> {
        const N: [u8; 5] = [0, 64, 128, 192, 255];
        N.into_iter().flat_map(|r| {
            N.into_iter()
                .flat_map(move |g| N.into_iter().map(move |b| Color32::from_rgb(r, g, b)))
        })
    }

    #[test]
    fn modeles_affiches_tels_quels() {
        for (fond, accent) in MODELES {
            let fond = parse_hex(fond).unwrap();
            assert!(parse_hex(accent).is_some());
            assert_eq!(fond_retenu(fond), fond);
        }
    }

    #[test]
    fn un_modele_met_de_cote_les_couleurs_composees() {
        let mut c = CouleursModerne::du_theme(true);
        // Partir des couleurs d'origine ou d'un modele : rien a garder.
        c.remplacer(MODELES[0].0, MODELES[0].1);
        c.remplacer(MODELES[1].0, MODELES[1].1);
        assert!(c.est(MODELES[1].0, MODELES[1].1));
        assert_eq!(c.libre, None);
        // Modele retouche : il devient une composition, gardee a son tour.
        c.accent = "#FF8800".into();
        c.remplacer(MODELES[2].0, MODELES[2].1);
        let libre = c.libre.clone().unwrap();
        assert_eq!(libre, (MODELES[1].0.to_owned(), "#FF8800".to_owned()));
        c.remplacer(&libre.0, &libre.1);
        assert!(c.est(MODELES[1].0, "#FF8800"));
    }

    #[test]
    fn tout_choix_de_couleurs_reste_lisible() {
        for fond in echantillon() {
            for accent in echantillon() {
                let ins = Instrument::perso(fond, accent);
                let cas = format!("fond {fond:?} accent {accent:?}");
                for encre in [
                    ins.encre,
                    ins.encre_2,
                    ins.signal_temoin,
                    ins.alerte,
                    ins.danger,
                    ins.ok,
                    ins.info,
                    ins.avant,
                    ins.favori,
                ] {
                    for f in [
                        ins.sol,
                        ins.panneau,
                        ins.releve,
                        ins.trace,
                        ins.trace_survol,
                    ] {
                        let c = contraste(encre, f);
                        assert!(c >= 4.5, "{cas} : {encre:?} sur {f:?} = {c}");
                    }
                    let c = contraste(ins.sur_vif, encre);
                    assert!(c >= 4.5, "{cas} : aplat {encre:?} = {c}");
                }
                for aplat in [ins.signal, ins.signal_survol, ins.signal_enfonce] {
                    assert!(contraste(ins.sur_signal, aplat) >= 4.5, "{cas}");
                }
                assert!(contraste(ins.filet_fort, ins.panneau) >= 3.0, "{cas}");
            }
        }
    }

    #[test]
    fn un_fond_franc_est_garde_un_fond_moyen_est_ramene() {
        for garde in [
            Color32::BLACK,
            Color32::WHITE,
            Instrument::NUIT.sol,
            Instrument::JOUR.sol,
        ] {
            assert_eq!(fond_retenu(garde), garde);
        }
        for fond in echantillon() {
            let l = luminance(fond_retenu(fond));
            assert!(!(0.031..0.6).contains(&l), "{fond:?} : {l}");
            assert_eq!(fond_sombre(fond), fond_sombre(fond_retenu(fond)));
        }
    }

    #[test]
    fn les_couleurs_de_sens_ne_suivent_pas_l_accent() {
        let bleu = Instrument::perso(Instrument::NUIT.sol, Color32::from_rgb(0, 90, 255));
        let vert = Instrument::perso(Instrument::NUIT.sol, Color32::from_rgb(0, 200, 90));
        assert_ne!(bleu.signal, vert.signal);
        for (ins, couleur) in [(bleu, bleu.danger), (vert, vert.danger)] {
            assert!(couleur.r() > couleur.g() && couleur.r() > couleur.b());
            assert!(ins.alerte.b() < ins.alerte.r());
            assert!(ins.avant.b() < ins.avant.r());
        }
    }

    #[test]
    fn les_couleurs_de_depart_sont_celles_du_theme() {
        for (sombre, ins) in [(true, Instrument::NUIT), (false, Instrument::JOUR)] {
            let (fond, accent) = CouleursModerne::du_theme(sombre).lire().unwrap();
            let perso = Instrument::perso(fond, accent);
            assert_eq!(perso.sol, ins.sol);
            assert_eq!(fond_sombre(fond), sombre);
        }
    }
}
