// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/mmu/constants/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/mmu/constants/control_regs.rs"]
pub mod control_regs;

pub use control_regs::*;
