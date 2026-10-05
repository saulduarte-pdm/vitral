//! Décision du signal de veille, sans fenêtre et sans pipe.
//!
//! L'instance déjà ouverte répond avant tout cache. STOP : sortir.
//! Sinon geler. Une pause déjà demandée par l'utilisateur n'est pas levée
//! à la fin. Aucune instance : la phase 1 affiche le cache.

/// Réponse de l'instance en cours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    /// STOP actif : aucun cache, la session reste telle quelle.
    Stop,
    /// Vidéo et minuterie figées avant l'affichage.
    Frozen,
}

/// Ce que le processus de veille fait de la réponse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gate {
    Show,
    Exit,
}

/// Gel posé par la veille. `we_paused` : c'est la veille qui a mis en pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Hold {
    pub we_paused: bool,
}

/// STOP refuse le cache. Sinon on gèle, sans voler une pause déjà en cours.
pub(crate) fn begin_hold(stop_active: bool, already_paused: bool) -> Result<Hold, Answer> {
    if stop_active {
        Err(Answer::Stop)
    } else {
        Ok(Hold {
            we_paused: !already_paused,
        })
    }
}

/// On ne reprend que la pause posée par la veille.
pub(crate) fn should_resume(hold: Hold) -> bool {
    hold.we_paused
}

/// Pas de réponse : Vitral est fermé, le cache de la phase 1 s'affiche.
pub(crate) fn gate_for(answer: Option<Answer>) -> Gate {
    match answer {
        Some(Answer::Stop) => Gate::Exit,
        None | Some(Answer::Frozen) => Gate::Show,
    }
}

pub(crate) const LINE_BEGIN: &str = "begin";
pub(crate) const LINE_END: &str = "end";

pub(crate) fn encode_answer(answer: Answer) -> &'static str {
    match answer {
        Answer::Stop => "stop",
        Answer::Frozen => "frozen",
    }
}

pub(crate) fn parse_request(line: &str) -> Option<bool> {
    match line.trim() {
        LINE_BEGIN => Some(true),
        LINE_END => Some(false),
        _ => None,
    }
}

pub(crate) fn parse_answer(line: &str) -> Option<Answer> {
    match line.trim() {
        "stop" => Some(Answer::Stop),
        "frozen" => Some(Answer::Frozen),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_exits_without_a_hold() {
        assert_eq!(begin_hold(true, false), Err(Answer::Stop));
        assert_eq!(begin_hold(true, true), Err(Answer::Stop));
        assert_eq!(gate_for(Some(Answer::Stop)), Gate::Exit);
    }

    #[test]
    fn running_video_freezes_and_resumes() {
        let hold = begin_hold(false, false).expect("gel");
        assert!(hold.we_paused);
        assert!(should_resume(hold));
        assert_eq!(gate_for(Some(Answer::Frozen)), Gate::Show);
    }

    #[test]
    fn user_pause_is_not_cleared_at_the_end() {
        let hold = begin_hold(false, true).expect("deja en pause");
        assert!(!hold.we_paused);
        assert!(!should_resume(hold));
    }

    #[test]
    fn closed_app_still_shows_the_cover() {
        assert_eq!(gate_for(None), Gate::Show);
    }

    #[test]
    fn lines_roundtrip() {
        assert_eq!(parse_request("begin\n"), Some(true));
        assert_eq!(parse_request("end"), Some(false));
        assert_eq!(parse_request("show"), None);
        assert_eq!(
            parse_answer(encode_answer(Answer::Stop)),
            Some(Answer::Stop)
        );
        assert_eq!(
            parse_answer(encode_answer(Answer::Frozen)),
            Some(Answer::Frozen)
        );
        assert_eq!(parse_answer("wake"), None);
    }
}
