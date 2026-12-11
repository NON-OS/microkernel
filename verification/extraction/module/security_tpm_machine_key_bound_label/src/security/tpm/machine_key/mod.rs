// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/machine_key/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/machine_key/bound_label.rs"]
pub mod bound_label;

pub use bound_label::{bound_label, BOUND_PREFIX};
