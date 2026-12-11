// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/unit/fault/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/fault/record.rs"]
pub mod record;

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/fault/take.rs"]
pub mod take;

pub use record::FaultRecord;
