// NONOS Operating System (AGPL-3.0-or-later)
//! The IOMMU contract of the kernel, unmodified, with the DART set behind it
//! (dart/mod.rs), over the frame allocator of `dma_bench`.

#[path = "../../../../src/memory/addr"]
pub mod addr {
    mod phys;
    pub use phys::PhysAddr;
}

pub mod phys {
    pub use crate::dma_bench::{alloc_contiguous, free_contiguous, AllocFlags};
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
        pub use crate::dart::backend::*;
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
