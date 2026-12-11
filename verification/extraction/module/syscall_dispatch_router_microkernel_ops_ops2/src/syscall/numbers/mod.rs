// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/numbers/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/syscall/numbers/defs.rs"]
pub mod defs;

pub use defs::SyscallNumber;
