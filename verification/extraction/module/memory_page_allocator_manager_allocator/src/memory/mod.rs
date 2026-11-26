// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../src/memory/addr/mod.rs"]
pub mod addr;

pub mod page_allocator;

pub use addr::{PhysAddr, VirtAddr};
