//! Arguments que Windows passe à un écran de veille.
//!
//! `/s` plein écran, `/p` aperçu dans la fenêtre du panneau, `/c` configurer.
//! Sans ces arguments, le processus reste l'application.

/// Mode demandé par Windows. Absent : lancement normal de Vitral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Couvre les écrans jusqu'à la souris ou le clavier.
    FullScreen,
    /// Dessine dans la fenêtre parente (`HWND`) du panneau Windows.
    Preview(isize),
    /// Ne doit ouvrir aucune fenêtre.
    Configure,
}

/// Lit les arguments à partir de `argv[0]` (le chemin du programme).
pub(crate) fn parse_mode<I, S>(args: I) -> Option<Mode>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut args = args.into_iter();
    let _program = args.next();
    while let Some(arg) = args.next() {
        let raw = arg.as_ref();
        let lower = raw.to_ascii_lowercase();
        if lower == "/s" || lower == "-s" {
            return Some(Mode::FullScreen);
        }
        if lower == "/c" || lower == "-c" || lower.starts_with("/c:") || lower.starts_with("-c:") {
            return Some(Mode::Configure);
        }
        if lower == "/p" || lower == "-p" {
            let hwnd = args
                .next()
                .and_then(|s| parse_hwnd(s.as_ref()))
                .unwrap_or(0);
            return Some(Mode::Preview(hwnd));
        }
        if let Some(rest) = lower
            .strip_prefix("/p:")
            .or_else(|| lower.strip_prefix("-p:"))
        {
            return Some(Mode::Preview(parse_hwnd(rest).unwrap_or(0)));
        }
    }
    None
}

fn parse_hwnd(s: &str) -> Option<isize> {
    let s = s.trim();
    let value = if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()?
    } else {
        s.parse::<u64>().ok()?
    };
    Some(value as isize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slash_s_is_fullscreen() {
        assert_eq!(parse_mode(["vitral.scr", "/s"]), Some(Mode::FullScreen));
        assert_eq!(parse_mode(["vitral.scr", "-S"]), Some(Mode::FullScreen));
    }

    #[test]
    fn slash_p_is_preview_not_fullscreen() {
        assert_eq!(
            parse_mode(["vitral.scr", "/p", "65536"]),
            Some(Mode::Preview(65536))
        );
        assert_eq!(parse_mode(["vitral.scr", "/p:42"]), Some(Mode::Preview(42)));
    }

    #[test]
    fn slash_c_is_configure() {
        assert_eq!(parse_mode(["vitral.scr", "/c"]), Some(Mode::Configure));
        assert_eq!(parse_mode(["vitral.scr", "/c:99"]), Some(Mode::Configure));
    }

    #[test]
    fn no_switch_is_the_application() {
        assert_eq!(parse_mode(["vitral.exe"]), None);
        assert_eq!(parse_mode(["vitral.exe", "--tray"]), None);
    }
}
