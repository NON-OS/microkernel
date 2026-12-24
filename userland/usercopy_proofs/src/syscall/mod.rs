// NONOS Operating System (AGPL-3.0-or-later)
//! What the copy helpers of the system calls take from `crate::syscall`: the
//! result of a call, from the kernel tree.

#[path = "../../../../src/syscall/types/result.rs"]
pub mod result;

pub mod caps;
pub mod dispatch;
pub mod microkernel;

pub use result::SyscallResult;
