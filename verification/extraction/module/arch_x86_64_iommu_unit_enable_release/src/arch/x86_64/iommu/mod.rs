// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/iommu/regs/mod.rs"]
pub mod regs;

pub mod types;

pub mod unit;
