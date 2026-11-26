// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/invalidate/iotlb.rs"]
pub mod iotlb;

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/invalidate/write_buffer.rs"]
pub mod write_buffer;

pub use iotlb::invalidate_iotlb_global;
