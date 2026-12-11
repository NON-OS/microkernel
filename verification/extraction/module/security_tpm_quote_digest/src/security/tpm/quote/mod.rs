// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/quote/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/quote/digest.rs"]
pub mod digest;

#[path = "../../../../../../../../src/security/tpm/quote/error.rs"]
pub mod error;

pub use digest::{covered, Covered};
pub use error::QuoteError;
