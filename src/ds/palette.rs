use crate::config::{Coquille, PalettePerso, SombreVariante, ThemeMode};
use egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub hairline: Color32,
    pub ink: Color32,
    pub ink_muted: Color32,
    pub oxide: Color32,
    pub oxide_dim: Color32,
    /// Couleur principale choisie par l'utilisateur (Moderne) : les encres de
    /// la famille oxyde la suivent, le danger garde son rouge.
    pub accent_libre: bool,
}

/// Luminance relative WCAG.
pub fn luminance(c: Color32) -> f32 {
    let canal = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal(c.r()) + 0.7152 * canal(c.g()) + 0.0722 * canal(c.b())
}

/// Retire une part du blanc d'un pastel : assombri tel quel, il virerait au
/// gris.
fn saturer(c: Color32) -> Color32 {
    let blanc = (f32::from(c.r().min(c.g()).min(c.b())) * 0.6) as u8;
    Color32::from_rgb(c.r() - blanc, c.g() - blanc, c.b() - blanc)
}

fn assombrir(c: Color32, facteur: f32) -> Color32 {
    let canal = |v: u8| (f32::from(v) * facteur).round() as u8;
    Color32::from_rgb(canal(c.r()), canal(c.g()), canal(c.b()))
}

/// Rapport de contraste WCAG entre deux couleurs opaques.
pub fn contraste(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Melange lineaire de `a` vers `b` (`t` de 0 a 1).
pub fn melanger(a: Color32, b: Color32, t: f32) -> Color32 {
    let c = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(c(a.r(), b.r()), c(a.g(), b.g()), c(a.b(), b.b()))
}

fn rgb(h: u32) -> Color32 {
    Color32::from_rgb(
        ((h >> 16) & 0xFF) as u8,
        ((h >> 8) & 0xFF) as u8,
        (h & 0xFF) as u8,
    )
}

/// `#RRGGBB` uniquement (jetons persistés). Hex invalide → `None`.
pub fn parse_hex(s: &str) -> Option<Color32> {
    let t = s.trim().strip_prefix('#')?;
    if t.len() != 6 {
        return None;
    }
    u32::from_str_radix(t, 16).ok().map(rgb)
}

impl Palette {
    pub fn graphite() -> Self {
        Self {
            bg: rgb(0x111315),
            surface: rgb(0x15171A),
            hairline: rgb(0x2A2D31),
            ink: rgb(0xE4E5E7),
            ink_muted: rgb(0x8F9398),
            oxide: rgb(0xD8624A),
            oxide_dim: rgb(0x2B1C19),
            accent_libre: false,
        }
    }

    pub fn papier() -> Self {
        Self {
            bg: rgb(0xF4F1EA),
            surface: rgb(0xEFEBE3),
            hairline: rgb(0xCFC9BB),
            ink: rgb(0x23211D),
            ink_muted: rgb(0x6A675C),
            oxide: rgb(0xB84A31),
            oxide_dim: rgb(0xF6E2DA),
            accent_libre: false,
        }
    }

    pub fn ardoise() -> Self {
        Self {
            bg: rgb(0x14181D),
            surface: rgb(0x181D23),
            hairline: rgb(0x2C353F),
            ink: rgb(0xDDE3EA),
            ink_muted: rgb(0x869099),
            oxide: rgb(0xD8624A),
            oxide_dim: rgb(0x2E1D1B),
            accent_libre: false,
        }
    }

    /// Reconstruit une palette depuis les 7 hex persistés. Tout jeton
    /// invalide → `None` (repli usine, silencieux).
    pub fn from_perso(p: &PalettePerso) -> Option<Self> {
        Some(Self {
            bg: parse_hex(&p.bg)?,
            surface: parse_hex(&p.surface)?,
            hairline: parse_hex(&p.hairline)?,
            ink: parse_hex(&p.ink)?,
            ink_muted: parse_hex(&p.ink_muted)?,
            oxide: parse_hex(&p.oxide)?,
            oxide_dim: parse_hex(&p.oxide_dim)?,
            accent_libre: false,
        })
    }

    /// Instrument, theme Nuit, ramene aux sept jetons partages : la page
    /// Parametres et les widgets egui suivent Moderne sans second style.
    pub fn instrument_nuit() -> Self {
        Self {
            bg: rgb(0x121314),
            surface: rgb(0x191A1C),
            hairline: rgb(0x3D4046),
            ink: rgb(0xF5F4F1),
            ink_muted: rgb(0xC2C0BA),
            oxide: rgb(0xF07A58),
            oxide_dim: rgb(0x3A1F18),
            accent_libre: false,
        }
    }

    /// Instrument, theme Jour.
    pub fn instrument_jour() -> Self {
        Self {
            bg: rgb(0xECECEA),
            surface: rgb(0xF6F6F4),
            hairline: rgb(0xC4C4BF),
            ink: rgb(0x1A1A19),
            ink_muted: rgb(0x585854),
            oxide: rgb(0xB0432A),
            oxide_dim: rgb(0xF8E3DC),
            accent_libre: false,
        }
    }

    /// Palette de l'interface peinte. Moderne a Clair, Sombre, Auto et ses
    /// propres couleurs ; les habillages sombres et les jetons Perso restent a
    /// Legacy.
    pub fn pour_coquille(
        coquille: Coquille,
        config: &crate::config::Config,
        sys_dark: bool,
    ) -> Self {
        if coquille == Coquille::Moderne {
            if let Some((fond, accent)) = config.couleurs_moderne() {
                return super::Instrument::perso(fond, accent).palette_perso();
            }
        }
        match (coquille, config.theme) {
            (Coquille::Legacy, _) => Self::depuis_config(config, sys_dark),
            (Coquille::Moderne, ThemeMode::Light) => Self::instrument_jour(),
            (Coquille::Moderne, ThemeMode::Dark) => Self::instrument_nuit(),
            (Coquille::Moderne, ThemeMode::Auto) if sys_dark => Self::instrument_nuit(),
            (Coquille::Moderne, ThemeMode::Auto) => Self::instrument_jour(),
        }
    }

    pub fn depuis_config(config: &crate::config::Config, sys_dark: bool) -> Self {
        Self::active(
            config.theme,
            sys_dark,
            config.sombre_variante,
            config.palette_perso.as_ref(),
        )
    }

    pub fn active(
        theme: ThemeMode,
        sys_dark: bool,
        v: SombreVariante,
        perso: Option<&PalettePerso>,
    ) -> Self {
        let dark = match theme {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::Auto => sys_dark,
        };
        if !dark {
            return Self::papier();
        }
        if v == SombreVariante::Perso {
            if let Some(p) = perso.and_then(Self::from_perso) {
                return p;
            }
        }
        match v {
            SombreVariante::Graphite | SombreVariante::Perso => Self::graphite(),
            SombreVariante::Ardoise => Self::ardoise(),
        }
    }

    pub fn est_clair(self) -> bool {
        luminance(self.bg) > 0.18
    }

    /// `encre` telle quelle sur un theme sombre. En clair, la meme teinte
    /// assombrie jusqu'au contraste de texte (4,5) sur les fonds du theme.
    /// Les accents (ambre, or, pastels) sont choisis pour le sombre.
    pub fn lisible(self, encre: Color32) -> Color32 {
        if self.accent_libre {
            let fonds = [self.bg, self.surface, self.oxide_dim];
            return super::couleurs_moderne::ajuster(encre, &fonds, !self.est_clair(), 4.5);
        }
        if !self.est_clair() {
            return encre;
        }
        let assez = |c: Color32| {
            [self.bg, self.surface, self.oxide_dim]
                .into_iter()
                .all(|fond| contraste(c, fond) >= 4.5)
        };
        if assez(encre) {
            return encre;
        }
        let franche = saturer(encre);
        (0..=20u8)
            .map(|pas| assombrir(franche, 1.0 - f32::from(pas) * 0.05))
            .find(|c| assez(*c))
            .unwrap_or(self.ink)
    }

    /// Encre oxide lisible : saumon sur fond sombre, brique sur Papier.
    pub fn oxide_label(self) -> Color32 {
        if self.accent_libre {
            self.oxide
        } else if self.est_clair() {
            rgb(0x8E3520)
        } else {
            rgb(0xF0A493)
        }
    }
}

/// Formate un jeton sous sa forme persistée `#RRGGBB` (majuscules).
/// Réciproque de `parse_hex` : `parse_hex(&hex(c)) == Some(c)`.
pub fn hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

impl Palette {
    /// Les sept jetons de cette palette sous leur forme persistée, prêts à
    /// servir de point de départ à l'éditeur de couleurs.
    pub fn vers_perso(self) -> PalettePerso {
        PalettePerso {
            bg: hex(self.bg),
            surface: hex(self.surface),
            hairline: hex(self.hairline),
            ink: hex(self.ink),
            ink_muted: hex(self.ink_muted),
            oxide: hex(self.oxide),
            oxide_dim: hex(self.oxide_dim),
        }
    }
}

/// Palette posée par `apply_style` pour les widgets sans `App`.
pub const PALETTE_MEM_ID: &str = "vitral.palette";

/// Encre des textes secondaires. En clair, le gris d'egui (a mi-chemin du
/// fond) tombe sous le contraste de texte : la palette fournit le sien.
pub fn encre_faible(ui: &egui::Ui) -> Color32 {
    let pal = palette_ui(ui);
    if pal.est_clair() {
        pal.ink_muted
    } else {
        ui.visuals().weak_text_color()
    }
}

pub fn palette_ui(ui: &egui::Ui) -> Palette {
    ui.ctx()
        .data(|d| d.get_temp::<Palette>(egui::Id::new(PALETTE_MEM_ID)))
        .unwrap_or_else(Palette::graphite)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PalettePerso, SombreVariante, ThemeMode};

    fn hex(c: Color32) -> String {
        format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
    }

    fn assert_jetons(expected: &[(&str, Color32, &str)]) {
        for (name, color, want) in expected {
            assert_eq!(hex(*color), *want, "{name}");
        }
    }

    #[test]
    fn graphite_oxide_depuis_maquette() {
        assert_eq!(hex(Palette::graphite().oxide), "#D8624A");
        assert_eq!(hex(Palette::graphite().bg), "#111315");
        assert_eq!(hex(Palette::graphite().oxide_label()), "#F0A493");
        assert_eq!(hex(Palette::papier().oxide_label()), "#8E3520");
    }

    #[test]
    fn les_accents_restent_lisibles_en_clair() {
        use crate::ds::tokens::{
            AMBER, COLOR_ERROR, FAVORI, MEDIA_IMG, MEDIA_VID, SEEK_BACK_INK, SEEK_FWD_INK,
        };
        let accents = [
            Color32::WHITE,
            AMBER,
            COLOR_ERROR,
            FAVORI,
            MEDIA_IMG,
            MEDIA_VID,
            SEEK_BACK_INK,
            SEEK_FWD_INK,
        ];
        for pal in [Palette::papier(), Palette::instrument_jour()] {
            for accent in accents {
                let encre = pal.lisible(accent);
                for fond in [pal.bg, pal.surface, pal.oxide_dim] {
                    assert!(contraste(encre, fond) >= 4.5, "{accent:?} sur {fond:?}");
                }
            }
        }
        for pal in [Palette::papier(), Palette::instrument_jour()] {
            for fond in [pal.bg, pal.surface] {
                assert!(contraste(pal.ink_muted, fond) >= 4.5, "{fond:?}");
            }
        }
        for pal in [
            Palette::graphite(),
            Palette::ardoise(),
            Palette::instrument_nuit(),
        ] {
            for accent in accents {
                assert_eq!(pal.lisible(accent), accent);
            }
        }
    }

    #[test]
    fn papier_pas_blanc_pur() {
        assert_ne!(Palette::papier().bg, Color32::WHITE);
        assert_eq!(hex(Palette::papier().bg), "#F4F1EA");
        assert_eq!(hex(Palette::papier().oxide), "#B84A31");
    }

    #[test]
    fn ardoise_meme_oxide_que_graphite() {
        assert_eq!(Palette::ardoise().oxide, Palette::graphite().oxide);
        assert_eq!(hex(Palette::ardoise().bg), "#14181D");
    }

    #[test]
    fn graphite_tous_les_jetons_maquette() {
        let p = Palette::graphite();
        assert_jetons(&[
            ("bg", p.bg, "#111315"),
            ("surface", p.surface, "#15171A"),
            ("hairline", p.hairline, "#2A2D31"),
            ("ink", p.ink, "#E4E5E7"),
            ("ink_muted", p.ink_muted, "#8F9398"),
            ("oxide", p.oxide, "#D8624A"),
            ("oxide_dim", p.oxide_dim, "#2B1C19"),
        ]);
    }

    #[test]
    fn papier_tous_les_jetons_maquette() {
        let p = Palette::papier();
        assert_jetons(&[
            ("bg", p.bg, "#F4F1EA"),
            ("surface", p.surface, "#EFEBE3"),
            ("hairline", p.hairline, "#CFC9BB"),
            ("ink", p.ink, "#23211D"),
            ("ink_muted", p.ink_muted, "#6A675C"),
            ("oxide", p.oxide, "#B84A31"),
            ("oxide_dim", p.oxide_dim, "#F6E2DA"),
        ]);
    }

    #[test]
    fn ardoise_tous_les_jetons_maquette() {
        let p = Palette::ardoise();
        assert_jetons(&[
            ("bg", p.bg, "#14181D"),
            ("surface", p.surface, "#181D23"),
            ("hairline", p.hairline, "#2C353F"),
            ("ink", p.ink, "#DDE3EA"),
            ("ink_muted", p.ink_muted, "#869099"),
            ("oxide", p.oxide, "#D8624A"),
            ("oxide_dim", p.oxide_dim, "#2E1D1B"),
        ]);
    }

    #[test]
    fn moderne_ignore_les_habillages_de_legacy() {
        let mut config = crate::config::Config {
            theme: ThemeMode::Dark,
            sombre_variante: SombreVariante::Ardoise,
            ..Default::default()
        };
        assert_eq!(
            Palette::pour_coquille(Coquille::Moderne, &config, false),
            Palette::instrument_nuit()
        );
        assert_eq!(
            Palette::pour_coquille(Coquille::Legacy, &config, false),
            Palette::ardoise()
        );
        config.theme = ThemeMode::Auto;
        assert_eq!(
            Palette::pour_coquille(Coquille::Moderne, &config, false),
            Palette::instrument_jour()
        );
        assert_eq!(
            Palette::pour_coquille(Coquille::Moderne, &config, true),
            Palette::instrument_nuit()
        );
    }

    #[test]
    fn active_clair_ignore_ardoise() {
        assert_eq!(
            Palette::active(ThemeMode::Light, true, SombreVariante::Ardoise, None),
            Palette::papier()
        );
    }

    #[test]
    fn active_clair_ignore_perso() {
        let perso = Palette::graphite().vers_perso();
        assert_eq!(
            Palette::active(ThemeMode::Light, true, SombreVariante::Perso, Some(&perso)),
            Palette::papier()
        );
    }

    #[test]
    fn active_auto_clair_ignore_perso() {
        let perso = Palette::graphite().vers_perso();
        assert_eq!(
            Palette::active(ThemeMode::Auto, false, SombreVariante::Perso, Some(&perso)),
            Palette::papier()
        );
    }

    #[test]
    fn active_auto_clair_ignore_ardoise() {
        assert_eq!(
            Palette::active(ThemeMode::Auto, false, SombreVariante::Ardoise, None),
            Palette::papier()
        );
    }

    #[test]
    fn active_sombre_ardoise() {
        assert_eq!(
            Palette::active(ThemeMode::Dark, false, SombreVariante::Ardoise, None),
            Palette::ardoise()
        );
    }

    #[test]
    fn active_sombre_perso_conserve_les_jetons() {
        let perso = Palette::ardoise().vers_perso();
        assert_eq!(
            Palette::active(ThemeMode::Dark, false, SombreVariante::Perso, Some(&perso)),
            Palette::ardoise()
        );
    }

    #[test]
    fn active_auto_sombre_graphite() {
        assert_eq!(
            Palette::active(ThemeMode::Auto, true, SombreVariante::Graphite, None),
            Palette::graphite()
        );
    }

    #[test]
    fn vers_perso_est_la_reciproque_de_from_perso() {
        for pal in [Palette::graphite(), Palette::papier(), Palette::ardoise()] {
            let perso = pal.vers_perso();
            assert_eq!(Palette::from_perso(&perso), Some(pal));
        }
        assert_eq!(Palette::graphite().vers_perso().oxide, "#D8624A");
    }

    #[test]
    fn perso_hex_invalide_fallback_silencieux() {
        let perso = PalettePerso {
            bg: "#GG".into(),
            surface: "#15171A".into(),
            hairline: "#2A2D31".into(),
            ink: "#E4E5E7".into(),
            ink_muted: "#8F9398".into(),
            oxide: "#D8624A".into(),
            oxide_dim: "#2B1C19".into(),
        };
        assert_eq!(Palette::from_perso(&perso), None);
        let palette = Palette::active(ThemeMode::Dark, true, SombreVariante::Perso, Some(&perso));
        assert_eq!(palette, Palette::graphite());
        assert_ne!(palette, Palette::papier());
    }
}
