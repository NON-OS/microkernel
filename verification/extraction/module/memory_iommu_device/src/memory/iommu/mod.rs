// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/iommu/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/iommu/device.rs"]
pub mod device;

pub use device::DeviceAddress;
