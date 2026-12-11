// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/` this crate reaches, each included by #[path].

pub mod transport;

pub use transport::{tpm2_table};
