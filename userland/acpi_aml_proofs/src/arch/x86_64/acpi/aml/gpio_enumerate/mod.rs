// NONOS Operating System (AGPL-3.0-or-later)
//! The GPIO controller enumerator's pure parts; `enumerate` walks the live
//! tables and stays out. The proofs sit as a child so they reach the
//! pub(super) parsers exactly as the enumerator does, and the two readers
//! of firmware bytes are lent to the fuzz target through `gpio_crs` and
//! `uid`.

#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/gpio_enumerate/crs.rs"]
mod crs;
#[cfg(test)]
#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/gpio_enumerate/hid_match.rs"]
mod hid_match;
#[cfg(test)]
#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/gpio_enumerate/sideband.rs"]
mod sideband;
#[path = "../../../../../../../../src/arch/x86_64/acpi/aml/gpio_enumerate/uid.rs"]
mod uid;

#[cfg(test)]
#[path = "../../../../../gpio_enum_tests/mod.rs"]
mod tests;

use super::types::GpioController;

/// A GPIO controller filled from `crs` as the enumerator fills it.
pub fn gpio_crs(crs: &[u8]) -> GpioController {
    let mut ctl = GpioController::new(*b"INT34C5\0");
    crs::parse_gpio_crs(crs, &mut ctl);
    ctl
}

/// The `_UID` the enumerator reads from a device body.
pub fn uid(body: &[u8]) -> Option<u32> {
    uid::parse_uid(body)
}
