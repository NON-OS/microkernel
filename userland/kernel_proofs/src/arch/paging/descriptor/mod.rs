// NONOS Operating System (AGPL-3.0-or-later)
// The descriptor boundary the PTE flag constants of the kernel derive from. Both
// halves come from the kernel tree so the constants under proof are the ones
// the kernel compiles, not a restatement of them.
#[path = "../../../../../../src/arch/paging/descriptor/flags.rs"]
pub mod flags;

#[path = "../../../../../../src/arch/paging/descriptor/x86_64.rs"]
mod backend;

pub use backend::*;

/// The riscv64 backend, mounted beside the one the host compiles.
#[path = "../../../../../../src/arch/paging/descriptor/riscv64.rs"]
pub mod riscv64;
#[cfg(test)]
mod riscv64_tests;
