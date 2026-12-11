// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/crypto_capsule/` this crate reaches, each included by #[path].

pub mod client;

#[path = "../../../../../../../src/security/crypto_capsule/error.rs"]
pub mod error;

pub use error::CryptoCapsuleError;
