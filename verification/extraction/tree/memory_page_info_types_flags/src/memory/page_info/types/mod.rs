// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/page_info/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/page_info/types/flags.rs"]
pub mod flags;

pub use flags::PageFlags;
