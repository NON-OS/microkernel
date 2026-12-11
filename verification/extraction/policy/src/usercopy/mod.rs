// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/usercopy/` this crate reaches, each included by #[path].
// The real user-copy error type and range policy from src/usercopy.
#[path = "../../../../../src/usercopy/error.rs"]
pub mod error;

#[path = "../../../../../src/usercopy/policy.rs"]
pub mod policy;
