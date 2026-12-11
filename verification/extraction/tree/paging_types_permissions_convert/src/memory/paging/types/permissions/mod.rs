// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/types/permissions/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/memory/paging/types/permissions/convert.rs"]
pub mod convert;

#[path = "../../../../../../../../../src/memory/paging/types/permissions/flags.rs"]
pub mod flags;

pub use flags::PagePermissions;
