// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/dev_roots/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/dev_roots/authority.rs"]
pub mod authority;

pub use authority::Authority;
