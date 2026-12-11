// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/smp/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/smp/boot_claim.rs"]
pub mod boot_claim;

#[path = "../../../../../../src/smp/types.rs"]
pub mod types;

pub use types::*;
