// NONOS Operating System (AGPL-3.0-or-later)
//! What `rest.rs` touches of the kernel, one world per test thread: a
//! counter at 24 MHz, the physical timer, the CPU asking and the accounts.

use std::cell::Cell;

pub const HZ: u64 = 24_000_000;

thread_local! {
    pub static NOW: Cell<u64> = const { Cell::new(0) };
    pub static COMPARE: Cell<u64> = const { Cell::new(0) };
    /// Whether the last write of the compare value has reached the timer.
    pub static SETTLED: Cell<bool> = const { Cell::new(true) };
    pub static ARMED: Cell<bool> = const { Cell::new(true) };
    pub static CPU: Cell<usize> = const { Cell::new(0) };
    /// CPUs up to this one did not start.
    pub static DEAF_UP_TO: Cell<usize> = const { Cell::new(0) };
    pub static LEAVING: Cell<bool> = const { Cell::new(false) };
    pub static IDLE_TICKS: Cell<u64> = const { Cell::new(0) };
}

pub mod aarch64 {
    pub mod boot {
        pub mod stack {
            pub const MAX_CPUS: usize = 64;
        }
    }
    pub mod cpu {
        pub fn instruction_barrier() {
            crate::bench::SETTLED.set(true);
        }
        pub mod id {
            pub fn cpu_id() -> usize {
                crate::bench::CPU.get()
            }
        }
    }
    pub mod timer {
        pub mod generic {
            pub fn current_count() -> u64 {
                crate::bench::NOW.get()
            }
            pub fn nanoseconds_to_ticks(ns: u64) -> u64 {
                ns * (crate::bench::HZ / 1_000_000) / 1_000
            }
        }
        pub struct PhysicalTimer;
        impl PhysicalTimer {
            pub fn is_armed() -> bool {
                crate::bench::ARMED.get()
            }
            pub fn get_compare_value() -> u64 {
                crate::bench::COMPARE.get()
            }
            pub fn set_compare_value(value: u64) {
                crate::bench::COMPARE.set(value);
                crate::bench::SETTLED.set(false);
            }
        }
    }
}

pub mod interrupts {
    /// Masked while it lives, as the guard of the kernel is.
    pub struct Guard;
    pub fn disable_interrupts_guard() -> Guard {
        Guard
    }
}

pub mod smp {
    pub fn cpu_is_online(cpu: usize) -> bool {
        cpu == 0 || cpu > crate::bench::DEAF_UP_TO.get()
    }
}

pub mod process {
    pub mod accounting {
        pub fn idle_ticks_passed(ticks: u64) {
            crate::bench::IDLE_TICKS.set(crate::bench::IDLE_TICKS.get() + ticks);
        }
    }
    pub mod scheduler {
        pub mod selection {
            pub mod on_cpu_settle {
                pub fn is_leaving() -> bool {
                    crate::bench::LEAVING.get()
                }
            }
        }
    }
}
