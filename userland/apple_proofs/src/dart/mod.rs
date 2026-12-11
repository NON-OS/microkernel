// NONOS Operating System (AGPL-3.0-or-later)
//! The DART files that only compute; `window` is the kernel alone.

#[path = "../../../../src/arch/aarch64/iommu/dart/geometry.rs"]
pub mod geometry;
#[path = "../../../../src/arch/aarch64/iommu/dart/pte.rs"]
pub mod pte;
#[path = "../../../../src/arch/aarch64/iommu/dart/regs.rs"]
pub mod regs;
#[path = "../../../../src/arch/aarch64/iommu/dart/table.rs"]
pub mod table;
#[path = "../../../../src/arch/aarch64/iommu/dart/table_types.rs"]
pub mod table_types;
#[path = "../../../../src/arch/aarch64/iommu/dart/unit.rs"]
pub mod unit;
#[path = "../../../../src/arch/aarch64/iommu/dart/unit_fault.rs"]
pub mod unit_fault;
#[path = "../../../../src/arch/aarch64/iommu/dart/unit_types.rs"]
pub mod unit_types;
