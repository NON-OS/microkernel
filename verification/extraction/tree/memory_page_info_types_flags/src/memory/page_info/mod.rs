// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/page_info/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/page_info/constants.rs"]
pub mod constants;

pub mod types;

pub use types::*;
