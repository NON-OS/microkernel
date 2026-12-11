// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/remap/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/iommu/remap/msi.rs"]
pub mod msi;

pub use msi::{handle, remapped, MsiMessage};
