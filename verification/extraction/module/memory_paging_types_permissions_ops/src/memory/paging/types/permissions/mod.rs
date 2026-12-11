// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/types/permissions/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/memory/paging/types/permissions/flags.rs"]
pub mod flags;

#[path = "../../../../../../../../../src/memory/paging/types/permissions/ops.rs"]
pub mod ops;

pub use flags::PagePermissions;
