// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/image_ceiling/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/image_ceiling/rule.rs"]
pub mod rule;

pub use rule::gate;
