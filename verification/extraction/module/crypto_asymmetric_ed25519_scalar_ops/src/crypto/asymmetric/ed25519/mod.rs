// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/ed25519/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/asymmetric/ed25519/field/mod.rs"]
pub mod field;

pub mod scalar;

pub(crate) use field::{fe_frombytes, fe_tobytes};
