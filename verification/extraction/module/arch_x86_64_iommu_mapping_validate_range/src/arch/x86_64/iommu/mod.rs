// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/` this crate reaches, each included by #[path].

pub mod mapping;

#[path = "../../../../../../../../src/arch/x86_64/iommu/types/mod.rs"]
pub mod types;
