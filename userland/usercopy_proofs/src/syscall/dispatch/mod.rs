// NONOS Operating System (AGPL-3.0-or-later)
//! `errno` as `src/syscall/dispatch/util.rs` writes it, and the crypto calls.

pub mod crypto;

use super::SyscallResult;

/// The refusal `e`, as util.rs has it.
pub fn errno(e: i32) -> SyscallResult {
    SyscallResult { value: -(e as i64), capability_consumed: false }
}
