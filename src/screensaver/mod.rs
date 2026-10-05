//! Écran de veille Windows : le même programme, lancé par le système.
//!
//! Phase 1 : Vitral fermé, cache seul. Phase 2 : si une instance tourne,
//! un signal gèle la session ou refuse le cache. La fenêtre n'est pas ramenée.

mod args;
mod coverage;
mod host;
mod paint;
mod read_state;
mod registry;
mod session;
mod signal;
mod windows;

pub(crate) use args::parse_mode;
pub(crate) use host::{apply_pending, Host};
pub(crate) use registry::{apply, is_enabled, reparer_chemin_scr, ApplyError};
pub(crate) use session::run;
