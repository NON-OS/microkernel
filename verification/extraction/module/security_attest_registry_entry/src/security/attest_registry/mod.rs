// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/attest_registry/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/attest_registry/entry.rs"]
pub mod entry;

pub use entry::AttestedCapsule;
