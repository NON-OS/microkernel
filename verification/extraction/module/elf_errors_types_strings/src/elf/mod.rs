// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/elf/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/elf/errors/mod.rs"]
pub mod errors;

pub use errors::{ElfError, ElfResult};
