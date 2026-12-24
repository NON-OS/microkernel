// NONOS Operating System (AGPL-3.0-or-later)
//! The SSDT of the thermal-passive boot row
//! (capsule_acpi/test/thermal_passive_ssdt.py), counted as the boot census
//! counts the zones of each block: one zone.

use crate::arch::x86_64::acpi::aml::thermal_zones::{count, count_blocks};

const SSDT: &[u8] = include_bytes!("../../capsule_acpi/test/thermal-passive.aml");
const HEADER: usize = 36;

#[test]
fn the_census_counts_the_fixtures_one_zone() {
    let aml = &SSDT[HEADER..];
    assert_eq!(count(aml), 1);
    assert_eq!(count_blocks([aml]), 1);
    assert_eq!(count_blocks([&[][..], aml]), 1, "a DSDT with none adds none");
}
