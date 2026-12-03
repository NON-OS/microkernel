// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/iommu/remap/msi.rs"]
pub mod msi;

pub use msi::{handle, remapped, MsiMessage};
