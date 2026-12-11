// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/types/` this crate reaches, each included by #[path].

pub mod permissions;

pub use permissions::PagePermissions;
