// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/queue/descriptor.rs"]
pub mod descriptor;

pub use descriptor::{context_global, iec_global, iec_index, iotlb_domain, iotlb_global, wait, Descriptor};
