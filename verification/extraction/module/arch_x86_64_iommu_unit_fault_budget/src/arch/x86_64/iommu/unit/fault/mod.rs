// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/unit/fault/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/fault/budget.rs"]
pub mod budget;

pub use budget::{Budget, LINES_PER_POLL};
