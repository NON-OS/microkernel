// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/amd_vi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/iommu/amd_vi/dte.rs"]
pub mod dte;

#[path = "../../../../../../../../../src/arch/x86_64/iommu/amd_vi/intr_format.rs"]
pub mod intr_format;

#[path = "../../../../../../../../../src/arch/x86_64/iommu/amd_vi/intr_rule.rs"]
pub mod intr_rule;
