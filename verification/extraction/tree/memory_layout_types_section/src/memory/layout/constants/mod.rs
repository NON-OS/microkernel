// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/layout/constants/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/layout/constants/page.rs"]
pub mod page;

pub use page::*;
