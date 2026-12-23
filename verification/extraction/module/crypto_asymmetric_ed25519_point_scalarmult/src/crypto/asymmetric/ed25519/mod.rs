// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/ed25519/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/asymmetric/ed25519/equation.rs"]
pub mod equation;

#[path = "../../../../../../../../src/crypto/asymmetric/ed25519/field/mod.rs"]
pub mod field;

#[path = "../../../../../../../../src/crypto/asymmetric/ed25519/point/mod.rs"]
pub mod point;

#[path = "../../../../../../../../src/crypto/asymmetric/ed25519/scalar/mod.rs"]
pub mod scalar;

pub(crate) use field::{fe_frombytes, fe_tobytes};
pub(crate) use point::ge_unpack;
