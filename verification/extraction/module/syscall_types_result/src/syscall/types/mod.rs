// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/syscall/types/result.rs"]
pub mod result;

pub use result::{errno, SyscallResult};
