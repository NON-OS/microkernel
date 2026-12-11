// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/uefi/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/uefi/types/guid.rs"]
pub mod guid;

pub use guid::Guid;
