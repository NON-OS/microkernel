// NONOS Operating System (AGPL-3.0-or-later)
//! How the driver finds its device in the firmware tables, mounted from its
//! own files.

#[path = "../../../capsule_driver_spi_hid/src/acpi/at.rs"]
mod at;
#[path = "../../../capsule_driver_spi_hid/src/acpi/parse.rs"]
pub mod parse;
#[path = "../../../capsule_driver_spi_hid/src/acpi/pick.rs"]
pub mod pick;
#[path = "../../../capsule_driver_spi_hid/src/acpi/wire.rs"]
pub mod wire;
