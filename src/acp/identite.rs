//! Identite Windows du client pipe : SID + session, jamais serialises.

use std::ffi::c_void;
use std::slice;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{
    GetLengthSid, GetTokenInformation, TokenSessionId, TokenUser, PSID, TOKEN_QUERY, TOKEN_USER,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

#[derive(Clone, Debug)]
pub(crate) struct Identite {
    sid: Vec<u8>,
    session: u32,
}

impl Identite {
    pub(crate) fn du_processus() -> Option<Self> {
        let mut token = HANDLE::default();
        unsafe {
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        }
        let id = identite_depuis_token(token);
        unsafe {
            let _ = CloseHandle(token);
        }
        id
    }
}

pub(crate) fn identite_depuis_token(token: HANDLE) -> Option<Identite> {
    let sid = sid_du_token(token)?;
    let session = session_du_token(token)?;
    Some(Identite { sid, session })
}

pub(crate) fn compatibles(serveur: &Identite, client: &Identite) -> bool {
    sid_egaux(&serveur.sid, &client.sid) && serveur.session == client.session
}

#[cfg(test)]
pub(crate) fn meme_sid_autre_session(serveur: &Identite, client: &Identite) -> bool {
    sid_egaux(&serveur.sid, &client.sid) && serveur.session != client.session
}

pub(crate) fn sddl_allow_only(identite: &Identite) -> Option<String> {
    let sid = sid_vers_texte(&identite.sid)?;
    Some(format!("D:P(A;;GRGW;;;{sid})"))
}

fn sid_du_token(token: HANDLE) -> Option<Vec<u8>> {
    let mut needed = 0u32;
    unsafe {
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
        if needed == 0 {
            return None;
        }
        let mut buf = vec![0u8; needed as usize];
        GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            needed,
            &mut needed,
        )
        .ok()?;
        let user = buf.as_ptr().cast::<TOKEN_USER>();
        let sid = (*user).User.Sid;
        let len = GetLengthSid(sid) as usize;
        if len == 0 {
            return None;
        }
        Some(slice::from_raw_parts(sid.0 as *const u8, len).to_vec())
    }
}

fn session_du_token(token: HANDLE) -> Option<u32> {
    let mut session = 0u32;
    let mut needed = 0u32;
    unsafe {
        GetTokenInformation(
            token,
            TokenSessionId,
            Some((&mut session as *mut u32).cast::<c_void>()),
            std::mem::size_of::<u32>() as u32,
            &mut needed,
        )
        .ok()?;
    }
    Some(session)
}

fn sid_egaux(a: &[u8], b: &[u8]) -> bool {
    a == b && !a.is_empty()
}

fn sid_vers_texte(sid: &[u8]) -> Option<String> {
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    if sid.is_empty() {
        return None;
    }
    let mut pwstr = PWSTR::null();
    unsafe {
        ConvertSidToStringSidW(PSID(sid.as_ptr() as *mut c_void), &mut pwstr).ok()?;
        let s = pwstr.to_string().ok();
        if !pwstr.is_null() {
            local_free(pwstr.0 as *mut c_void);
        }
        s
    }
}

unsafe fn local_free(p: *mut c_void) {
    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(h: *mut c_void) -> *mut c_void;
    }
    let _ = LocalFree(p);
}

pub(crate) fn liberer_local(p: *mut c_void) {
    unsafe { local_free(p) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processus_courant_est_compatible_avec_lui_meme() {
        let a = Identite::du_processus().expect("sid processus");
        let b = a.clone();
        assert!(compatibles(&a, &b));
        assert!(!meme_sid_autre_session(&a, &b));
    }

    #[test]
    fn autre_session_est_refusee() {
        let mut a = Identite::du_processus().expect("sid");
        let b = a.clone();
        a.session = a.session.wrapping_add(1);
        assert!(meme_sid_autre_session(&a, &b));
        assert!(!compatibles(&a, &b));
    }

    #[test]
    fn sddl_ne_contient_pas_everyone() {
        let id = Identite::du_processus().expect("sid");
        let sddl = sddl_allow_only(&id).expect("sddl");
        assert!(sddl.starts_with("D:P(A;;GRGW;;;S-"));
        assert!(!sddl.contains("WD"));
        assert!(!sddl.contains("BA"));
        assert!(!sddl.contains("SY"));
        assert!(!sddl.contains("WD"));
    }
}
