// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/gdt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/gdt/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/arch/x86_64/gdt/error.rs"]
pub mod error;

#[path = "../../../../../../../../src/arch/x86_64/gdt/tss_struct.rs"]
pub mod tss_struct;

pub use constants::*;
pub use error::GdtError;
