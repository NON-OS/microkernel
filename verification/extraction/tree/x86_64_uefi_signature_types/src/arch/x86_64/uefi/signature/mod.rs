// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/uefi/signature/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/uefi/signature/types.rs"]
pub mod types;

pub use types::{SignatureEntry, SignatureList};
