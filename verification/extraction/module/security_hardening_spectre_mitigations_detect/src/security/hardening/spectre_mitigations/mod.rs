// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/hardening/spectre_mitigations/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/cpuid.rs"]
pub mod cpuid;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/detect.rs"]
pub mod detect;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/msr.rs"]
pub mod msr;

#[path = "../../../../../../../../src/security/hardening/spectre_mitigations/types.rs"]
pub mod types;

pub use detect::detect_vulnerabilities;
pub use types::{CpuVulnerabilities, MitigationStatus};
