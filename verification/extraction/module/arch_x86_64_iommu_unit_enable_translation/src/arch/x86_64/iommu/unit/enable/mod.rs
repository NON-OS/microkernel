// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/unit/enable/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/enable/translation.rs"]
pub mod translation;

pub use translation::enable_translation;
