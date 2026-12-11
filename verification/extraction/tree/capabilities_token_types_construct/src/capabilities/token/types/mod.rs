// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/capabilities/token/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/capabilities/token/types/construct.rs"]
pub mod construct;

#[path = "../../../../../../../../src/capabilities/token/types/defs.rs"]
pub mod defs;

pub use defs::CapabilityToken;
