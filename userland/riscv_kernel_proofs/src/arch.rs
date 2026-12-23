// NONOS Operating System (AGPL-3.0-or-later)
//! A PLIC that records each call with the count a driver would poll then.

pub mod riscv64 {
    pub mod plic {
        use std::sync::Mutex;

        use crate::hardware::broker::irq::riscv64::poll;

        /// The call, its source, and the count of the watched grant.
        pub static CALLS: Mutex<Vec<(&str, u32, u64)>> = Mutex::new(Vec::new());
        /// The holder and the grant whose count each call reads.
        pub static WATCH: Mutex<Option<(u32, u64)>> = Mutex::new(None);

        fn record(call: &'static str, source: u32) -> Result<(), ()> {
            let (pid, grant) = WATCH.lock().unwrap().unwrap();
            let seq = poll::poll(pid, grant).unwrap().seq;
            CALLS.lock().unwrap().push((call, source, seq));
            Ok(())
        }

        pub fn enable_irq(source: u32) -> Result<(), ()> {
            record("enable", source)
        }

        pub fn disable_irq(source: u32) -> Result<(), ()> {
            record("disable", source)
        }
    }
}
