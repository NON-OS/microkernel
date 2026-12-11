// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/asymmetric/p256/scalar/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/crypto/asymmetric/p256/scalar/types.rs"]
pub mod types;

pub use types::Scalar;
