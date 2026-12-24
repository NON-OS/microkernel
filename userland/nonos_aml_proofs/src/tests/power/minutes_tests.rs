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

//! The minutes left in the word the kernel keeps (capsule_acpi
//! power/word.rs): given when one battery alone is charging or discharging
//! and its firmware gives a rate, as `minutes_left` reads it; never when
//! two move at once, none moves, or the rate is unknown; held to the
//! sixteen bits the word has.

use super::state::{Battery, Power};
use super::word::{word, MINUTES_KNOWN, MINUTES_SHIFT};
use crate::power::{minutes_left, BatteryInfo, BatteryStatus};

fn info() -> BatteryInfo {
    BatteryInfo { last_full: Some(45000), design_capacity: Some(50000), ..Default::default() }
}

fn moving(remaining: u32, rate: Option<u32>, charging: bool) -> BatteryStatus {
    BatteryStatus {
        remaining: Some(remaining),
        rate,
        charging,
        discharging: !charging,
        ..Default::default()
    }
}

fn battery(s: BatteryStatus) -> Battery {
    Battery {
        id: 1,
        present: true,
        unread: false,
        info: Some(info()),
        status: Some(s),
        told: 0,
        unread_said: 0,
        good: None,
    }
}

/// The word's minutes, if its known bit is set.
fn minutes(batteries: Vec<Battery>) -> Option<u64> {
    let w = word(&Power { batteries, ..Default::default() });
    (w & MINUTES_KNOWN != 0).then_some((w >> MINUTES_SHIFT) & 0xFFFF)
}

#[test]
fn one_battery_discharging_or_charging_gives_its_minutes() {
    let s = moving(30000, Some(15000), false);
    assert_eq!(minutes_left(&info(), &s), Some(120));
    assert_eq!(minutes(vec![battery(s)]), Some(120), "two hours to empty");
    let s = moving(30000, Some(7500), true);
    assert_eq!(minutes(vec![battery(s)]), Some(120), "to full: 15000 at 7500 an hour");
}

#[test]
fn no_rate_no_movement_or_two_moving_give_no_minutes() {
    assert_eq!(minutes(vec![battery(moving(30000, None, false))]), None, "no rate");
    assert_eq!(minutes(vec![battery(moving(30000, Some(0), false))]), None, "a zero rate");
    let idle = BatteryStatus { remaining: Some(30000), rate: Some(1000), ..Default::default() };
    assert_eq!(minutes(vec![battery(idle)]), None, "neither charging nor discharging");
    let two =
        vec![battery(moving(30000, Some(15000), false)), battery(moving(20000, Some(5000), false))];
    assert_eq!(minutes(two), None, "two draining: in turn or together, the numbers do not say");
    let one = vec![battery(moving(30000, Some(15000), false)), battery(idle)];
    assert_eq!(minutes(one), Some(120), "the one that moves");
    assert_eq!(minutes(vec![]), None, "no battery");
}

#[test]
fn the_minutes_are_held_to_the_words_sixteen_bits() {
    let trickle = moving(45000, Some(1), false);
    assert_eq!(minutes_left(&info(), &trickle), Some(2_700_000));
    assert_eq!(minutes(vec![battery(trickle)]), Some(0xFFFF));
    let w = word(&Power { batteries: vec![battery(trickle)], ..Default::default() });
    assert_eq!(w & 0xFF, 100, "the charge is left as it was");
    assert_eq!(w >> 32, 0, "nothing past the minutes");
}
