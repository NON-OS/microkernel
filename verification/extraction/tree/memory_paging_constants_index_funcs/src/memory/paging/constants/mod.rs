// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/constants/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/paging/constants/index_funcs.rs"]
pub mod index_funcs;

#[path = "../../../../../../../../src/memory/paging/constants/pt_index.rs"]
pub mod pt_index;

pub use index_funcs::*;
pub use pt_index::*;
