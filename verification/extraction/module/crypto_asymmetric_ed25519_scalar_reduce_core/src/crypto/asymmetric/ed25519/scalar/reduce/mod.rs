// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/ed25519/scalar/reduce/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/crypto/asymmetric/ed25519/scalar/reduce/carry.rs"]
pub mod carry;

#[path = "../../../../../../../../../../src/crypto/asymmetric/ed25519/scalar/reduce/core.rs"]
pub mod core;

#[path = "../../../../../../../../../../src/crypto/asymmetric/ed25519/scalar/reduce/limbs.rs"]
pub mod limbs;

#[path = "../../../../../../../../../../src/crypto/asymmetric/ed25519/scalar/reduce/pack.rs"]
pub mod pack;

pub(crate) use core::sc_reduce_mod_l;
