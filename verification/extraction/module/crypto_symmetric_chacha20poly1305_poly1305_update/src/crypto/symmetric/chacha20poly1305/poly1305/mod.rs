// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/symmetric/chacha20poly1305/poly1305/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/crypto/symmetric/chacha20poly1305/poly1305/core.rs"]
pub mod core;

#[path = "../../../../../../../../../src/crypto/symmetric/chacha20poly1305/poly1305/types.rs"]
pub mod types;

#[path = "../../../../../../../../../src/crypto/symmetric/chacha20poly1305/poly1305/update.rs"]
pub mod update;

pub(crate) use types::Poly1305;
