// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/ed25519/scalar/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/crypto/asymmetric/ed25519/scalar/ops.rs"]
pub mod ops;

pub mod reduce;

pub(crate) use ops::{sc_addmul_mod_l, sc_ge};
pub(crate) use reduce::sc_reduce_mod_l;
