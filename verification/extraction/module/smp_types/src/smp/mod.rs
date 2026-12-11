// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/smp/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/smp/boot_claim.rs"]
pub mod boot_claim;

#[path = "../../../../../../src/smp/cpu_descriptor.rs"]
pub mod cpu_descriptor;

#[path = "../../../../../../src/smp/cpu_stage.rs"]
pub mod cpu_stage;

#[path = "../../../../../../src/smp/types.rs"]
pub mod types;

pub use cpu_stage::*;
pub use types::*;
