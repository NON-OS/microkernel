// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/quote/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/quote/command.rs"]
pub mod command;

#[path = "../../../../../../../../src/security/tpm/quote/consts.rs"]
pub mod consts;

#[path = "../../../../../../../../src/security/tpm/quote/pcr.rs"]
pub mod pcr;

pub use command::build_quote;
pub use consts::TPM_GENERATED_VALUE;
