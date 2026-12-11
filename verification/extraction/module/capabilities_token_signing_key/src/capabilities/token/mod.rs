// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/capabilities/token/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/capabilities/token/signing_key.rs"]
pub mod signing_key;

pub use signing_key::{set_signing_key, signing_key};
