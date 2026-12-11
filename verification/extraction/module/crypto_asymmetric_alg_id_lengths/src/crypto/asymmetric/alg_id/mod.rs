// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/alg_id/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/asymmetric/alg_id/lengths.rs"]
pub mod lengths;

#[path = "../../../../../../../../src/crypto/asymmetric/alg_id/types.rs"]
pub mod types;

pub use lengths::{pubkey_len, sig_len, ED25519_PUBKEY_BYTES, ED25519_SIG_BYTES, MAX_PUBKEY_BYTES, MAX_SIG_BYTES, MLDSA44_PUBKEY_BYTES, MLDSA44_SIG_BYTES, MLDSA65_PUBKEY_BYTES, MLDSA65_SIG_BYTES, MLDSA87_PUBKEY_BYTES, MLDSA87_SIG_BYTES};
pub use types::{AlgId, AlgIdError};
