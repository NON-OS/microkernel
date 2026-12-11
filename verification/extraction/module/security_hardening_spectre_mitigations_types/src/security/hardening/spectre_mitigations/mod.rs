// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/hardening/spectre_mitigations/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/types.rs"]
pub mod types;

pub use types::{CpuVulnerabilities, MitigationStatus};
