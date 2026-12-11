// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/machine_key/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/machine_key/error.rs"]
pub mod error;

pub use error::KeyError;
