// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/encryption/sme/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/encryption/sme/enable_sme.rs"]
pub mod enable_sme;

pub use enable_sme::enable_sme;
