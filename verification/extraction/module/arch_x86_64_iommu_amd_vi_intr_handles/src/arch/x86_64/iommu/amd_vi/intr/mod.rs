// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/amd_vi/intr/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/amd_vi/intr/handles.rs"]
pub mod handles;

pub use handles::is_amd;
