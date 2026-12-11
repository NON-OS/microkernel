// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/iommu/regs/offsets/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/iommu/regs/offsets/queue.rs"]
pub mod queue;

pub use queue::{iqa_value, queue_free, queue_index, queue_next, queue_offset, queue_slot, FSTS_ICE, FSTS_IQE, FSTS_ITE, GCMD_QIE, GSTS_QIES, IQA, IQH, IQT, QUEUE_ENTRIES};
