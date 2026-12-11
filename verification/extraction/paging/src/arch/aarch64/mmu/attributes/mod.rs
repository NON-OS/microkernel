// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/aarch64/mmu/attributes/` this crate reaches, each included by #[path].
// The memory-type enum the aarch64 leaf builder selects a MAIR slot from. It is
// the only thing outside the descriptor tree that builder needs.
#[path = "../../../../../../../../src/arch/aarch64/mmu/attributes/kind.rs"]
pub mod kind;
