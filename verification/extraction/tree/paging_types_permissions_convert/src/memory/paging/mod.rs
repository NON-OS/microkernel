// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/paging/constants/mod.rs"]
pub mod constants;

pub mod types;

pub use constants::*;
pub use types::{PagePermissions};
