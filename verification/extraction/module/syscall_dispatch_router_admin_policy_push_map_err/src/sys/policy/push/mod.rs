// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/sys/policy/push/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/sys/policy/push/error.rs"]
pub mod error;

pub use error::PolicyPushError;
