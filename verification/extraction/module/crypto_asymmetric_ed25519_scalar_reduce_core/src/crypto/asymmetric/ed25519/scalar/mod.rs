// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/ed25519/scalar/` this crate reaches, each included by #[path].

pub mod reduce;

pub(crate) use reduce::sc_reduce_mod_l;
