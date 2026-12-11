// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/process/context/full/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/process/context/full/definition.rs"]
pub mod definition;

pub mod restore;

pub use definition::Context;
