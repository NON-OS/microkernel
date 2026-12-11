// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/ed25519/scalar/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/crypto/asymmetric/ed25519/scalar/constants.rs"]
pub mod constants;

pub(crate) use constants::{clamp_scalar, L};
