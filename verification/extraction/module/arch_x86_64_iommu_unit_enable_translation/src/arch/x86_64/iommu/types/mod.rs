// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/iommu/types/error.rs"]
pub mod error;

pub use error::VtdError;
