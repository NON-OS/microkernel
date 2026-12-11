// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/unit/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/iommu/unit/access.rs"]
pub mod access;

pub mod invalidate;
