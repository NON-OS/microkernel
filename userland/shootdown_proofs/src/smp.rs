// NONOS Operating System (AGPL-3.0-or-later)
//! The CPUs of the mounted kernel files: how many are online, and the space
//! the one under test runs.

use std::cell::Cell;

pub const MAX_CPUS: usize = 64;

thread_local! {
    pub static ONLINE: Cell<usize> = const { Cell::new(2) };
}

pub fn cpus_online() -> usize {
    ONLINE.get()
}

pub mod percpu {
    pub const RUNNING: u32 = 7;

    pub fn active_asid() -> u32 {
        RUNNING
    }
}
