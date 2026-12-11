// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/alg_id/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/asymmetric/alg_id/types.rs"]
pub mod types;

pub use types::{AlgId, AlgIdError};
