// NONOS Operating System (AGPL-3.0-or-later)
//! What the paging manager asks of a machine, for the kernel files mounted
//! in `memory`: one root, and bit 0 for an entry the hardware follows.

#[path = "../../../src/arch/aarch64"]
pub mod aarch64 {
    pub use crate::walker::{cpu, mmu};

    pub mod timer {
        pub use crate::walker::timer::{current_time_us, set_timer};

        pub mod preemption {
            mod handler;

            mod rest {
                pub fn fired() {}
            }

            pub fn tick() {
                handler::timer_tick(30);
            }
        }
    }

    pub mod exceptions {
        mod early_walk;

        pub(crate) use early_walk::say_run_again;

        /// The fields of the frame that `early_walk` reads.
        pub struct ExceptionFrame {
            pub esr: u64,
            pub far: u64,
            pub elr: u64,
        }

        pub fn is_over(frame: &ExceptionFrame) -> bool {
            early_walk::is_over(frame)
        }
    }
}

pub mod paging {
    pub fn root_for(_va: u64) -> u64 {
        0
    }

    pub fn root_in(root: u64, _va: u64) -> u64 {
        root
    }

    pub mod descriptor {
        pub const VALID: u64 = 1;

        pub fn leaf(pa: u64, flags: u64) -> u64 {
            pa | flags
        }
    }
}
