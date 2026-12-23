// NONOS Operating System (AGPL-3.0-or-later)
//! How the driver finds controllers, mounted from its own files, with the
//! kernel VMD reader it is held to.

#[path = "../../../capsule_driver_ahci/src/discover/found.rs"]
mod found;
/// The kernel's Intel VMD list, which the driver's rule must agree with.
#[cfg(test)]
#[path = "../../../../src/hardware/inventory/vmd.rs"]
pub mod kernel_vmd;
#[path = "../../../capsule_driver_ahci/src/discover/rule.rs"]
pub mod rule;

pub use found::Found;
