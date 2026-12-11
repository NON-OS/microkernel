// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/hardening/` this crate reaches, each included by #[path].

pub mod spectre_mitigations;

pub use spectre_mitigations::{ibpb, rsb_clear, rsb_fill};
