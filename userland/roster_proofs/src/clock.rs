// NONOS Operating System (AGPL-3.0-or-later)
//! A counter that counts nanoseconds and moves `STEP` at each look, for the
//! waits of the kernel that go by it alone.

use std::cell::Cell;

thread_local! {
    pub static STEP: Cell<u64> = const { Cell::new(0) };
    pub static LOOKS: Cell<u64> = const { Cell::new(0) };
}

pub fn current_time_ns() -> u64 {
    LOOKS.set(LOOKS.get() + 1);
    assert!(LOOKS.get() < 20_000_000, "the wait has no end");
    7_000_000_000 + LOOKS.get() * STEP.get()
}

pub use current_time_ns as current_count;

pub fn milliseconds_to_ticks(ms: u64) -> u64 {
    ms * 1_000_000
}
