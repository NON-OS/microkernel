// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the secondaries that take processes. What `arch` and `smp`
//! mount are the kernel's own files.
#![cfg(test)]

mod arch;
mod machine;
/// The shootdown a stopping CPU serves last, counted.
mod memory {
    pub mod paging {
        pub mod manager {
            use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

            pub static SERVED: AtomicUsize = AtomicUsize::new(0);

            pub fn handle_shootdown_ipi() {
                SERVED.fetch_add(1, SeqCst);
            }
        }
    }
}
mod process;
mod smp;
mod sys;

mod loop_tests;
mod race_tests;
mod record_tests;
mod stop_tests;
mod wake_order_tests;
