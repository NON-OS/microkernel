// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/core/api/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/core/api/memory.rs"]
pub mod memory;

pub use memory::{secure_zero};
