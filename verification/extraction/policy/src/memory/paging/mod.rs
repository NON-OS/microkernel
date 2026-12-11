// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/constants/` this crate reaches, each included by #[path].
// The real paging constants; the permission types resolve them by this path.
#[path = "../../../../../../src/memory/paging/constants/mod.rs"]
pub mod constants;

pub mod types;
