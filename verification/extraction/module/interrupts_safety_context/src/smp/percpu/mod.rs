// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/smp/percpu/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/smp/percpu/layout.rs"]
pub mod layout;

#[path = "../../../../../../../src/smp/percpu/types.rs"]
pub mod types;

pub use types::{PerCpuData, ASID_NONE};
