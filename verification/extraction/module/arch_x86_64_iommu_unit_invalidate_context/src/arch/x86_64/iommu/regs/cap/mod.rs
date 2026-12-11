// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/regs/cap/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/regs/cap/behaviour.rs"]
pub mod behaviour;

pub use behaviour::{caching_mode, has_protected_regions, page_walk_coherent, requires_write_buffer_flush, zero_length_read};
