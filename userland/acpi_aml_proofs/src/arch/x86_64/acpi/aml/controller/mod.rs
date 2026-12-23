// NONOS Operating System (AGPL-3.0-or-later)
//! The I2C controller readers, mounted from the kernel: the `_CRS` window
//! and interrupt, and the search for controller devices.

#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/controller/apply.rs"]
mod apply;
#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/controller/crs.rs"]
mod crs;
#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/controller/find.rs"]
mod find;
#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/controller/interrupt.rs"]
mod interrupt;
#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/controller/memory32.rs"]
mod memory32;

pub use crs::parse_controller_crs;
pub use find::find_i2c_controller_devices;
// The GPIO community enumerator reuses the descriptor decode, as in the kernel.
pub(super) use interrupt::parse_extended_interrupt;
pub(super) use memory32::parse_memory32_fixed;
