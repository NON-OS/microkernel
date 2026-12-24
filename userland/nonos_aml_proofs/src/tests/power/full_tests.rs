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

//! The capacity a battery is held to when full (power/time.rs `full`): the
//! percentage, the time to full and the charge over several batteries
//! (capsule_acpi power/word.rs) agree on it, so a last full charge of zero
//! falls to the design capacity in all three, never to a weight of zero.

use super::state::{Battery, Power};
use super::word::{word, UNKNOWN_PERCENT};
use crate::power::{full, minutes_left, percent, BatteryInfo, BatteryStatus};

fn info(last_full: Option<u32>, design: Option<u32>) -> BatteryInfo {
    BatteryInfo { last_full, design_capacity: design, ..Default::default() }
}

fn left(remaining: u32) -> BatteryStatus {
    BatteryStatus { remaining: Some(remaining), discharging: true, ..Default::default() }
}

fn battery(i: BatteryInfo, s: BatteryStatus) -> Battery {
    Battery { id: 1, present: true, unread: false, info: Some(i), status: Some(s), told: 0 }
}

fn charge(batteries: Vec<Battery>) -> u64 {
    word(&Power { batteries, ..Default::default() }) & 0xFF
}

#[test]
fn full_is_the_last_full_charge_else_the_design_and_a_zero_is_neither() {
    assert_eq!(full(&info(Some(4500), Some(5000))), Some(4500));
    assert_eq!(full(&info(Some(0), Some(5000))), Some(5000));
    assert_eq!(full(&info(None, Some(5000))), Some(5000));
    assert_eq!(full(&info(Some(0), Some(0))), None);
    assert_eq!(full(&info(None, None)), None);
}

#[test]
fn a_zero_last_full_charge_falls_to_the_design_in_the_time_to_full() {
    let charging = BatteryStatus {
        rate: Some(1000),
        remaining: Some(2500),
        charging: true,
        ..Default::default()
    };
    assert_eq!(minutes_left(&info(Some(0), Some(5000)), &charging), Some(150));
    assert_eq!(minutes_left(&info(Some(0), Some(0)), &charging), None);
}

#[test]
fn a_zero_last_full_charge_is_weighed_by_its_design_not_dropped() {
    let odd = battery(info(Some(0), Some(5000)), left(2500));
    assert_eq!(percent(&info(Some(0), Some(5000)), &left(2500)), Some(50));
    assert_eq!(charge(vec![odd]), 50, "was unknown: weighed by a zero");
    let both = vec![
        battery(info(Some(0), Some(5000)), left(2500)),
        battery(info(Some(5000), None), left(5000)),
    ];
    assert_eq!(charge(both), 75);
    assert_eq!(charge(vec![battery(info(Some(0), Some(0)), left(2500))]), UNKNOWN_PERCENT);
}

#[test]
fn the_charge_over_batteries_is_never_past_full_at_the_widest_numbers() {
    let wide = |f| battery(info(Some(f), None), left(u32::MAX - 1));
    for f in [1, 2, 4500, u32::MAX / 2, u32::MAX - 1] {
        assert_eq!(charge(vec![wide(f), wide(f)]), 100, "{f}");
    }
}
