// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/addr/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/addr/phys.rs"]
pub mod phys;

#[path = "../../../../../../../src/memory/addr/virt.rs"]
pub mod virt;

pub use phys::PhysAddr;
pub use virt::VirtAddr;
