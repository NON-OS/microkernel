// NONOS Operating System (AGPL-3.0-or-later)
//! The aarch64 interrupt broker of the kernel, unmodified but for its message path,
//! and what the kernel keeps of the battery, the lid and the heat.

#[path = "../../../../src/hardware/broker"]
pub mod broker {
    #[cfg(test)]
    pub use crate::irq_bench::{claim, device, table};

    pub mod acpi {
        pub mod critical_watch;
        pub mod lid_state;
        pub mod platform_event;
        pub mod power_report;
        pub mod thermal_watch;
    }

    #[cfg(test)]
    pub mod described {
        pub mod irqs;
        pub use crate::irq_bench::described::trigger;
    }

    #[cfg(test)]
    pub mod irq {
        pub mod errors;
        pub mod types;

        pub mod aarch64 {
            pub mod ack;
            pub mod bind;
            mod line_live;
            mod pending;
            mod pending_alloc;
            mod pending_find;
            pub mod poll;
            pub mod release;
            mod trampoline;
            mod trigger;
            use crate::irq_bench::message;
        }
    }
}
