// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/phys/constants/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/phys/constants/helpers.rs"]
pub mod helpers;

#[path = "../../../../../../../../src/memory/phys/constants/pages.rs"]
pub mod pages;

pub use helpers::*;
pub use pages::*;
