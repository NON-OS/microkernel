// NONOS Operating System (AGPL-3.0-or-later)
//! `crate::memory::iommu::reserved`, the path the kernel parser names its
//! reserved ranges by, over the range type of the kernel.

pub mod iommu {
    pub mod reserved {
        pub use crate::reserved_range::ReservedRange;
    }
}

/// The layout of the kernel its handoff record reads by, as the stage mounts it.
#[path = "../../../src/memory/layout/constants/regions.rs"]
pub mod layout;
