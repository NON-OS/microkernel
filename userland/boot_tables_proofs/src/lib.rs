// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the aarch64 boot page tables, built by the kernel
//! code and walked back with the walker of the kernel.

pub mod arch;
pub mod memory;
pub mod sys;

pub use arch::aarch64::boot::info::{Aic, BootInfo, MemoryRegion, MemoryType, Mtp, Power, Window};
pub use arch::aarch64::mmu::{leaves, probe};
