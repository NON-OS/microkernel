// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/arch/x86_64/abi.rs"]
pub mod abi;

pub mod interrupt;

pub mod time;
