// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/symmetric/aes/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/symmetric/aes/core.rs"]
pub mod core;

pub use core::{INV_SBOX, SBOX};
