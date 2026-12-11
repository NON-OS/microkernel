// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/error/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/paging/error/impls_recover.rs"]
pub mod impls_recover;

#[path = "../../../../../../../../src/memory/paging/error/types.rs"]
pub mod types;

pub use types::{PagingError, PagingResult};
