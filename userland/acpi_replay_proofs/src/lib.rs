// NONOS Operating System (AGPL-3.0-or-later)
//! Real-world firmware replay: tier 2 of docs/arcology/release-0.9.4.md
//! "Hardware evidence". Each table of a machine goes to the decoder the
//! kernel gives it, and the DSDT and SSDTs to the AML interpreter in the
//! order capsule_acpi loads them. A decoder that declines a table is a
//! refusal with a name; a panic is a defect, and the replay counts it.

extern crate alloc;

pub mod aml;
pub mod corpus;
pub mod hardware;
pub mod kernel;
pub mod lost_take;
pub mod outcome;
pub mod pci;
pub mod pci_summary;
pub mod replay;
pub mod sweep;
pub mod tables;
