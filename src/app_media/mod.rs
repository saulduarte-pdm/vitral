//! Application des fonds d'ecran et gestion du cycle de vie des videos.
//!
//! Regroupe les methodes de `App` qui appliquent un media (image ou video) a
//! un ecran, gerent la mise au noir volontaire, pilotent les sessions video
//! (lancement, fin de vie, ban/recyclage) et orchestrent la rotation (lot
//! suivant, lot precedent, rearmement du timer).

mod actions;
mod decisions;
mod lot;
mod pose;
mod sessions;
mod voies;

pub(crate) use decisions::{EffetBan, HISTORIQUE_MAX};
pub(crate) use voies::{refus_pose, Refus, SourceChoix, Verdict, VoiesState, VueVoie};
