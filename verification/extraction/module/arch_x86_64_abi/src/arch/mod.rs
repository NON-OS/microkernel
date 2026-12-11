// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/arch/abi.rs"]
pub mod abi;

pub mod x86_64;

pub use abi::ArchOps;
pub use x86_64::*;
