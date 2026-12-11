// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/uefi/variable/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/uefi/variable/variable.rs"]
pub mod variable;

pub use variable::UefiVariable;
