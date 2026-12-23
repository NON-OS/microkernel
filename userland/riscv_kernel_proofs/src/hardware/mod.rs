// NONOS Operating System (AGPL-3.0-or-later)
//! The delivery path of the riscv64 interrupt broker, unmodified: its slots,
//! trampoline, poll and acknowledge, over the recorded PLIC of `irq_tests`.

#[path = "../../../../src/hardware/broker"]
pub mod broker {
    pub mod irq {
        pub mod errors;
        pub mod types;

        pub mod riscv64 {
            pub mod ack;
            mod pending;
            pub mod poll;
            mod trampoline;

            /// A slot for `source` held by `pid`, as a bind takes it.
            pub fn hold(source: u32, pid: u32) -> u64 {
                pending::alloc(source, pid, 1, 1).unwrap().1
            }

            pub fn deliver(source: u32) {
                trampoline::handle(source)
            }
        }
    }
}
