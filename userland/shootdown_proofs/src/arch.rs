// NONOS Operating System (AGPL-3.0-or-later)
//! What the mounted kernel files ask of a machine.

#[path = "../../../src/arch/aarch64"]
pub mod aarch64 {
    pub use crate::walker::{cpu, mmu, timer};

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
