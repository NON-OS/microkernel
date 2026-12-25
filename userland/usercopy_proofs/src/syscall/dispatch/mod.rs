// NONOS Operating System (AGPL-3.0-or-later)
//! `errno` as `src/syscall/dispatch/util.rs` writes it, and the crypto calls.

pub mod crypto;

use super::SyscallResult;

/// The refusal `e`, as util.rs has it.
pub fn errno(e: i32) -> SyscallResult {
    SyscallResult { value: -(e as i64), capability_consumed: false }
}

std::thread_local! {
    static GRANTED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Whether the calling process of this thread holds every capability.
pub fn grant(held: bool) {
    GRANTED.set(held);
}

/// As the kernel's: EPERM for a caller without `cap`.
pub fn require_capability(_cap: crate::capabilities::Capability) -> Result<(), SyscallResult> {
    if GRANTED.get() {
        Ok(())
    } else {
        Err(errno(1))
    }
}
