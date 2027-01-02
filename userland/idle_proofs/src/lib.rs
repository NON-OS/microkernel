// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for aarch64 idle states. The kernel's files are mounted at the
//! top, beside each other as in the kernel, so `super::format` resolves;
//! `arch` gives `select.rs` the `crate::arch` path it names its types by.

#[path = "../../../src/arch/aarch64/idle_states/format.rs"]
pub mod format;
#[path = "../../../src/arch/aarch64/idle_states/rules.rs"]
pub mod rules;
#[path = "../../../src/arch/aarch64/idle_states/select.rs"]
pub mod select;
#[path = "../../../src/arch/fdt/find/idle/types.rs"]
pub mod types;

#[path = "../../../src/arch/aarch64/timer/preemption/rest.rs"]
pub mod rest;
#[path = "../../../src/arch/aarch64/timer/preemption/rest_rule.rs"]
pub mod rest_rule;
/// The period of the tick, as `timer/preemption/handler.rs` has it.
mod handler {
    pub const TICK_PERIOD_NS: u64 = 10_000_000;
}
/// Keeps the part of the handler in the rest referenced in the library build.
pub fn tick_fired() {
    rest::fired();
}
pub mod bench;
pub use bench::{interrupts, process, smp};

pub mod arch {
    pub use crate::bench::aarch64;
    pub mod fdt {
        pub mod find {
            pub mod idle {
                pub use crate::types::{CpuStates, IdleState, MAX_PER_CPU, MAX_STATES};
            }
        }
    }
}

#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod format_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod owner_tests;
#[cfg(test)]
mod rest_rule_tests;
#[cfg(test)]
mod rest_tests;
#[cfg(test)]
mod resting_cpus;
#[cfg(test)]
mod select_tests;
#[cfg(test)]
mod stand_in_tests;
#[cfg(test)]
mod stand_in_tick_tests;
