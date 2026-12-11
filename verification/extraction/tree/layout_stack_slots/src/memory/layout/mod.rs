// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/layout/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/layout/constants/mod.rs"]
pub mod constants;

pub mod manager;

pub use constants::*;
pub use manager::*;
