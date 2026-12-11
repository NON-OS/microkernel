// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/addr/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/addr/phys.rs"]
pub mod phys;

pub use phys::PhysAddr;
