//! Enveloppe JSON ACP v1 : parse strict, reponses machine-readables.

use serde::Serialize;
use serde_json::{Map, Value};

pub(crate) const PROTOCOLE_V1: u64 = 1;
pub(crate) const CAP_STATE_GET: &str = "vitral.state.get";
pub(crate) const CAP_SET_PAUSED: &str = "rotation.set_paused";
pub(crate) const CAP_SET_ENABLED: &str = "rotation.set_enabled";
pub(crate) const CAP_SET_FAVORITES_MODE: &str = "source.set_favorites_mode";
pub(crate) const CAP_SET_EXCLUDE_FAVORITES_MODE: &str = "source.set_exclude_favorites_mode";
pub(crate) const CAP_SET_ACTIVE: &str = "profile.set_active";
pub(crate) const CAP_SET_STOP: &str = "rotation.set_stop";
pub(crate) const CAP_ADVANCE: &str = "rotation.advance";
pub(crate) const CAP_ADVANCE_DISPLAY: &str = "rotation.advance_display";
pub(crate) const CAP_PREVIOUS: &str = "rotation.previous";
pub(crate) const CAP_SET_INTERFACE: &str = "interface.set_active";
pub(crate) const CAP_SET_COLOR_PRESET: &str = "interface.set_color_preset";
pub(crate) const TAILLE_MAX: usize = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CodeErreur {
    InvalidRequest,
    UnsupportedProtocolVersion,
    UnknownCapability,
    InvalidParameters,
    Unauthenticated,
    #[allow(dead_code)]
    Forbidden,
    PreconditionFailed,
    Unavailable,
    Busy,
    Timeout,
    InternalError,
}

impl CodeErreur {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::UnsupportedProtocolVersion => "unsupported_protocol_version",
            Self::UnknownCapability => "unknown_capability",
            Self::InvalidParameters => "invalid_parameters",
            Self::Unauthenticated => "unauthenticated",
            Self::Forbidden => "forbidden",
            Self::PreconditionFailed => "precondition_failed",
            Self::Unavailable => "unavailable",
            Self::Busy => "busy",
            Self::Timeout => "timeout",
            Self::InternalError => "internal_error",
        }
    }

    pub(crate) fn retryable(self) -> bool {
        matches!(
            self,
            Self::Busy | Self::Timeout | Self::Unavailable | Self::InternalError
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Commande {
    StateGet,
    SetPaused { paused: bool },
    SetEnabled { enabled: bool },
    SetFavoritesMode { enabled: bool },
    SetExcludeFavoritesMode { enabled: bool },
    SetActive { name: String },
    SetStop { enabled: bool },
    Advance,
    AdvanceDisplay { display: u64 },
    Previous,
    SetInterface { name: String },
    SetColorPreset { preset: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Requete {
    pub(crate) request_id: String,
    pub(crate) commande: Commande,
}

#[derive(Serialize)]
pub(crate) struct ReponseErreur<'a> {
    pub(crate) ok: bool,
    pub(crate) request_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) instance_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) state_revision: Option<u64>,
    pub(crate) error: CorpsErreur,
}

#[derive(Serialize)]
pub(crate) struct CorpsErreur {
    pub(crate) code: &'static str,
    pub(crate) retryable: bool,
}

#[derive(Serialize)]
pub(crate) struct ReponseGet<'a> {
    pub(crate) ok: bool,
    pub(crate) request_id: &'a str,
    pub(crate) instance_id: &'a str,
    pub(crate) state_revision: u64,
    pub(crate) result: Value,
}

#[derive(Serialize)]
pub(crate) struct ReponsePause<'a> {
    pub(crate) ok: bool,
    pub(crate) request_id: &'a str,
    pub(crate) instance_id: &'a str,
    pub(crate) state_revision: u64,
    pub(crate) result: StatutPause,
}

#[derive(Serialize)]
pub(crate) struct StatutPause {
    pub(crate) status: &'static str,
}

pub(crate) fn encoder_erreur(
    request_id: &str,
    instance_id: Option<&str>,
    state_revision: Option<u64>,
    code: CodeErreur,
) -> String {
    let corps = ReponseErreur {
        ok: false,
        request_id,
        instance_id,
        state_revision,
        error: CorpsErreur {
            code: code.as_str(),
            retryable: code.retryable(),
        },
    };
    ligne_json(&corps)
}

pub(crate) fn encoder_get(
    request_id: &str,
    instance_id: &str,
    state_revision: u64,
    result: Value,
) -> String {
    ligne_json(&ReponseGet {
        ok: true,
        request_id,
        instance_id,
        state_revision,
        result,
    })
}

pub(crate) fn encoder_pause(
    request_id: &str,
    instance_id: &str,
    state_revision: u64,
    deja: bool,
) -> String {
    ligne_json(&ReponsePause {
        ok: true,
        request_id,
        instance_id,
        state_revision,
        result: StatutPause {
            status: if deja {
                "already_in_desired_state"
            } else {
                "applied"
            },
        },
    })
}

fn ligne_json<T: Serialize>(valeur: &T) -> String {
    match serde_json::to_string(valeur) {
        Ok(mut s) => {
            s.push('\n');
            s
        }
        Err(_) => encoder_erreur("", None, None, CodeErreur::InternalError),
    }
}

/// Decode une ligne UTF-8 (LF deja retire, CR optionnel ignore).
pub(crate) fn parser_requete(ligne: &str) -> Result<Requete, CodeErreur> {
    let ligne = ligne.strip_suffix('\r').unwrap_or(ligne);
    if ligne.is_empty() {
        return Err(CodeErreur::InvalidRequest);
    }
    let valeur: Value = serde_json::from_str(ligne).map_err(|_| CodeErreur::InvalidRequest)?;
    let Value::Object(obj) = valeur else {
        return Err(CodeErreur::InvalidRequest);
    };
    parser_objet(&obj)
}

fn parser_objet(obj: &Map<String, Value>) -> Result<Requete, CodeErreur> {
    const CLEFS: [&str; 4] = ["protocol_version", "request_id", "capability", "params"];
    for cle in obj.keys() {
        if !CLEFS.contains(&cle.as_str()) {
            return Err(CodeErreur::InvalidRequest);
        }
    }
    let version = obj
        .get("protocol_version")
        .ok_or(CodeErreur::InvalidRequest)?;
    match version.as_u64() {
        Some(PROTOCOLE_V1) => {}
        Some(_) => return Err(CodeErreur::UnsupportedProtocolVersion),
        None => return Err(CodeErreur::InvalidRequest),
    }
    let request_id = obj
        .get("request_id")
        .and_then(Value::as_str)
        .ok_or(CodeErreur::InvalidRequest)?;
    if !request_id_valide(request_id) {
        return Err(CodeErreur::InvalidRequest);
    }
    let capability = obj
        .get("capability")
        .and_then(Value::as_str)
        .ok_or(CodeErreur::InvalidRequest)?;
    let params = obj.get("params").ok_or(CodeErreur::InvalidRequest)?;
    let commande = match capability {
        CAP_STATE_GET => {
            verifier_objet_vide(params)?;
            Commande::StateGet
        }
        CAP_SET_PAUSED => Commande::SetPaused {
            paused: extraire_bool(params, "paused")?,
        },
        CAP_SET_ENABLED => Commande::SetEnabled {
            enabled: extraire_bool(params, "enabled")?,
        },
        CAP_SET_FAVORITES_MODE => Commande::SetFavoritesMode {
            enabled: extraire_bool(params, "enabled")?,
        },
        CAP_SET_EXCLUDE_FAVORITES_MODE => Commande::SetExcludeFavoritesMode {
            enabled: extraire_bool(params, "enabled")?,
        },
        CAP_SET_ACTIVE => Commande::SetActive {
            name: extraire_chaine(params, "name")?,
        },
        CAP_SET_STOP => Commande::SetStop {
            enabled: extraire_bool(params, "enabled")?,
        },
        CAP_ADVANCE => {
            verifier_objet_vide(params)?;
            Commande::Advance
        }
        CAP_ADVANCE_DISPLAY => Commande::AdvanceDisplay {
            display: extraire_entier(params, "display")?,
        },
        CAP_PREVIOUS => {
            verifier_objet_vide(params)?;
            Commande::Previous
        }
        CAP_SET_INTERFACE => Commande::SetInterface {
            name: extraire_chaine(params, "name")?,
        },
        CAP_SET_COLOR_PRESET => Commande::SetColorPreset {
            preset: extraire_entier(params, "preset")?,
        },
        _ => return Err(CodeErreur::UnknownCapability),
    };
    Ok(Requete {
        request_id: request_id.to_owned(),
        commande,
    })
}

fn request_id_valide(id: &str) -> bool {
    let n = id.len();
    (1..=64).contains(&n)
        && id
            .bytes()
            .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
}

fn verifier_objet_vide(params: &Value) -> Result<(), CodeErreur> {
    match params {
        Value::Object(m) if m.is_empty() => Ok(()),
        Value::Object(_) => Err(CodeErreur::InvalidParameters),
        _ => Err(CodeErreur::InvalidParameters),
    }
}

fn extraire_bool(params: &Value, cle: &str) -> Result<bool, CodeErreur> {
    let Value::Object(m) = params else {
        return Err(CodeErreur::InvalidParameters);
    };
    if m.len() != 1 {
        return Err(CodeErreur::InvalidParameters);
    }
    match m.get(cle) {
        Some(Value::Bool(v)) => Ok(*v),
        _ => Err(CodeErreur::InvalidParameters),
    }
}

fn extraire_entier(params: &Value, cle: &str) -> Result<u64, CodeErreur> {
    let Value::Object(m) = params else {
        return Err(CodeErreur::InvalidParameters);
    };
    if m.len() != 1 {
        return Err(CodeErreur::InvalidParameters);
    }
    m.get(cle)
        .and_then(Value::as_u64)
        .ok_or(CodeErreur::InvalidParameters)
}

fn extraire_chaine(params: &Value, cle: &str) -> Result<String, CodeErreur> {
    let Value::Object(m) = params else {
        return Err(CodeErreur::InvalidParameters);
    };
    if m.len() != 1 {
        return Err(CodeErreur::InvalidParameters);
    }
    match m.get(cle) {
        Some(Value::String(v)) => Ok(v.clone()),
        _ => Err(CodeErreur::InvalidParameters),
    }
}

/// Lit un objet JSON borne par LF dans un tampon. Plusieurs objets : violation.
pub(crate) fn extraire_ligne(tampon: &[u8]) -> Result<&[u8], CodeErreur> {
    if tampon.len() > TAILLE_MAX {
        return Err(CodeErreur::InvalidRequest);
    }
    let Some(pos) = tampon.iter().position(|b| *b == b'\n') else {
        return Err(CodeErreur::InvalidRequest);
    };
    let ligne = &tampon[..pos];
    let reste = &tampon[pos + 1..];
    if reste.iter().any(|b| !b.is_ascii_whitespace()) {
        return Err(CodeErreur::InvalidRequest);
    }
    std::str::from_utf8(ligne).map_err(|_| CodeErreur::InvalidRequest)?;
    Ok(ligne)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_ok() -> String {
        r#"{"protocol_version":1,"request_id":"r1","capability":"vitral.state.get","params":{}}"#
            .to_owned()
    }

    #[test]
    fn get_vide_est_accepte() {
        let q = parser_requete(&get_ok()).expect("get");
        assert_eq!(q.request_id, "r1");
        assert_eq!(q.commande, Commande::StateGet);
    }

    #[test]
    fn set_paused_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"a_b.1","capability":"rotation.set_paused","params":{"paused":true}}"#;
        let q = parser_requete(ligne).expect("pause");
        assert_eq!(q.commande, Commande::SetPaused { paused: true });
    }

    #[test]
    fn set_enabled_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"e1","capability":"rotation.set_enabled","params":{"enabled":true}}"#;
        let q = parser_requete(ligne).expect("enabled");
        assert_eq!(q.commande, Commande::SetEnabled { enabled: true });
    }

    #[test]
    fn enabled_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.set_enabled","params":{"enabled":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn set_favorites_mode_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"f1","capability":"source.set_favorites_mode","params":{"enabled":true}}"#;
        let q = parser_requete(ligne).expect("favorites");
        assert_eq!(q.commande, Commande::SetFavoritesMode { enabled: true });
    }

    #[test]
    fn set_exclude_favorites_mode_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"h1","capability":"source.set_exclude_favorites_mode","params":{"enabled":true}}"#;
        let q = parser_requete(ligne).expect("exclude");
        assert_eq!(
            q.commande,
            Commande::SetExcludeFavoritesMode { enabled: true }
        );
    }

    #[test]
    fn exclude_favorites_enabled_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"source.set_exclude_favorites_mode","params":{"enabled":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn favorites_enabled_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"source.set_favorites_mode","params":{"enabled":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn set_active_nom_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"p1","capability":"profile.set_active","params":{"name":"Travail"}}"#;
        let q = parser_requete(ligne).expect("profile");
        assert_eq!(
            q.commande,
            Commande::SetActive {
                name: "Travail".to_owned()
            }
        );
    }

    #[test]
    fn set_active_name_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"profile.set_active","params":{"name":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn set_active_cle_extra_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"profile.set_active","params":{"name":"Travail","x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn set_stop_true_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"n1","capability":"rotation.set_stop","params":{"enabled":true}}"#;
        let q = parser_requete(ligne).expect("stop");
        assert_eq!(q.commande, Commande::SetStop { enabled: true });
    }

    #[test]
    fn set_stop_enabled_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.set_stop","params":{"enabled":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn set_stop_cle_extra_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.set_stop","params":{"enabled":true,"x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn champ_inconnu_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"vitral.state.get","params":{},"extra":1}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidRequest));
    }

    #[test]
    fn version_2_est_rejetee() {
        let ligne = r#"{"protocol_version":2,"request_id":"r1","capability":"vitral.state.get","params":{}}"#;
        assert_eq!(
            parser_requete(ligne),
            Err(CodeErreur::UnsupportedProtocolVersion)
        );
    }

    #[test]
    fn capacite_inconnue() {
        let ligne =
            r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.ban","params":{}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::UnknownCapability));
    }

    #[test]
    fn advance_params_vides_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"a1","capability":"rotation.advance","params":{}}"#;
        let q = parser_requete(ligne).expect("advance");
        assert_eq!(q.commande, Commande::Advance);
    }

    #[test]
    fn previous_params_vides_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"p1","capability":"rotation.previous","params":{}}"#;
        let q = parser_requete(ligne).expect("previous");
        assert_eq!(q.commande, Commande::Previous);
    }

    #[test]
    fn advance_cle_extra_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.advance","params":{"x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn advance_display_entier_est_accepte() {
        let ligne = r#"{"protocol_version":1,"request_id":"d1","capability":"rotation.advance_display","params":{"display":2}}"#;
        let q = parser_requete(ligne).expect("advance_display");
        assert_eq!(q.commande, Commande::AdvanceDisplay { display: 2 });
    }

    #[test]
    fn advance_display_autre_parametre_est_invalide() {
        for params in [
            r#"{}"#,
            r#"{"display":"2"}"#,
            r#"{"display":-1}"#,
            r#"{"display":1.5}"#,
            r#"{"display":1,"x":1}"#,
        ] {
            let ligne = format!(
                r#"{{"protocol_version":1,"request_id":"r1","capability":"rotation.advance_display","params":{params}}}"#
            );
            assert_eq!(parser_requete(&ligne), Err(CodeErreur::InvalidParameters));
        }
    }

    #[test]
    fn interface_et_modele_sont_acceptes() {
        let cas = [
            (
                r#""interface.set_active","params":{"name":"moderne"}"#,
                Commande::SetInterface {
                    name: "moderne".to_owned(),
                },
            ),
            (
                r#""interface.set_color_preset","params":{"preset":3}"#,
                Commande::SetColorPreset { preset: 3 },
            ),
        ];
        for (fin, attendue) in cas {
            let ligne = format!(r#"{{"protocol_version":1,"request_id":"i1","capability":{fin}}}"#);
            assert_eq!(
                parser_requete(&ligne).expect("interface").commande,
                attendue
            );
        }
    }

    #[test]
    fn modele_refuse_une_couleur_libre() {
        for params in [r##"{"preset":"#FF0000"}"##, r##"{"fond":"#FF0000"}"##] {
            let ligne = format!(
                r#"{{"protocol_version":1,"request_id":"i1","capability":"interface.set_color_preset","params":{params}}}"#
            );
            assert_eq!(parser_requete(&ligne), Err(CodeErreur::InvalidParameters));
        }
    }

    #[test]
    fn previous_cle_extra_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.previous","params":{"x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn get_avec_parametre_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"vitral.state.get","params":{"x":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn request_id_espace_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r 1","capability":"vitral.state.get","params":{}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidRequest));
    }

    #[test]
    fn paused_entier_est_invalide() {
        let ligne = r#"{"protocol_version":1,"request_id":"r1","capability":"rotation.set_paused","params":{"paused":1}}"#;
        assert_eq!(parser_requete(ligne), Err(CodeErreur::InvalidParameters));
    }

    #[test]
    fn deux_objets_sur_une_ligne_sont_rejetes() {
        let brut = b"{\"protocol_version\":1,\"request_id\":\"r1\",\"capability\":\"vitral.state.get\",\"params\":{}}\n{}\n";
        assert_eq!(extraire_ligne(brut), Err(CodeErreur::InvalidRequest));
    }

    #[test]
    fn extraire_ligne_utf8_invalide() {
        assert_eq!(
            extraire_ligne(&[0xff, b'\n']),
            Err(CodeErreur::InvalidRequest)
        );
    }

    #[test]
    fn erreur_n_a_pas_de_message_interne() {
        let s = encoder_erreur("r1", Some("i"), Some(3), CodeErreur::Busy);
        assert!(s.contains("\"retryable\":true"));
        assert!(!s.contains("message"));
        assert!(s.ends_with('\n'));
    }
}
