// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The `[DEVICES]` words (plain.rs) beside each ACPI row of the census: a
//! person reads what each device is, and why it is not up, in a sentence.

use super::plain::{no_device_table, plain, thermal_now};
use super::rule::{census, Battery, Declared, Facts};
use super::{desktop, laptop, vm};

/// The words for the battery, power adapter, lid and thermal rows, then
/// whether any other row has words.
fn said(f: &Facts) -> ([&'static str; 4], bool) {
    let c = census(f);
    let mut acpi = [""; 4];
    for (i, (r, why)) in c.rows.iter().zip(c.why).take(4).enumerate() {
        acpi[i] = plain(r, why).expect("an ACPI row has words");
    }
    let others = c.rows.iter().zip(c.why).skip(4).any(|(r, w)| plain(r, w).is_some());
    (acpi, others)
}

#[test]
fn a_vm_hears_that_the_firmware_lists_none_of_them() {
    let (words, others) = said(&vm());
    assert_eq!(
        words,
        [
            "No battery: the firmware lists none",
            "No power adapter: the firmware lists none",
            "No lid: the firmware lists none",
            "No thermal zones: the firmware lists none",
        ]
    );
    assert!(!others, "only the ACPI rows have [DEVICES] words");
}

#[test]
fn a_laptop_hears_each_one_present_and_read() {
    let (words, _) = said(&laptop());
    assert_eq!(words[0], "Battery: present, its charge read");
    assert_eq!(words[1], "Power adapter: present, its state read");
    assert_eq!(words[2], "Lid: present, its state read");
    assert_eq!(words[3], "Thermal zones listed; the ACPI service reads their temperatures");
}

#[test]
fn a_desktop_hears_no_battery_and_its_zone_listed() {
    let (words, _) = said(&desktop());
    assert_eq!(words[0], "No battery: the firmware lists none");
    assert_eq!(words[3], "Thermal zones listed; the ACPI service reads their temperatures");
}

#[test]
fn no_acpi_tables_say_each_is_not_known() {
    let (words, _) = said(&Facts { acpi: None, ..laptop() });
    for w in words {
        assert!(w.ends_with("not known: the machine gives no ACPI tables"), "{w}");
    }
}

#[test]
fn no_acpi_service_says_each_declared_one_is_not_read() {
    let (words, _) = said(&Facts { acpi_capsule: false, ..laptop() });
    for w in &words[..3] {
        assert!(w.ends_with("not read: the ACPI service is not running"), "{w}");
    }
}

#[test]
fn each_battery_state_has_its_own_sentence() {
    let at = |b| said(&Facts { battery: b, ..laptop() }).0[0];
    assert_eq!(at(Battery::Unreported), "Battery not read yet: the ACPI service has not reported");
    assert_eq!(at(Battery::Unread), "Battery present, but its charge could not be read");
    assert_eq!(at(Battery::Empty), "No battery in the slot");
}

#[test]
fn an_unread_adapter_or_lid_says_what_could_not_be_read() {
    let (words, _) = said(&Facts { ac_known: false, lid_known: false, ..laptop() });
    assert_eq!(words[1], "Power adapter present, but whether it is plugged in could not be read");
    assert_eq!(words[2], "Lid present, but whether it is open could not be read");
}

/// Every census the rule can take of the ACPI rows has its own words: no
/// row falls to the catch-all "not read" of its device.
#[test]
fn no_census_of_the_acpi_rows_falls_to_the_catch_all() {
    let batteries = [Battery::Charged, Battery::Unreported, Battery::Unread, Battery::Empty];
    let mut declared = vec![None];
    for mask in 0..16u8 {
        let d = Declared {
            battery: mask & 1 != 0,
            ac: mask & 2 != 0,
            lid: mask & 4 != 0,
            thermal_zones: u16::from(mask >> 3) * 2,
        };
        declared.push(Some(d));
    }
    for acpi in declared {
        for acpi_capsule in [false, true] {
            for battery in batteries {
                for (ac_known, lid_known) in
                    [(false, false), (true, false), (false, true), (true, true)]
                {
                    let f = Facts { acpi, acpi_capsule, battery, ac_known, lid_known, ..laptop() };
                    for w in said(&f).0 {
                        let catch_all =
                            ["Battery not read", "Power adapter not read", "Lid not read"];
                        assert!(
                            !catch_all.contains(&w) && w != "Thermal zones not read",
                            "{f:?}: {w}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_summary_says_in_a_sentence_whether_every_expected_device_came_up() {
    use super::plain::{ALL_UP, NOT_UP};
    for w in [ALL_UP, NOT_UP] {
        assert!(!w.contains('=') && !w.contains("verdict") && !w.contains("held"), "{w}");
    }
    assert!(ALL_UP.starts_with("Every device"));
    assert!(NOT_UP.starts_with(" of the devices") && NOT_UP.contains("did not come up"));
}

#[test]
fn a_zone_over_its_critical_temperature_is_said_after_the_thermal_row() {
    let crit = "A thermal zone is over its critical temperature";
    assert_eq!(thermal_now(Some((false, true))), Some(crit));
    assert_eq!(thermal_now(Some((true, true))), Some(crit));
    let hot = thermal_now(Some((true, false))).expect("a hot zone has words");
    assert!(hot.contains("hot temperature") && !hot.contains("over its critical"));
}

#[test]
fn with_no_word_or_a_cool_one_the_thermal_row_says_all_there_is() {
    assert_eq!(thermal_now(None), None);
    assert_eq!(thermal_now(Some((false, false))), None);
}

/// A machine with ACPI tables whose DSDT the kernel could not read: its
/// battery, adapter, lid and zone rows say the firmware lists none, and
/// the census says after them that it is not known whether there are any.
#[test]
fn an_unread_device_table_says_the_acpi_rows_are_not_known() {
    let blank = Facts { acpi: Some(Declared::default()), ..vm() };
    let (words, _) = said(&blank);
    assert!(words.iter().all(|w| w.ends_with("the firmware lists none")), "{words:?}");
    let after = no_device_table(true, false).expect("said when the DSDT did not read");
    assert!(after.starts_with("The firmware gives no device table (DSDT) NONOS can read"));
    for device in ["battery", "power adapter", "lid", "thermal zones"] {
        assert!(after.contains(device), "{device}");
    }
    assert!(after.ends_with("is not known"));
    assert_eq!(no_device_table(true, true), None, "a DSDT that read says nothing more");
    assert_eq!(no_device_table(false, false), None, "no ACPI tables: the rows say so");
}
