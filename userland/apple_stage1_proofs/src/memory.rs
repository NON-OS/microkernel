// NONOS Operating System (AGPL-3.0-or-later)
//! `crate::memory::iommu::reserved`, the path the kernel parser names its
//! reserved ranges by, over the range type of the kernel.

pub mod iommu {
    pub mod reserved {
        pub use crate::reserved_range::ReservedRange;
    }
}
