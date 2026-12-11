// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/cpu_random/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/arch/cpu_random/available.rs"]
pub mod available;

pub(crate) use available::{entropy_available, random_available};
