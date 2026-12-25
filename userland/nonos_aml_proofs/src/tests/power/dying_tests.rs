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

//! A dying battery on the modelled laptop, off the charger: 3%, 1% and 0%
//! read as themselves on the bar; readings that jump are taken as read;
//! one that stops reads as unknown, never as the last number; and no
//! capacity of zero divides anything.

use super::battery_text::{label, Battery, LABEL_MAX};
use super::laptop_read::read;
use super::laptop_regs::*;
use super::word::{word, UNKNOWN_PERCENT};
use crate::power::{minutes_left, BatteryStatus};

const PERCENT: u64 = 0xFF;

fn on_battery(left: u16, full: u16, design: u16) -> Vec<(u64, u16)> {
    vec![(STATE, 1), (BITS, 0b10), (RATE, 900), (LEFT, left), (FULL, full), (DESIGN, design)]
}

fn charge(regs: &[(u64, u16)]) -> u64 {
    word(&read(&mut laptop(regs))) & PERCENT
}

fn bar(w: u64) -> String {
    let mut buf = [0u8; LABEL_MAX];
    let n = label(Battery::from_state(w as i64), &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

#[test]
fn three_one_and_zero_percent_read_as_themselves() {
    for (left, pc) in [(135, 3), (45, 1), (44, 0), (0, 0)] {
        let w = word(&read(&mut laptop(&on_battery(left, 4500, 5000))));
        assert_eq!(w & PERCENT, pc, "{left} of 4500");
        assert_eq!(bar(w), format!("{pc}%"));
    }
}

#[test]
fn readings_that_jump_are_taken_as_each_one_reads() {
    let seen: Vec<u64> =
        [2250, 135, 2700, 45, 4500].iter().map(|&l| charge(&on_battery(l, 4500, 5000))).collect();
    assert_eq!(seen, [50, 3, 60, 1, 100]);
}

#[test]
fn a_reading_more_than_full_is_full_not_more() {
    assert_eq!(charge(&on_battery(6000, 4500, 5000)), 100);
}

/// A worn battery whose firmware gives its last full charge as 0: the
/// charge is read against the design capacity, not lost.
#[test]
fn a_last_full_of_zero_falls_back_to_the_design_capacity() {
    assert_eq!(charge(&on_battery(50, 0, 5000)), 1);
    assert_eq!(charge(&on_battery(150, 0, 5000)), 3);
}

#[test]
fn no_capacity_at_all_is_unknown_and_divides_nothing() {
    let w = word(&read(&mut laptop(&on_battery(45, 0, 0))));
    assert_eq!(w & PERCENT, UNKNOWN_PERCENT);
    assert_eq!(bar(w), "Battery reading not available");
}

/// _BST stops answering after a good reading: the capsule drops the
/// status (read.rs), so the word says unknown rather than the old charge.
#[test]
fn a_reading_that_stops_is_unknown_not_the_last_number() {
    let mut p = read(&mut laptop(&on_battery(45, 4500, 5000)));
    assert_eq!(word(&p) & PERCENT, 1);
    p.batteries[0].status = None;
    assert_eq!(word(&p) & PERCENT, UNKNOWN_PERCENT);
    assert_eq!(bar(word(&p)), "Battery reading not available");
}

#[test]
fn a_rate_of_zero_gives_no_time_left_and_divides_nothing() {
    let p = read(&mut laptop(&on_battery(45, 4500, 5000)));
    let (i, s) = (p.batteries[0].info.clone().unwrap(), p.batteries[0].status.unwrap());
    let still = BatteryStatus { rate: Some(0), ..s };
    assert_eq!(minutes_left(&i, &still), None);
    assert_eq!(minutes_left(&i, &BatteryStatus { remaining: Some(0), ..s }), Some(0));
}
