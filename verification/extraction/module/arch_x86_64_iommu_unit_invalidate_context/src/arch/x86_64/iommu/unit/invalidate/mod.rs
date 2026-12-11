// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/unit/invalidate/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/invalidate/context.rs"]
pub mod context;

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/unit/invalidate/write_buffer.rs"]
pub mod write_buffer;

pub use context::invalidate_context_global;
