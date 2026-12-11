// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/tpm/error.rs"]
pub mod error;

pub mod machine_key;
