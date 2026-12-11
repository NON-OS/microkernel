// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/capabilities/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/capabilities/types/defs.rs"]
pub mod defs;

#[path = "../../../../../../../src/capabilities/types/table.rs"]
pub mod table;

pub use defs::Capability;
