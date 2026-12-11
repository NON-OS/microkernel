// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/inventory/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/hardware/inventory/classify_serial_bus.rs"]
pub mod classify_serial_bus;

#[path = "../../../../../../../src/hardware/inventory/family.rs"]
pub mod family;

pub use family::HardwareFamily;
