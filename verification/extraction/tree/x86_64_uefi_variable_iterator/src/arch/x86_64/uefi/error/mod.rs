// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/uefi/error/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/uefi/error/types.rs"]
pub mod types;

pub use types::{UefiError, UefiResult};
