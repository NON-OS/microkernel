// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/keyring_capsule/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/keyring_capsule/error.rs"]
pub mod error;

pub use error::KeyringCapsuleError;
