// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/aml/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/aml/types/i2c_hid_device.rs"]
pub mod i2c_hid_device;

pub use i2c_hid_device::I2cHidDevice;
