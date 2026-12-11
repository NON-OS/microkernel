// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/process/scheduler/task/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/process/scheduler/task/types/affinity.rs"]
pub mod affinity;

pub use affinity::CpuAffinity;
