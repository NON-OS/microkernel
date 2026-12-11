// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/manager/` this crate reaches, each included by #[path].

pub mod shootdown;

#[path = "../../../../../../../../src/memory/paging/manager/tlb_scope.rs"]
pub mod tlb_scope;

pub use shootdown::{ASID_KERNEL};
