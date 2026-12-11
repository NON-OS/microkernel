// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/arch/port_io/mod.rs"]
pub mod port_io;

pub mod x86_64;

pub use x86_64::*;
