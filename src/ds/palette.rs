use crate::config::{SombreVariante, ThemeMode};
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
}

fn rgb(h: u32) -> Color32 {
    Color32::from_rgb(
        ((h >> 16) & 0xFF) as u8,
        ((h >> 8) & 0xFF) as u8,
        (h & 0xFF) as u8,
    )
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
        }
    }

    pub fn active(theme: ThemeMode, sys_dark: bool, v: SombreVariante) -> Self {
        let dark = match theme {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::Auto => sys_dark,
        };
        if !dark {
            return Self::papier();
        }
        match v {
            SombreVariante::Graphite => Self::graphite(),
            SombreVariante::Ardoise => Self::ardoise(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{SombreVariante, ThemeMode};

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
    fn active_clair_ignore_ardoise() {
        assert_eq!(
            Palette::active(ThemeMode::Light, true, SombreVariante::Ardoise),
            Palette::papier()
        );
    }

    #[test]
    fn active_auto_clair_ignore_ardoise() {
        assert_eq!(
            Palette::active(ThemeMode::Auto, false, SombreVariante::Ardoise),
            Palette::papier()
        );
    }

    #[test]
    fn active_sombre_ardoise() {
        assert_eq!(
            Palette::active(ThemeMode::Dark, false, SombreVariante::Ardoise),
            Palette::ardoise()
        );
    }

    #[test]
    fn active_auto_sombre_graphite() {
        assert_eq!(
            Palette::active(ThemeMode::Auto, true, SombreVariante::Graphite),
            Palette::graphite()
        );
    }
}
