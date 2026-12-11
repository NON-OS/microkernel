// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/regs/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/iommu/regs/cap/mod.rs"]
pub mod cap;

pub mod offsets;

#[path = "../../../../../../../../../src/arch/x86_64/iommu/regs/window.rs"]
pub mod window;
