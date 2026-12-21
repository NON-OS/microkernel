// NONOS Operating System (AGPL-3.0-or-later)
//! The JSON of the capsule, as it ships: the readers the directory code is
//! written against, and the writer of the gateway's control frames.

#[path = "../../../capsule_net_nym/src/json/mod.rs"]
mod capsule;
pub use capsule::*;
