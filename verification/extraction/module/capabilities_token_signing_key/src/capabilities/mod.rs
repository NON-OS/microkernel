// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/capabilities/` this crate reaches, each included by #[path].

pub mod token;

pub use token::{set_signing_key, signing_key};
