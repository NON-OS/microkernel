// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/smp/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/smp/cpu_stage.rs"]
pub mod cpu_stage;

pub use cpu_stage::*;
