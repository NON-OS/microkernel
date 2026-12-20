// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/ed25519/` this crate reaches, each included by #[path].

pub mod field;

pub(crate) use field::{fe_frombytes};
