// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/capsule_attest/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/capsule_attest/proved.rs"]
pub mod proved;

pub use proved::Proved;
