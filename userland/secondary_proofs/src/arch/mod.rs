// NONOS Operating System (AGPL-3.0-or-later)
//! The interrupt mask, the wait and the IPIs of a model core, and the kernel's
//! own comparison of its registers.

pub use crate::machine::{disable_interrupts, enable_interrupts, halt_loop, idle_cpu};

pub mod idle {
    pub use crate::machine::wait_for_interrupt;
}

pub mod interrupt_controller {
    pub use crate::machine::send_ipi;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Ipi {
        Reschedule,
    }
}

#[path = "../../../../src/arch/aarch64"]
pub mod aarch64 {
    pub mod cpu {
        pub mod el0_sve;
    }

    pub mod user_cpu {
        mod admit;
        pub mod record;
        mod read {
            pub use crate::machine::this_cpu;
        }
        pub(crate) use admit::admits_here;

        pub fn publish() {
            admit::publish()
        }

        /// The start of a machine: the boot CPU has said nothing.
        pub fn unpublish() {
            let boot: *const _ = &admit::BOOT;
            // SAFETY: a `Once` is an atomic and a cell, so it may be written
            // behind a shared reference; every core of an earlier machine is
            // stopped before it asks for it (`machine::alive`).
            unsafe { boot.cast_mut().write(spin::Once::new()) };
        }
    }
}
