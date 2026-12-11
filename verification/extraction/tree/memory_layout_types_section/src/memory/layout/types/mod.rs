// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/layout/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/layout/types/section.rs"]
pub mod section;

pub use section::Section;
