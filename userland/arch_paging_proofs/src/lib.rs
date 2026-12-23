// NONOS Operating System (AGPL-3.0-or-later)
//! Host-runnable proofs for the page-table descriptor boundary.
//!
//! Both backends are included from the kernel tree by path, so these check the
//! shipping encoders rather than a copy, and both are compiled at once on the
//! host. That is the point: a boot only ever exercises one of them, and three
//! of the aarch64 rules are inverted or absent relative to x86_64.

#![allow(dead_code)]

pub mod arch;
pub mod civil;
pub mod descriptor;

#[cfg(test)]
mod civil_tests;
#[cfg(test)]
mod code_sync_tests;
#[cfg(test)]
mod descriptor_tests;
#[cfg(test)]
mod execute_boundary_tests;
#[cfg(test)]
mod global_boundary_tests;
#[cfg(test)]
mod memory_type_tests;
#[cfg(test)]
mod pat_tests;
#[cfg(test)]
mod tlbi_operand_tests;
#[cfg(test)]
mod wx_every_arch_tests;

#[cfg(kani)]
mod kani_proofs;
