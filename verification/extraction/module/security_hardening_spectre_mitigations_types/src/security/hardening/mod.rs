// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/hardening/` this crate reaches, each included by #[path].

pub mod spectre_mitigations;

pub use spectre_mitigations::{CpuVulnerabilities, MitigationStatus};
