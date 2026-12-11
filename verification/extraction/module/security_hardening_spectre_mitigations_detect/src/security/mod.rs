// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/` this crate reaches, each included by #[path].

pub mod hardening;

pub use hardening::{detect_vulnerabilities, CpuVulnerabilities, MitigationStatus};
