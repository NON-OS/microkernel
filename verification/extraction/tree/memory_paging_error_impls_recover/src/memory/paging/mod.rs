// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/` this crate reaches, each included by #[path].

pub mod error;

pub use error::{PagingError, PagingResult};
