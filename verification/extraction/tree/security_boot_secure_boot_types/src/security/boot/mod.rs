// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/boot/` this crate reaches, each included by #[path].

pub mod secure_boot;

pub use secure_boot::{AttestationReport, BootMeasurements, SecureBootError, SecureBootPolicy, SecureBootResult, SecureBootStats, TrustedBootKeys, TrustedKey};
