// NONOS Operating System (AGPL-3.0-or-later)
//! The IOMMU contract of the kernel, unmodified, with the SMMUv3 driver
//! behind it, over the frames of `bench`.

#[path = "../../../../src/memory/addr"]
pub mod addr {
    mod phys;
    pub use phys::PhysAddr;
}
pub mod mmio {
    pub use crate::bench::map_device_memory;
}
pub mod frame_alloc {
    pub mod manager {
        pub use crate::bench::{allocate_frame, deallocate_frame};
    }
}
#[path = "../../../../src/memory/iommu"]
pub mod iommu {
    mod device;
    mod domain;
    mod domain_id;
    mod domain_map;
    mod error;
    mod protection;

    mod backend {
        pub use crate::smmu::*;
    }
    mod posture {
        pub fn report_if_identity_moved() {}
    }

    pub use device::DeviceAddress;
    pub use domain::IommuDomain;
    pub use domain_id::DomainId;
    pub use error::IommuError;
    pub use protection::IommuProtection;
}
