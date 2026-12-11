// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/phys/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/phys/constants/mod.rs"]
pub mod constants;

#[path = "../../../../../../../src/memory/phys/usable_span.rs"]
pub mod usable_span;

pub use constants::*;
