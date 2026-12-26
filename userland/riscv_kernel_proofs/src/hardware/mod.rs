// NONOS Operating System (AGPL-3.0-or-later)
//! The delivery path of the riscv64 interrupt broker, unmodified: its slots,
//! trampoline, poll, acknowledge and release, over the model PLIC.

#[path = "../../../../src/hardware/broker"]
pub mod broker {
    pub mod irq {
        pub mod errors;
        pub mod types;

        /// What a refused bind answers.
        pub type BindRefused = types::IrqBindError;

        pub mod riscv64 {
            pub mod ack;
            mod pending;
            pub mod poll;
            pub mod release;
            mod trampoline;

            /// `source` held by `pid`, in the order a bind takes it.
            pub fn hold(source: u32, pid: u32) -> u64 {
                let grant = pending::alloc(source, pid, 1, 1).unwrap().1;
                let handler = trampoline::handle;
                crate::plic::irq_handlers::register_for_capsule(source, handler).unwrap();
                crate::plic::enable_irq(source).unwrap();
                grant
            }
        }
    }
}
