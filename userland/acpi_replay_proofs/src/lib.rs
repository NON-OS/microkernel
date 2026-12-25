// NONOS Operating System (AGPL-3.0-or-later)
//! Real-world firmware replay: tier 2 of docs/roadmap/hardware.md
//! "Hardware evidence". Each table of a machine goes to the decoder the
//! kernel gives it, and the DSDT and SSDTs to the AML interpreter in the
//! order capsule_acpi loads them. A decoder that declines a table is a
//! refusal with a name; a panic is a defect, and the replay counts it.

extern crate alloc;

pub mod aml;
pub mod corpus;
mod dmar_counts;
pub mod hardware;
pub mod heap_charge;

// The rule of the kernel for values that cross its typed user copies; the kernel
// records included here implement it with `plain!`.
#[path = "../../../src/usercopy/value_rules.rs"]
mod value_rules;
mod usercopy {
    pub use super::value_rules::Plain;
}
pub mod kernel;
pub mod lost_take;
pub mod outcome;
pub mod pci;
pub mod pci_summary;
pub mod replay;
pub mod sweep;
pub mod tables;
pub mod told;
