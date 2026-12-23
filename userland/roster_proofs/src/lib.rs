// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the aarch64 roster index and the bring-up of the CPUs in it.
//! `roster_order` and what `arch` mounts are the kernel's own files.

pub mod arch;
#[cfg(test)]
mod bring_up_tests;
#[cfg(test)]
mod core_type_tests;
pub mod cores;
pub mod smp;
pub mod sys;

#[path = "../../../src/arch/aarch64/boot/multicore/roster_order.rs"]
pub mod roster_order;

#[cfg(test)]
mod arrange_tests;
#[cfg(test)]
mod generated_tests;
#[cfg(test)]
mod hw_id_tests;
#[cfg(test)]
mod roll_tests;
#[cfg(test)]
mod sweep_tests;
#[cfg(test)]
mod users_tests;
