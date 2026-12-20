// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/ed25519/field/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/crypto/asymmetric/ed25519/field/arithmetic.rs"]
pub mod arithmetic;

#[path = "../../../../../../../../../src/crypto/asymmetric/ed25519/field/carry.rs"]
pub mod carry;

#[path = "../../../../../../../../../src/crypto/asymmetric/ed25519/field/power.rs"]
pub mod power;

#[path = "../../../../../../../../../src/crypto/asymmetric/ed25519/field/types.rs"]
pub mod types;

pub(crate) use arithmetic::{fe_mul, fe_sq};
pub(crate) use power::{fe_invert, fe_pow2523};
pub(crate) use types::{fe_copy, Fe};
