// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/heap/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/heap/types/header.rs"]
pub mod header;

pub use header::AllocationHeader;
