//! Pipe local entre la veille et l'instance déjà ouverte.
//!
//! Un message au début, un message à la fin. Ce n'est pas l'event qui
//! ramène la fenêtre. Le fil d'écoute dort sur le pipe : il ne sonde pas
//! l'inactivité.

use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FlushFileBuffers, ReadFile, WriteFile, FILE_FLAGS_AND_ATTRIBUTES,
    FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    PIPE_ACCESS_DUPLEX,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, WaitNamedPipeW, PIPE_READMODE_BYTE,
    PIPE_TYPE_BYTE, PIPE_WAIT,
};

use super::signal::{self, Answer, Hold};

const PIPE_NAME: &str = r"\\.\pipe\vitral-veille-v1";
const WAIT: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    BeginWanted,
    BeginWorking,
    Answer(Answer),
    CancelBegin,
    EndWanted,
    EndWorking,
}

struct Inbox {
    phase: Mutex<Phase>,
    hold: Mutex<Option<Hold>>,
    cv: Condvar,
}

impl Inbox {
    fn new() -> Self {
        Self {
            phase: Mutex::new(Phase::Idle),
            hold: Mutex::new(None),
            cv: Condvar::new(),
        }
    }

    fn set_phase(&self, phase: Phase) {
        if let Ok(mut guard) = self.phase.lock() {
            *guard = phase;
            self.cv.notify_all();
        }
    }
}

/// Écoute vivante tant que l'instance tourne. Sans `install`, aucun pipe.
pub(crate) struct Host {
    inbox: Arc<Inbox>,
    started: AtomicBool,
}

impl Host {
    pub(crate) fn new() -> Self {
        Self {
            inbox: Arc::new(Inbox::new()),
            started: AtomicBool::new(false),
        }
    }

    /// Démarre l'écoute une fois. Le contexte ne sert qu'à réveiller la
    /// boucle egui, pas à afficher la fenêtre.
    pub(crate) fn install(&self, ctx: egui::Context) {
        if self.started.swap(true, Ordering::SeqCst) {
            return;
        }
        let inbox = Arc::clone(&self.inbox);
        let _ = std::thread::Builder::new()
            .name("veille-ecoute".to_owned())
            .spawn(move || listen(inbox, ctx));
    }

    pub(crate) fn take_request(&self) -> Option<bool> {
        let Ok(mut phase) = self.inbox.phase.lock() else {
            return None;
        };
        match *phase {
            Phase::BeginWanted => {
                *phase = Phase::BeginWorking;
                Some(true)
            }
            Phase::EndWanted => {
                *phase = Phase::EndWorking;
                Some(false)
            }
            Phase::CancelBegin => {
                *phase = Phase::Idle;
                self.inbox.cv.notify_all();
                None
            }
            _ => None,
        }
    }

    /// `true` : la pause vient d'être posée alors que le client a déjà
    /// abandonné, il faut la lever.
    pub(crate) fn finish_begin(&self, answer: Answer, hold: Option<Hold>) -> bool {
        let Ok(mut phase) = self.inbox.phase.lock() else {
            return false;
        };
        if *phase == Phase::CancelBegin {
            *phase = Phase::Idle;
            self.inbox.cv.notify_all();
            return hold.is_some_and(|item| item.we_paused);
        }
        if let Ok(mut slot) = self.inbox.hold.lock() {
            *slot = hold.filter(|_| answer == Answer::Frozen);
        }
        *phase = Phase::Answer(answer);
        self.inbox.cv.notify_all();
        false
    }

    pub(crate) fn take_hold(&self) -> Option<Hold> {
        self.inbox.hold.lock().ok().and_then(|mut slot| slot.take())
    }

    pub(crate) fn finish_end(&self) {
        self.inbox.set_phase(Phase::Idle);
    }
}

/// Applique le signal sur le fil de l'interface. Ne ramène pas la fenêtre.
pub(crate) fn apply_pending(app: &mut crate::App) {
    let Some(begin) = app.interface.veille.take_request() else {
        return;
    };
    if begin {
        let stop = app.rotation.ecran_noir;
        let already = app.rotation.pause_reste.is_some();
        match signal::begin_hold(stop, already) {
            Err(answer) => {
                let _ = app.interface.veille.finish_begin(answer, None);
                crate::diag::log("veille: stop, aucun cache");
            }
            Ok(hold) => {
                if hold.we_paused {
                    let _ = app.set_pause(true);
                }
                if app
                    .interface
                    .veille
                    .finish_begin(Answer::Frozen, Some(hold))
                {
                    let _ = app.set_pause(false);
                    crate::diag::log("veille: gel annule, client parti");
                } else {
                    crate::diag::log("veille: gel video et minuterie");
                }
            }
        }
    } else if app
        .interface
        .veille
        .take_hold()
        .is_some_and(signal::should_resume)
    {
        let _ = app.set_pause(false);
        app.interface.veille.finish_end();
        crate::diag::log("veille: reprise");
    } else {
        app.interface.veille.finish_end();
    }
}

/// Garde de fin : la reprise part quand la veille quitte, même en erreur.
pub(crate) struct ResumeOnDrop;

impl Drop for ResumeOnDrop {
    fn drop(&mut self) {
        signal_end();
    }
}

/// Demande à l'instance. `None` : pas d'instance (phase 1).
pub(crate) fn contact() -> Option<Result<ResumeOnDrop, Answer>> {
    let line = exchange(signal::LINE_BEGIN)?;
    match signal::parse_answer(&line)? {
        Answer::Stop => Some(Err(Answer::Stop)),
        Answer::Frozen => Some(Ok(ResumeOnDrop)),
    }
}

pub(crate) fn answer_of(contacted: &Option<Result<ResumeOnDrop, Answer>>) -> Option<Answer> {
    match contacted {
        Some(Ok(_)) => Some(Answer::Frozen),
        Some(Err(answer)) => Some(*answer),
        None => None,
    }
}

fn signal_end() {
    let _ = exchange(signal::LINE_END);
}

fn pipe_connected(result: windows::core::Result<()>) -> bool {
    match result {
        Ok(()) => true,
        // Le client a connecté avant ConnectNamedPipe : ERROR_PIPE_CONNECTED (535).
        Err(err) => (err.code().0 as u32 & 0xFFFF) == 535,
    }
}

fn listen(inbox: Arc<Inbox>, ctx: egui::Context) {
    loop {
        let Some(pipe) = create_pipe() else {
            std::thread::sleep(WAIT);
            continue;
        };
        let connected = unsafe { pipe_connected(ConnectNamedPipe(pipe, None)) };
        if !connected {
            close_pipe(pipe);
            continue;
        }
        if let Some(line) = read_line(pipe) {
            if signal::parse_request(&line) == Some(true) {
                serve_begin(&inbox, &ctx, pipe);
            } else if signal::parse_request(&line) == Some(false) {
                serve_end(&inbox, &ctx, pipe);
            }
        }
        close_pipe(pipe);
    }
}

fn serve_begin(inbox: &Inbox, ctx: &egui::Context, pipe: HANDLE) {
    {
        let Ok(mut phase) = inbox.phase.lock() else {
            return;
        };
        if *phase != Phase::Idle {
            return;
        }
        *phase = Phase::BeginWanted;
    }
    ctx.request_repaint();
    let answer = wait_answer(inbox);
    if let Some(answer) = answer {
        let _ = write_line(pipe, signal::encode_answer(answer));
    }
}

fn wait_answer(inbox: &Inbox) -> Option<Answer> {
    let Ok(phase) = inbox.phase.lock() else {
        return None;
    };
    let (mut phase, _) = inbox
        .cv
        .wait_timeout_while(phase, WAIT, |phase| !matches!(*phase, Phase::Answer(_)))
        .ok()?;
    match *phase {
        Phase::Answer(answer) => {
            *phase = Phase::Idle;
            Some(answer)
        }
        Phase::BeginWanted | Phase::BeginWorking => {
            *phase = Phase::CancelBegin;
            inbox.cv.notify_all();
            None
        }
        _ => None,
    }
}

fn serve_end(inbox: &Inbox, ctx: &egui::Context, _pipe: HANDLE) {
    {
        let Ok(mut phase) = inbox.phase.lock() else {
            return;
        };
        *phase = Phase::EndWanted;
    }
    ctx.request_repaint();
    let Ok(phase) = inbox.phase.lock() else {
        return;
    };
    let (phase, _) = inbox
        .cv
        .wait_timeout_while(phase, WAIT, |phase| !matches!(*phase, Phase::Idle))
        .unwrap_or_else(|err| err.into_inner());
    drop(phase);
}

fn exchange(line: &str) -> Option<String> {
    let pipe = open_client()?;
    let wrote = write_line(pipe, line);
    let reply = if line == signal::LINE_BEGIN && wrote {
        read_line(pipe)
    } else if wrote {
        Some(String::new())
    } else {
        None
    };
    unsafe {
        let _ = CloseHandle(pipe);
    }
    reply
}

fn open_client() -> Option<HANDLE> {
    let wide = wide(PIPE_NAME);
    if let Some(handle) = open_file(&wide) {
        return Some(handle);
    }
    unsafe {
        if !WaitNamedPipeW(PCWSTR(wide.as_ptr()), 500).as_bool() {
            return None;
        }
    }
    open_file(&wide)
}

fn open_file(wide: &[u16]) -> Option<HANDLE> {
    unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
        .ok()
    }
}

fn create_pipe() -> Option<HANDLE> {
    let ident = crate::acp::identite::Identite::du_processus()?;
    let sddl = crate::acp::identite::sddl_allow_only(&ident)?;
    let name = wide(PIPE_NAME);
    let sddl_w = wide(&sddl);
    unsafe {
        let mut sd = PSECURITY_DESCRIPTOR::default();
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl_w.as_ptr()),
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
        let handle = CreateNamedPipeW(
            PCWSTR(name.as_ptr()),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
            1,
            64,
            64,
            WAIT.as_millis() as u32,
            Some(&sa),
        );
        crate::acp::identite::liberer_local(sd.0);
        if handle.is_invalid() || handle == INVALID_HANDLE_VALUE {
            None
        } else {
            Some(handle)
        }
    }
}

fn read_line(pipe: HANDLE) -> Option<String> {
    let mut buf = [0u8; 64];
    let mut read = 0u32;
    let ok = unsafe { ReadFile(pipe, Some(&mut buf), Some(&mut read), None).is_ok() };
    if !ok || read == 0 {
        return None;
    }
    let text = String::from_utf8_lossy(&buf[..read as usize]).to_string();
    Some(text)
}

fn write_line(pipe: HANDLE, line: &str) -> bool {
    let bytes = format!("{line}\n").into_bytes();
    let mut written = 0u32;
    let ok = unsafe { WriteFile(pipe, Some(&bytes), Some(&mut written), None).is_ok() };
    if ok {
        unsafe {
            let _ = FlushFileBuffers(pipe);
        }
    }
    ok && written as usize == bytes.len()
}

fn close_pipe(pipe: HANDLE) {
    unsafe {
        let _ = DisconnectNamedPipe(pipe);
        let _ = CloseHandle(pipe);
    }
}

fn wide(text: &str) -> Vec<u16> {
    std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}
