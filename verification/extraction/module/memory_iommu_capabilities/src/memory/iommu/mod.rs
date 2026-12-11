// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/iommu/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/memory/iommu/capabilities.rs"]
pub mod capabilities;

#[path = "../../../../../../../src/memory/iommu/vendor.rs"]
pub mod vendor;

pub use capabilities::IommuCapabilities;
pub use vendor::IommuVendor;
