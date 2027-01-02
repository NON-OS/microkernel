// NONOS Operating System (AGPL-3.0-or-later)
//! The clock that the tick of the boot CPU keeps.

pub mod timer {
    use std::cell::Cell;

    thread_local! {
        static TICKS: Cell<u64> = const { Cell::new(0) };
    }

    pub fn tick_count() -> u64 {
        TICKS.get()
    }

    pub fn wake_due() {}

    pub mod clock {
        pub fn advance() {
            super::TICKS.set(super::TICKS.get() + 1);
        }

        pub fn paced_work() {}
    }
}
