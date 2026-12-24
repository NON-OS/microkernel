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

//! A value no battery has (power/time.rs `MOST`): a capacity, a level, a
//! remaining charge or a rate past a thousand watt-hours, amp-hours, watts
//! or amps, a negative rate given as a 32-bit number among them. The time
//! left is not given from it, in either direction; a value at the most is
//! still read, and a battery that reports nothing past it is untouched.

use crate::power::{
    impossible_info, impossible_status, minutes_left, BatteryInfo, BatteryStatus, MOST,
};

fn info(design: u32, full: u32) -> BatteryInfo {
    BatteryInfo { design_capacity: Some(design), last_full: Some(full), ..Default::default() }
}

fn draining(rate: u32, remaining: u32) -> BatteryStatus {
    BatteryStatus {
        rate: Some(rate),
        remaining: Some(remaining),
        discharging: true,
        ..Default::default()
    }
}

fn charging(rate: u32, remaining: u32) -> BatteryStatus {
    BatteryStatus { charging: true, discharging: false, ..draining(rate, remaining) }
}

#[test]
fn a_laptop_battery_gives_its_time_left() {
    let i = info(50_000, 45_000);
    assert!(!impossible_info(&i));
    assert!(!impossible_status(&draining(15_000, 30_000)));
    assert_eq!(minutes_left(&i, &draining(15_000, 30_000)), Some(120));
    assert_eq!(minutes_left(&i, &charging(30_000, 30_000)), Some(30));
}

#[test]
fn a_negative_rate_given_as_a_32_bit_number_gives_no_time() {
    let i = info(50_000, 45_000);
    let negative = (-15_000i32) as u32;
    assert!(impossible_status(&draining(negative, 30_000)));
    assert_eq!(minutes_left(&i, &draining(negative, 30_000)), None);
    assert_eq!(minutes_left(&i, &charging(negative, 30_000)), None);
}

#[test]
fn each_value_past_the_most_gives_no_time() {
    let i = info(50_000, 45_000);
    let past = MOST + 1;
    assert_eq!(minutes_left(&info(past, 45_000), &draining(15_000, 30_000)), None);
    assert_eq!(minutes_left(&info(50_000, past), &draining(15_000, 30_000)), None);
    assert_eq!(minutes_left(&i, &draining(past, 30_000)), None);
    assert_eq!(minutes_left(&i, &draining(15_000, past)), None);
    for (warning, low) in [(Some(past), None), (None, Some(past))] {
        let levels = BatteryInfo { warning, low, ..i.clone() };
        assert!(impossible_info(&levels));
        assert_eq!(minutes_left(&levels, &draining(15_000, 30_000)), None);
    }
}

#[test]
fn a_value_at_the_most_is_still_read() {
    let i = info(MOST, MOST);
    assert!(!impossible_info(&i) && !impossible_status(&draining(MOST, MOST)));
    assert_eq!(minutes_left(&i, &draining(MOST, MOST)), Some(60));
}

#[test]
fn unknown_values_are_not_impossible() {
    assert!(!impossible_info(&BatteryInfo::default()));
    assert!(!impossible_status(&BatteryStatus::default()));
}
