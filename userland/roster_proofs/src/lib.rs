// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the aarch64 roster index and the bring-up of the CPUs in it.
//! `roster_order` and what `arch` mounts are the kernel's own files.
#![cfg(test)]

pub mod arch;
mod bring_up_tests;
mod checkin_wait_tests;
pub mod clock;
mod core_type_tests;
pub mod cores;
pub mod smp;
pub mod sys;

pub use arch::aarch64::boot::multicore::roster_order;

#[path = "../../../src/arch/aarch64/timer/delay.rs"]
mod delay;
#[path = "../../../src/arch/aarch64/gic/wait.rs"]
mod gic_wait;

mod arrange_tests;
mod el2_ids_tests;
mod generated_tests;
mod hw_id_tests;
mod reached_tests;
mod roll_tests;
mod start_order_tests;
mod start_record_tests;
mod still_counter_tests;
mod sweep_tests;
mod users_tests;
