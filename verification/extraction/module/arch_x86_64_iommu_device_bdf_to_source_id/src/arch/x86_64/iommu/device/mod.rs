// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/device/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/iommu/device/bdf_to_source_id.rs"]
pub mod bdf_to_source_id;

pub use bdf_to_source_id::bdf_to_source_id;
