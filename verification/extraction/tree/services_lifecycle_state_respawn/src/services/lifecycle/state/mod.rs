// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/services/lifecycle/state/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/services/lifecycle/state/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/services/lifecycle/state/respawn.rs"]
pub mod respawn;

#[path = "../../../../../../../../src/services/lifecycle/state/types.rs"]
pub mod types;

pub use types::CapsuleState;
