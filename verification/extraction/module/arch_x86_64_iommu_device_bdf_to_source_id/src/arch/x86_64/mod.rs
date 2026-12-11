// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/` this crate reaches, each included by #[path].

pub mod iommu;

pub use iommu::types::{DomainId as IommuDomainId, SourceId as IommuSourceId};
