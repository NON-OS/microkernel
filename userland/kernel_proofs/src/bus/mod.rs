// NONOS Operating System (AGPL-3.0-or-later)
// The arithmetic of the PCI window allocator, included from the kernel tree so the
// alignment and bounds proofs run against the code that programs real BARs.
#[path = "../../../../src/bus/pci/assign/carve.rs"]
mod carve;
mod carve_export;

pub use carve_export::carve;
#[cfg(test)]
#[path = "../../../../src/bus/pci/assign/boot_command.rs"]
mod boot_command;
#[cfg(test)]
mod boot_command_tests;
#[cfg(test)]
#[path = "../../../../src/bus/pci/assign/clear.rs"]
mod clear;
#[cfg(test)]
mod clear_tests;
#[cfg(test)]
#[path = "../../../../src/bus/pci/assign/held.rs"]
mod held;
#[cfg(test)]
mod held_tests;
