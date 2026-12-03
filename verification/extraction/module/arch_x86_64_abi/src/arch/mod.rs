// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../src/arch/abi.rs"]
pub mod abi;

pub mod x86_64;

pub use abi::ArchOps;
pub use x86_64::*;
