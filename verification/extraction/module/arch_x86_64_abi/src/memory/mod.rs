// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/memory/addr/mod.rs"]
pub mod addr;

pub use addr::{PhysAddr, VirtAddr};
