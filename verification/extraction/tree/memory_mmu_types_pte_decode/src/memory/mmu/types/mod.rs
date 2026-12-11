// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/mmu/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/mmu/types/pte.rs"]
pub mod pte;

#[path = "../../../../../../../../src/memory/mmu/types/pte_decode.rs"]
pub mod pte_decode;

pub use pte::PageTableEntry;
