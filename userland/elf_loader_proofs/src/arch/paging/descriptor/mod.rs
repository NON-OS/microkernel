// NONOS Operating System (AGPL-3.0-or-later)
//! The x86_64 descriptor vocabulary the kernel's PTE constants derive from,
//! from the kernel tree.

#[path = "../../../../../../src/arch/paging/descriptor/flags.rs"]
pub mod flags;

#[path = "../../../../../../src/arch/paging/descriptor/x86_64.rs"]
mod backend;

pub use backend::*;
