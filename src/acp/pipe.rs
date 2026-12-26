//! Named pipe ACP : creation DACL, framing LF, une requete par connexion.

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{
    PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_DUPLICATE, TOKEN_QUERY,
};
use windows::Win32::Storage::FileSystem::{
    FlushFileBuffers, ReadFile, WriteFile, PIPE_ACCESS_DUPLEX,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, ImpersonateNamedPipeClient,
    PIPE_READMODE_BYTE, PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows::Win32::System::Threading::{GetCurrentThread, OpenThreadToken};

use super::audit::{Audit, Evenement};
use super::contract::{
    encoder_erreur, extraire_ligne, parser_requete, CodeErreur, Commande, TAILLE_MAX,
};
use super::identite::{self, Identite};
use super::queue::{self, Job};

pub(crate) const NOM_PIPE: &str = r"\\.\pipe\vitral-acp-v1";
const MAX_INSTANCES: u32 = 4;
const TIMEOUT_AUTH: Duration = Duration::from_millis(200);
const TIMEOUT_LECTURE: Duration = Duration::from_millis(1_000);
const TIMEOUT_ECRITURE: Duration = Duration::from_millis(1_000);
const MUR: Duration = Duration::from_millis(3_000);

pub(crate) struct Serveur {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Serveur {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lancer(
        nom: String,
        identite: Identite,
        jobs: SyncSender<Job>,
        audit: Arc<Audit>,
        instance_id: String,
        waker: Arc<Mutex<Option<egui::Context>>>,
        stop: Arc<AtomicBool>,
        actives: Arc<AtomicUsize>,
    ) -> Option<Self> {
        let stop_t = Arc::clone(&stop);
        let thread = std::thread::Builder::new()
            .name("acp-listen".to_owned())
            .spawn(move || {
                boucle_accept(
                    nom,
                    identite,
                    jobs,
                    audit,
                    instance_id,
                    waker,
                    stop_t,
                    actives,
                );
            })
            .ok()?;
        Some(Self {
            stop,
            thread: Some(thread),
        })
    }

    pub(crate) fn arreter(&mut self, nom: &str) {
        self.stop.store(true, Ordering::SeqCst);
        reveiller_listener(nom);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Serveur {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

#[allow(clippy::too_many_arguments)]
fn boucle_accept(
    nom: String,
    identite: Identite,
    jobs: SyncSender<Job>,
    audit: Arc<Audit>,
    instance_id: String,
    waker: Arc<Mutex<Option<egui::Context>>>,
    stop: Arc<AtomicBool>,
    actives: Arc<AtomicUsize>,
) {
    let Some(sddl) = identite::sddl_allow_only(&identite) else {
        crate::diag::log("acp pipe: create failed code=sddl");
        return;
    };
    while !stop.load(Ordering::SeqCst) {
        if actives.load(Ordering::SeqCst) >= MAX_INSTANCES as usize {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        let Some(pipe) = creer_pipe(&nom, &sddl) else {
            crate::diag::log("acp pipe: create failed code=create");
            return;
        };
        let connecte = connecter(pipe, &stop);
        if stop.load(Ordering::SeqCst) {
            fermer_pipe(pipe);
            break;
        }
        if !connecte {
            fermer_pipe(pipe);
            continue;
        }
        actives.fetch_add(1, Ordering::SeqCst);
        let jobs_c = jobs.clone();
        let audit_c = Arc::clone(&audit);
        let id_c = instance_id.clone();
        let waker_c = Arc::clone(&waker);
        let ident_c = identite.clone();
        let actives_c = Arc::clone(&actives);
        let stop_c = Arc::clone(&stop);
        let pipe_raw = pipe.0 as isize;
        let _ = std::thread::Builder::new()
            .name("acp-conn".to_owned())
            .spawn(move || {
                let pipe = HANDLE(pipe_raw as *mut c_void);
                gerer_connexion(pipe, ident_c, jobs_c, audit_c, id_c, waker_c, stop_c);
                actives_c.fetch_sub(1, Ordering::SeqCst);
            });
    }
}

fn creer_pipe(nom: &str, sddl: &str) -> Option<HANDLE> {
    let wide: Vec<u16> = std::ffi::OsStr::new(nom)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut sd = PSECURITY_DESCRIPTOR::default();
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            windows::core::PCWSTR(wide_sddl(sddl).as_ptr()),
            SDDL_REVISION_1,
            &mut sd,
            None,
        )
        .ok()?;
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0,
            bInheritHandle: false.into(),
        };
        let h = CreateNamedPipeW(
            PCWSTR(wide.as_ptr()),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
            MAX_INSTANCES,
            TAILLE_MAX as u32,
            TAILLE_MAX as u32,
            1_000,
            Some(&sa),
        );
        identite::liberer_local(sd.0);
        if h.is_invalid() || h == INVALID_HANDLE_VALUE {
            crate::diag::log(&format!(
                "acp pipe: create failed code={}",
                windows::Win32::Foundation::GetLastError().0
            ));
            None
        } else {
            Some(h)
        }
    }
}

fn wide_sddl(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn connecter(pipe: HANDLE, stop: &AtomicBool) -> bool {
    loop {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        let ok = unsafe { ConnectNamedPipe(pipe, None).is_ok() };
        if ok {
            return true;
        }
        let err = unsafe { windows::Win32::Foundation::GetLastError() };
        if err == windows::Win32::Foundation::ERROR_PIPE_CONNECTED {
            return true;
        }
        if err == windows::Win32::Foundation::ERROR_NO_DATA {
            return false;
        }
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
        if !ok {
            return false;
        }
    }
}

fn gerer_connexion(
    pipe: HANDLE,
    serveur: Identite,
    jobs: SyncSender<Job>,
    audit: Arc<Audit>,
    instance_id: String,
    waker: Arc<Mutex<Option<egui::Context>>>,
    stop: Arc<AtomicBool>,
) {
    let debut = Instant::now();
    let mur = debut + MUR;
    let repondre = |body: String| {
        let _ = ecrire_ligne(pipe, body.as_bytes(), TIMEOUT_ECRITURE.min(restant(mur)));
    };

    if stop.load(Ordering::SeqCst) || Instant::now() >= mur {
        repondre(encoder_erreur(
            "",
            Some(&instance_id),
            None,
            CodeErreur::Unavailable,
        ));
        fermer_pipe(pipe);
        return;
    }

    match authentifier(pipe, &serveur, TIMEOUT_AUTH.min(restant(mur))) {
        Auth::Ok => {}
        Auth::Refuse => {
            repondre(encoder_erreur("", None, None, CodeErreur::Unauthenticated));
            audit.enregistrer(
                &instance_id,
                "",
                Evenement {
                    capability: "",
                    outcome: "error",
                    error_code: Some(CodeErreur::Unauthenticated),
                    duration_ms: debut.elapsed().as_millis(),
                },
            );
            fermer_pipe(pipe);
            return;
        }
    }

    let lecture = match lire_ligne(pipe, TIMEOUT_LECTURE.min(restant(mur))) {
        Ok(b) => b,
        Err(code) => {
            repondre(encoder_erreur("", Some(&instance_id), None, code));
            fermer_pipe(pipe);
            return;
        }
    };
    let ligne = match extraire_ligne(&lecture) {
        Ok(l) => l,
        Err(code) => {
            repondre(encoder_erreur("", Some(&instance_id), None, code));
            fermer_pipe(pipe);
            return;
        }
    };
    let ligne = match std::str::from_utf8(ligne) {
        Ok(s) => s,
        Err(_) => {
            repondre(encoder_erreur(
                "",
                Some(&instance_id),
                None,
                CodeErreur::InvalidRequest,
            ));
            fermer_pipe(pipe);
            return;
        }
    };
    let requete = match parser_requete(ligne) {
        Ok(r) => r,
        Err(code) => {
            repondre(encoder_erreur("", Some(&instance_id), None, code));
            fermer_pipe(pipe);
            return;
        }
    };

    if stop.load(Ordering::SeqCst) {
        repondre(encoder_erreur(
            &requete.request_id,
            Some(&instance_id),
            None,
            CodeErreur::Unavailable,
        ));
        fermer_pipe(pipe);
        return;
    }

    let (rep_tx, rep_rx) = std::sync::mpsc::sync_channel(1);
    let cap = match requete.commande {
        Commande::StateGet => "vitral.state.get",
        Commande::SetPaused { .. } => "rotation.set_paused",
        Commande::SetEnabled { .. } => "rotation.set_enabled",
        Commande::SetFavoritesMode { .. } => "source.set_favorites_mode",
        Commande::SetExcludeFavoritesMode { .. } => "source.set_exclude_favorites_mode",
        Commande::SetActive { .. } => "profile.set_active",
        Commande::SetStop { .. } => "rotation.set_stop",
        Commande::Advance => "rotation.advance",
        Commande::AdvanceDisplay { .. } => "rotation.advance_display",
        Commande::Previous => "rotation.previous",
        Commande::SetInterface { .. } => "interface.set_active",
        Commande::SetColorPreset { .. } => "interface.set_color_preset",
    };
    let job = Job {
        request_id: requete.request_id.clone(),
        commande: requete.commande,
        reponse: rep_tx,
    };
    match queue::enqueuer(&jobs, job) {
        Ok(()) => {
            if let Ok(ctx) = waker.lock() {
                if let Some(c) = ctx.as_ref() {
                    c.request_repaint();
                }
            }
            match queue::attendre_reponse(rep_rx) {
                Ok(s) => repondre(s),
                Err(_) => repondre(encoder_erreur(
                    &requete.request_id,
                    Some(&instance_id),
                    None,
                    CodeErreur::Timeout,
                )),
            }
        }
        Err(TrySendError::Full(_)) => {
            repondre(encoder_erreur(
                &requete.request_id,
                Some(&instance_id),
                None,
                CodeErreur::Busy,
            ));
        }
        Err(TrySendError::Disconnected(_)) => {
            repondre(encoder_erreur(
                &requete.request_id,
                Some(&instance_id),
                None,
                CodeErreur::Unavailable,
            ));
        }
    }
    audit.enregistrer(
        &instance_id,
        &requete.request_id,
        Evenement {
            capability: cap,
            outcome: "done",
            error_code: None,
            duration_ms: debut.elapsed().as_millis(),
        },
    );
    fermer_pipe(pipe);
}

enum Auth {
    Ok,
    Refuse,
}

fn authentifier(pipe: HANDLE, serveur: &Identite, budget: Duration) -> Auth {
    let _deadline = Instant::now() + budget;
    unsafe {
        if ImpersonateNamedPipeClient(pipe).is_err() {
            return Auth::Refuse;
        }
        let mut thread_token = HANDLE::default();
        let ouvert = OpenThreadToken(
            GetCurrentThread(),
            TOKEN_QUERY | TOKEN_DUPLICATE,
            false,
            &mut thread_token,
        );
        if ouvert.is_err() {
            let _ = windows::Win32::Security::RevertToSelf();
            return Auth::Refuse;
        }
        let mut dup = HANDLE::default();
        let duplique = windows::Win32::Security::DuplicateTokenEx(
            thread_token,
            TOKEN_QUERY,
            None,
            windows::Win32::Security::SecurityIdentification,
            windows::Win32::Security::TokenImpersonation,
            &mut dup,
        );
        let _ = windows::Win32::Security::RevertToSelf();
        let _ = CloseHandle(thread_token);
        if duplique.is_err() {
            return Auth::Refuse;
        }
        let client = identite::identite_depuis_token(dup);
        let _ = CloseHandle(dup);
        match client {
            Some(c) if identite::compatibles(serveur, &c) => Auth::Ok,
            _ => Auth::Refuse,
        }
    }
}

fn restant(mur: Instant) -> Duration {
    mur.saturating_duration_since(Instant::now())
}

fn lire_ligne(pipe: HANDLE, timeout: Duration) -> Result<Vec<u8>, CodeErreur> {
    use windows::Win32::System::Pipes::PeekNamedPipe;
    let fin = Instant::now() + timeout;
    let mut buf = Vec::new();
    while Instant::now() < fin {
        let mut dispo = 0u32;
        let peek = unsafe { PeekNamedPipe(pipe, None, 0, None, Some(&mut dispo), None) };
        if peek.is_err() {
            return Err(CodeErreur::InvalidRequest);
        }
        if dispo > 0 {
            let reste = TAILLE_MAX.saturating_sub(buf.len()).max(1);
            let prendre = (dispo as usize).min(reste);
            let mut tmp = vec![0u8; prendre];
            let mut lus = 0u32;
            let ok = unsafe { ReadFile(pipe, Some(&mut tmp), Some(&mut lus), None) };
            if ok.is_err() || lus == 0 {
                break;
            }
            buf.extend_from_slice(&tmp[..lus as usize]);
            if buf.len() > TAILLE_MAX {
                return Err(CodeErreur::InvalidRequest);
            }
            if buf.contains(&b'\n') {
                return Ok(buf);
            }
        } else {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    if buf.is_empty() {
        Err(CodeErreur::Timeout)
    } else if buf.contains(&b'\n') {
        Ok(buf)
    } else {
        Err(CodeErreur::Timeout)
    }
}

fn ecrire_ligne(pipe: HANDLE, data: &[u8], timeout: Duration) -> Result<(), CodeErreur> {
    let _ = timeout;
    if data.len() > TAILLE_MAX {
        return Err(CodeErreur::InternalError);
    }
    let mut ecrits = 0u32;
    unsafe {
        WriteFile(pipe, Some(data), Some(&mut ecrits), None)
            .map_err(|_| CodeErreur::InternalError)?;
        let _ = FlushFileBuffers(pipe);
    }
    Ok(())
}

fn fermer_pipe(pipe: HANDLE) {
    unsafe {
        let _ = FlushFileBuffers(pipe);
        let _ = DisconnectNamedPipe(pipe);
        let _ = CloseHandle(pipe);
    }
}

fn reveiller_listener(nom: &str) {
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    let wide: Vec<u16> = std::ffi::OsStr::new(nom)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let h = CreateFileW(
            PCWSTR(wide.as_ptr()),
            windows::Win32::Storage::FileSystem::FILE_GENERIC_READ.0
                | windows::Win32::Storage::FileSystem::FILE_GENERIC_WRITE.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        );
        if let Ok(h) = h {
            let _ = CloseHandle(h);
        }
    }
}

#[cfg(test)]
pub(crate) fn nom_test(tag: &str) -> String {
    format!(r"\\.\pipe\vitral-acp-test-{}-{}", std::process::id(), tag)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::ERROR_ACCESS_DENIED;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    fn ouvrir_client(nom: &str) -> windows::core::Result<HANDLE> {
        let wide: Vec<u16> = std::ffi::OsStr::new(nom)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                windows::Win32::Storage::FileSystem::FILE_GENERIC_READ.0
                    | windows::Win32::Storage::FileSystem::FILE_GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        }
    }

    #[test]
    fn dacl_system_refuse_l_utilisateur_courant() {
        let nom = nom_test("sys");
        let sddl = "D:P(A;;GRGW;;;SY)";
        let pipe = creer_pipe(&nom, sddl).expect("pipe system");
        let err = ouvrir_client(&nom).unwrap_err();
        fermer_pipe(pipe);
        assert_eq!(err.code(), ERROR_ACCESS_DENIED.to_hresult());
    }

    #[test]
    fn dacl_utilisateur_autorise_la_meme_session() {
        let id = Identite::du_processus().expect("id");
        let sddl = identite::sddl_allow_only(&id).expect("sddl");
        let nom = nom_test("ok");
        let pipe = creer_pipe(&nom, &sddl).expect("pipe user");
        let client = ouvrir_client(&nom);
        fermer_pipe(pipe);
        let h = client.expect("same user same session");
        unsafe {
            let _ = CloseHandle(h);
        }
    }
}
