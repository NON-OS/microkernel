// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/amd_vi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/iommu/amd_vi/pte.rs"]
pub mod pte;

#[path = "../../../../../../../../../src/arch/x86_64/iommu/amd_vi/pte_child.rs"]
pub mod pte_child;
