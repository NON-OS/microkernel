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

//! A battery's _BIF or _BIX reported oddly (power/info_odd.rs): each odd
//! thing has its sentence, a battery that reports nothing odd has none, and
//! a fault is said only where the firmware gave cause.

#[path = "../../capsule_acpi/src/power/info_odd.rs"]
mod info_odd;

use info_odd::{
    odd, odd_status, words, ALL, DESIGN_UNKNOWN, FULL_UNKNOWN, IMPOSSIBLE, LEVELS, OVERFULL,
    RATE_UNKNOWN,
};
use nonos_aml::power::{BatteryInfo, BatteryStatus, MOST};

fn battery(
    design: Option<u32>,
    full: Option<u32>,
    warning: Option<u32>,
    low: Option<u32>,
) -> BatteryInfo {
    BatteryInfo { design_capacity: design, last_full: full, warning, low, ..BatteryInfo::default() }
}

#[test]
fn a_battery_that_reports_its_capacities_in_order_is_not_odd() {
    assert_eq!(odd(&battery(Some(5000), Some(4500), Some(450), Some(150))), 0);
    assert_eq!(
        odd(&battery(Some(5000), Some(5500), Some(450), Some(450))),
        0,
        "a tenth over is not odd"
    );
    assert_eq!(odd(&battery(Some(5000), Some(4500), None, Some(150))), 0, "no warning to compare");
}

#[test]
fn each_odd_report_is_its_own_bit() {
    assert_eq!(odd(&battery(Some(5000), None, None, None)), FULL_UNKNOWN);
    assert_eq!(odd(&battery(Some(5000), Some(0), None, None)), FULL_UNKNOWN, "0 is not given");
    assert_eq!(odd(&battery(None, Some(4500), None, None)), DESIGN_UNKNOWN);
    assert_eq!(odd(&battery(Some(5000), Some(5501), None, None)), OVERFULL);
    assert_eq!(odd(&battery(Some(5000), Some(4500), Some(150), Some(450))), LEVELS);
    assert_eq!(odd(&battery(None, None, Some(1), Some(2))), FULL_UNKNOWN | DESIGN_UNKNOWN | LEVELS);
}

#[test]
fn no_overflow_at_the_widest_capacities() {
    let widest = Some(u32::MAX - 1);
    assert_eq!(odd(&battery(widest, widest, None, None)), IMPOSSIBLE);
    assert_eq!(odd(&battery(Some(1), widest, None, None)), OVERFULL | IMPOSSIBLE);
}

#[test]
fn every_bit_has_a_sentence_a_person_reads() {
    let mut seen = Vec::new();
    for bit in ALL {
        let w = core::str::from_utf8(words(bit)).unwrap();
        assert!(w.starts_with("Battery: the firmware "), "{w}");
        assert!(!w.contains('_') && !w.contains("0x") && !w.contains('='), "{w}");
        assert!(!seen.contains(&w), "{w}");
        seen.push(w);
        assert_eq!(ALL.iter().filter(|b| **b == bit).count(), 1);
    }
    assert!(
        words(0).is_empty() && words(1).is_empty() && words(2).is_empty(),
        "the _BST bits are not these"
    );
}

#[test]
fn a_design_capacity_of_zero_is_said_as_none_given() {
    assert_eq!(odd(&battery(Some(0), Some(4500), None, None)), DESIGN_UNKNOWN);
}

#[test]
fn a_battery_that_charges_or_drains_with_no_rate_is_odd_and_one_at_rest_is_not() {
    let st = |charging, discharging, rate| BatteryStatus {
        charging,
        discharging,
        rate,
        ..BatteryStatus::default()
    };
    for (c, d) in [(true, false), (false, true), (true, true)] {
        assert_eq!(odd_status(&st(c, d, None)), RATE_UNKNOWN, "{c} {d}");
        assert_eq!(odd_status(&st(c, d, Some(0))), RATE_UNKNOWN, "a rate of 0 gives no time");
        assert_eq!(odd_status(&st(c, d, Some(1200))), 0);
    }
    assert_eq!(odd_status(&st(false, false, None)), 0, "at rest: no rate to give");
    assert!(core::str::from_utf8(words(RATE_UNKNOWN)).unwrap().contains("time left is not known"));
}

#[test]
fn a_capacity_or_level_no_battery_has_is_said_as_impossible() {
    let past = Some(MOST + 1);
    assert_eq!(odd(&battery(Some(MOST), Some(MOST), Some(MOST), Some(1))), 0, "at the most");
    assert_eq!(odd(&battery(past, Some(4500), None, None)), IMPOSSIBLE);
    assert_eq!(odd(&battery(Some(5000), Some(4500), past, Some(150))), IMPOSSIBLE);
    assert_eq!(odd(&battery(Some(5000), Some(4500), Some(450), past)), LEVELS | IMPOSSIBLE);
    assert_eq!(odd(&battery(Some(5000), past, None, None)), OVERFULL | IMPOSSIBLE);
}

#[test]
fn a_rate_or_charge_no_battery_has_is_said_as_impossible_moving_or_not() {
    let st = |charging, discharging, rate, remaining| BatteryStatus {
        charging,
        discharging,
        rate,
        remaining,
        ..BatteryStatus::default()
    };
    let negative = Some((-15_000i32) as u32);
    for (c, d) in [(true, false), (false, true), (false, false)] {
        assert_eq!(odd_status(&st(c, d, negative, Some(30_000))), IMPOSSIBLE, "{c} {d}");
        assert_eq!(odd_status(&st(c, d, Some(15_000), Some(MOST + 1))), IMPOSSIBLE, "{c} {d}");
        assert_eq!(odd_status(&st(c, d, Some(MOST), Some(MOST))), 0, "{c} {d}");
    }
    assert_eq!(odd_status(&st(true, false, Some(0), Some(MOST + 1))), RATE_UNKNOWN | IMPOSSIBLE);
    let w = core::str::from_utf8(words(IMPOSSIBLE)).unwrap();
    assert!(w.contains("impossible value") && w.contains("no time left is shown"), "{w}");
}
