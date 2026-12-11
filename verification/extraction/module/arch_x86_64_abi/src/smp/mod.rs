// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/smp/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/smp/boot_claim.rs"]
pub mod boot_claim;

#[path = "../../../../../../src/smp/constants.rs"]
pub mod constants;

#[path = "../../../../../../src/smp/cpu_descriptor.rs"]
pub mod cpu_descriptor;

#[path = "../../../../../../src/smp/cpu_stage.rs"]
pub mod cpu_stage;

#[path = "../../../../../../src/smp/sole_cpu.rs"]
pub mod sole_cpu;

#[path = "../../../../../../src/smp/state.rs"]
pub mod state;

#[path = "../../../../../../src/smp/types.rs"]
pub mod types;

pub use constants::*;
pub use cpu_stage::*;
pub use sole_cpu::sole_cpu_apic_id;
pub(crate) use state::{cpu_count, cpu_is_offline, cpu_is_online, cpu_is_starting, cpus_online};
pub use types::*;
