//! Projection d'etat ACP : aucun chemin, PID, pipe mpv ou JSON interne.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Disponibilite {
    Ready,
    Stopping,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum SourceKind {
    Profile,
    Favorites,
    #[serde(rename = "exclude_favorites")]
    ExcludeFavorites,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum LectureVideo {
    None,
    Playing,
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum MpvPresent {
    Unknown,
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct CorpsProjection {
    pub(crate) availability: Disponibilite,
    pub(crate) rotation: RotationProj,
    pub(crate) source: SourceProj,
    pub(crate) displays: DisplaysProj,
    pub(crate) video: VideoProj,
    pub(crate) mpv: MpvProj,
    pub(crate) interface: InterfaceProj,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct RotationProj {
    pub(crate) enabled: bool,
    pub(crate) paused: bool,
    pub(crate) cycle_exhausted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct SourceProj {
    pub(crate) kind: SourceKind,
    pub(crate) profile_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct DisplaysProj {
    pub(crate) count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct VideoProj {
    pub(crate) active_sessions: usize,
    pub(crate) playback: LectureVideo,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct MpvProj {
    pub(crate) present: MpvPresent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct InterfaceProj {
    pub(crate) name: &'static str,
    /// Modele de couleurs en vigueur, a partir de 1 ; `null` sans modele.
    pub(crate) color_preset: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Snapshot {
    pub(crate) instance_id: String,
    pub(crate) state_revision: u64,
    #[serde(flatten)]
    pub(crate) corps: CorpsProjection,
}

pub(crate) struct EntreeProjection<'a> {
    pub(crate) stopping: bool,
    pub(crate) running: bool,
    pub(crate) paused: bool,
    pub(crate) cycle_exhausted: bool,
    pub(crate) favoris_actif: bool,
    pub(crate) hors_favoris_actif: bool,
    pub(crate) profil_actif: &'a str,
    pub(crate) displays: u32,
    pub(crate) sessions: usize,
    pub(crate) sessions_en_pause: usize,
    pub(crate) mpv_absent: bool,
    pub(crate) mpv_verifie: bool,
    pub(crate) interface: &'static str,
    pub(crate) modele_couleurs: Option<usize>,
}

pub(crate) fn projeter(e: EntreeProjection<'_>) -> CorpsProjection {
    let playback = if e.sessions == 0 {
        LectureVideo::None
    } else if e.sessions_en_pause == e.sessions {
        LectureVideo::Paused
    } else {
        LectureVideo::Playing
    };
    let present = if e.mpv_absent {
        MpvPresent::False
    } else if e.mpv_verifie {
        MpvPresent::True
    } else {
        MpvPresent::Unknown
    };
    CorpsProjection {
        availability: if e.stopping {
            Disponibilite::Stopping
        } else {
            Disponibilite::Ready
        },
        rotation: RotationProj {
            enabled: e.running,
            paused: e.paused,
            cycle_exhausted: e.cycle_exhausted,
        },
        source: SourceProj {
            kind: if e.favoris_actif {
                SourceKind::Favorites
            } else if e.hors_favoris_actif {
                SourceKind::ExcludeFavorites
            } else {
                SourceKind::Profile
            },
            profile_name: e.profil_actif.to_owned(),
        },
        displays: DisplaysProj { count: e.displays },
        video: VideoProj {
            active_sessions: e.sessions,
            playback,
        },
        mpv: MpvProj { present },
        interface: InterfaceProj {
            name: e.interface,
            color_preset: e.modele_couleurs,
        },
    }
}

pub(crate) fn reviser(
    precedent: &mut Option<CorpsProjection>,
    actuel: CorpsProjection,
    revision: &mut u64,
) {
    match precedent {
        Some(old) if *old == actuel => {}
        Some(_) => {
            *revision = revision.saturating_add(1);
            *precedent = Some(actuel);
        }
        None => {
            *precedent = Some(actuel);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> EntreeProjection<'static> {
        EntreeProjection {
            stopping: false,
            running: true,
            paused: false,
            cycle_exhausted: false,
            favoris_actif: false,
            hors_favoris_actif: false,
            profil_actif: "Studio",
            displays: 2,
            sessions: 0,
            sessions_en_pause: 0,
            mpv_absent: false,
            mpv_verifie: false,
            interface: "moderne",
            modele_couleurs: None,
        }
    }

    #[test]
    fn snapshot_sans_chemin() {
        let c = projeter(base());
        let json = serde_json::to_string(&c).expect("json");
        assert!(!json.contains('\\'));
        assert!(json.contains("\"kind\":\"profile\""));
        assert!(json.contains("\"playback\":\"none\""));
        assert!(json.contains("\"present\":\"unknown\""));
    }

    #[test]
    fn interface_et_modele_exposes() {
        let mut e = base();
        let json = serde_json::to_string(&projeter(e)).expect("json");
        assert!(json.contains(r#""interface":{"name":"moderne","color_preset":null}"#));
        e = base();
        e.modele_couleurs = Some(3);
        let json = serde_json::to_string(&projeter(e)).expect("json");
        assert!(json.contains(r#""color_preset":3"#));
    }

    #[test]
    fn videos_toutes_en_pause() {
        let mut e = base();
        e.sessions = 2;
        e.sessions_en_pause = 2;
        assert_eq!(projeter(e).video.playback, LectureVideo::Paused);
    }

    #[test]
    fn revision_inchangee_si_corps_identique() {
        let corps = projeter(base());
        let mut prec = None;
        let mut rev = 0;
        reviser(&mut prec, corps.clone(), &mut rev);
        reviser(&mut prec, corps, &mut rev);
        assert_eq!(rev, 0);
    }

    #[test]
    fn revision_incremente_si_pause() {
        let mut prec = None;
        let mut rev = 0;
        reviser(&mut prec, projeter(base()), &mut rev);
        let mut e = base();
        e.paused = true;
        reviser(&mut prec, projeter(e), &mut rev);
        assert_eq!(rev, 1);
    }

    #[test]
    fn favoris_et_mpv_absent() {
        let mut e = base();
        e.favoris_actif = true;
        e.mpv_absent = true;
        let c = projeter(e);
        assert_eq!(c.source.kind, SourceKind::Favorites);
        assert_eq!(c.mpv.present, MpvPresent::False);
    }

    #[test]
    fn kind_exclude_favorites() {
        let mut e = base();
        e.hors_favoris_actif = true;
        let json = serde_json::to_string(&projeter(e)).expect("json");
        assert!(json.contains("\"kind\":\"exclude_favorites\""));
    }
}
