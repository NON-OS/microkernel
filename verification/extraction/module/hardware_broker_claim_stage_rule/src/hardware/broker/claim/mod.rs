// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/claim/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/claim/stage_rule.rs"]
pub mod stage_rule;

#[path = "../../../../../../../../src/hardware/broker/claim/types.rs"]
pub mod types;

pub use types::{Claim, ClaimError};
