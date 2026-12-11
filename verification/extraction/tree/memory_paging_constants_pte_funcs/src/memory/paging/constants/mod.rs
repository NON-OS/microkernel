// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/constants/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/paging/constants/pte_funcs.rs"]
pub mod pte_funcs;

pub use pte_funcs::*;
