// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/enroll/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/enroll/error.rs"]
pub mod error;

pub use error::EnrollError;
