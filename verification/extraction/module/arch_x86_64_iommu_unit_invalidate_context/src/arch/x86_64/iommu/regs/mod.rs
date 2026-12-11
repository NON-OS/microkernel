// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/regs/` this crate reaches, each included by #[path].

pub mod cap;

#[path = "../../../../../../../../../src/arch/x86_64/iommu/regs/offsets/mod.rs"]
pub mod offsets;
