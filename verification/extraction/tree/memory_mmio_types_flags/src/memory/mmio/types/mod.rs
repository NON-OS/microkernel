// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/mmio/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/mmio/types/flags.rs"]
pub mod flags;

pub use flags::MmioFlags;
