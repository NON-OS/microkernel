// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/device_secret/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/device_secret/consts.rs"]
pub mod consts;

#[path = "../../../../../../../../src/security/tpm/device_secret/digest.rs"]
pub mod digest;
