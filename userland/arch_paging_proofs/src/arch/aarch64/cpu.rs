// NONOS Operating System (AGPL-3.0-or-later)
//! The maintenance of code the kernel runs, and a record of what is asked of it.
//! Kani has no thread locals, and no proof reads the record, so it keeps none.

#[cfg(not(kani))]
use std::cell::RefCell;

#[path = "../../../../../src/arch/aarch64/cpu/code_sync.rs"]
pub mod code_sync;

#[cfg(not(kani))]
thread_local!(pub static SYNCED: RefCell<Vec<(u64, u64)>> = const { RefCell::new(Vec::new()) });

#[cfg(not(kani))]
pub fn sync_code(pa: u64, len: u64) {
    SYNCED.with_borrow_mut(|synced| synced.push((pa, len)));
}

#[cfg(kani)]
pub fn sync_code(_pa: u64, _len: u64) {}
