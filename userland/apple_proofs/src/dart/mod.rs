// NONOS Operating System (AGPL-3.0-or-later)
//! The DART files that only compute; `window` is the kernel alone.

/// The set as the IOMMU contract calls it, over the DART of `dma_bench`.
#[cfg(test)]
#[path = "../../../../src/arch/aarch64/iommu/dart/backend"]
pub mod backend {
    mod calls;
    mod frames;
    mod left;
    mod state {
        pub use crate::dma_bench::with;
    }
    pub use calls::{allocate_domain, attach_device, detach_device, free_domain, map, unmap};
}
#[path = "../../../../src/arch/aarch64/iommu/dart/geometry.rs"]
pub mod geometry;
#[path = "../../../../src/arch/aarch64/iommu/dart/left.rs"]
pub mod left;
#[path = "../../../../src/arch/aarch64/iommu/dart/pte.rs"]
pub mod pte;
#[path = "../../../../src/arch/aarch64/iommu/dart/refused.rs"]
pub mod refused;
#[path = "../../../../src/arch/aarch64/iommu/dart/regs.rs"]
pub mod regs;
#[path = "../../../../src/arch/aarch64/iommu/dart/set.rs"]
pub mod set;
#[path = "../../../../src/arch/aarch64/iommu/dart/set_domain.rs"]
pub mod set_domain;
#[path = "../../../../src/arch/aarch64/iommu/dart/set_domains.rs"]
mod set_domains;
#[path = "../../../../src/arch/aarch64/iommu/dart/set_map.rs"]
mod set_map;
#[path = "../../../../src/arch/aarch64/iommu/dart/set_off.rs"]
mod set_off;
#[path = "../../../../src/arch/aarch64/iommu/dart/set_unit.rs"]
pub mod set_unit;
#[path = "../../../../src/arch/aarch64/iommu/dart/table.rs"]
pub mod table;
#[path = "../../../../src/arch/aarch64/iommu/dart/table_free.rs"]
mod table_free;
#[path = "../../../../src/arch/aarch64/iommu/dart/table_types.rs"]
pub mod table_types;
#[path = "../../../../src/arch/aarch64/iommu/dart/unit.rs"]
pub mod unit;
#[path = "../../../../src/arch/aarch64/iommu/dart/unit_fault.rs"]
pub mod unit_fault;
#[path = "../../../../src/arch/aarch64/iommu/dart/unit_types.rs"]
pub mod unit_types;
#[path = "../../../../src/arch/aarch64/iommu/dart/was.rs"]
pub mod was;
