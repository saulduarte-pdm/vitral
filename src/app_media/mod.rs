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

pub(crate) use decisions::{
    decider_action_ban, etats_ban_ecrans, etats_favoris_ecrans, etats_historique,
    historique_entree_disparue, ActionBan, EffetBan, HISTORIQUE_MAX,
};
