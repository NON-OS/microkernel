// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/thought/grant/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/thought/grant/check.rs"]
pub mod check;

#[path = "../../../../../../../src/thought/grant/types.rs"]
pub mod types;

pub use check::check;
pub use types::{Grants, Label, Refusal, Request};
