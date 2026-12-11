// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/` this crate reaches, each included by #[path].

pub mod riscv64;

pub use riscv64::*;
