// NONOS Operating System (AGPL-3.0-or-later)

pub mod shootdown;

#[path = "../../../../../../../../src/memory/paging/manager/tlb_scope.rs"]
pub mod tlb_scope;

pub use shootdown::{ASID_KERNEL};
