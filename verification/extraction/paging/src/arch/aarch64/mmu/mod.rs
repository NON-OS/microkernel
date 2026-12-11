// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/aarch64/mmu/` this crate reaches, each included by #[path].
pub mod attributes;

pub use attributes::kind::MemoryType;
