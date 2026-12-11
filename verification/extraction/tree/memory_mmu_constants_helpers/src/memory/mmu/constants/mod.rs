// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/mmu/constants/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/mmu/constants/helpers.rs"]
pub mod helpers;

#[path = "../../../../../../../../src/memory/mmu/constants/pte.rs"]
pub mod pte;

pub use helpers::*;
pub use pte::*;
