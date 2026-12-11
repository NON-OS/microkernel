// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/paging/types/page_size.rs"]
pub mod page_size;

pub use page_size::PageSize;
