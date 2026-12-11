// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/quote/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/quote/attest.rs"]
pub mod attest;

#[path = "../../../../../../../../src/security/tpm/quote/consts.rs"]
pub mod consts;

#[path = "../../../../../../../../src/security/tpm/quote/error.rs"]
pub mod error;

pub use attest::check_attest;
pub use consts::TPM_GENERATED_VALUE;
pub use error::QuoteError;
