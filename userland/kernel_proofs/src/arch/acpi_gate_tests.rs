// NONOS Operating System (AGPL-3.0-or-later)
//! `battery_only!` keeps one of a pair of items: the one for a machine whose
//! battery is reported, on every architecture that can report one.

use super::acpi_gate::battery_only;

battery_only! { const REPORTED: bool = true; }
battery_only! { else const REPORTED: bool = false; }

#[test]
fn a_battery_is_reported_where_acpi_or_an_smc_can_say_so() {
    let can = cfg!(any(target_arch = "x86_64", target_arch = "aarch64"));
    assert_eq!(REPORTED, can);
}
