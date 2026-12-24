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

//! A battery that gives a value no battery has (power/time.rs `MOST`), as
//! the word carries it (capsule_acpi power/word.rs `IMPOSSIBLE`, bit 14)
//! and the desktop says it: no percent and no time, the kernel takes the
//! bit, and the bar, the tooltip and the lock screen say "Battery reports
//! an impossible value", never low.

use super::battery_text::{
    battery_low, battery_spoken, label, Ac, Battery as Said, TimeLeft, LABEL_MAX, SPOKEN_MAX,
};
use super::power_report as k;
use super::state::{Battery, Power};
use super::word::{word, IMPOSSIBLE, MINUTES_KNOWN, UNKNOWN_PERCENT};
use crate::power::{BatteryInfo, BatteryStatus, MOST};

const SAID: &str = "Battery reports an impossible value";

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

fn battery(i: BatteryInfo, s: BatteryStatus) -> Battery {
    Battery {
        id: 1,
        present: true,
        unread: false,
        info: Some(i),
        status: Some(s),
        told: 0,
        unread_said: 0,
        good: None,
    }
}

fn word_of(batteries: Vec<Battery>, ac: Option<bool>) -> u64 {
    word(&Power { batteries, adapters: vec![(2, ac)], ..Default::default() })
}

fn label_of(b: Said) -> String {
    let mut buf = [0u8; LABEL_MAX];
    let n = label(b, &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

fn spoken_of(rc: i64) -> String {
    let mut buf = [0u8; SPOKEN_MAX];
    let n = battery_spoken(
        Said::from_state(rc),
        Ac::from_state(rc),
        TimeLeft::from_state(rc),
        &mut buf,
    );
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

#[test]
fn the_bit_and_the_sentence_agree_across_the_three() {
    assert_eq!(IMPOSSIBLE, 1 << 14);
    assert_ne!(k::KNOWN_BITS & IMPOSSIBLE, 0, "MkAcpiPower takes it");
    assert_eq!(label_of(Said::Impossible), SAID);
    assert_eq!(SAID.len(), LABEL_MAX, "the longest label");
}

#[test]
fn a_good_battery_leaves_the_bit_clear() {
    let w = word_of(vec![battery(info(50_000, 45_000), draining(15_000, 22_500))], Some(false));
    assert_eq!(w & IMPOSSIBLE, 0);
    assert_eq!(w & 0xFF, 50);
    assert_ne!(w & MINUTES_KNOWN, 0);
    assert_eq!(Said::from_state(w as i64), Said::Percent(50));
}

#[test]
fn an_impossible_value_hides_the_percent_and_the_time() {
    let past = MOST + 1;
    let negative = (-15_000i32) as u32;
    let good = info(50_000, 45_000);
    for (i, s) in [
        (good.clone(), draining(negative, 22_500)),
        (good.clone(), draining(past, 22_500)),
        (good.clone(), draining(15_000, past)),
        (info(past, 45_000), draining(15_000, 22_500)),
        (info(50_000, past), draining(15_000, 22_500)),
        (BatteryInfo { warning: Some(past), ..good.clone() }, draining(15_000, 22_500)),
        (BatteryInfo { low: Some(u32::MAX), ..good.clone() }, draining(15_000, 22_500)),
    ] {
        let w = word_of(vec![battery(i.clone(), s)], Some(false));
        assert_ne!(w & IMPOSSIBLE, 0, "{i:?} {s:?}");
        assert_eq!(w & 0xFF, UNKNOWN_PERCENT, "no percent");
        assert_eq!(w & (MINUTES_KNOWN | 0xFFFF_0000), 0, "no time");
        assert_eq!(w & !k::KNOWN_BITS, 0, "MkAcpiPower takes it");
        assert_ne!(w & k::BATTERY_PRESENT, 0, "the battery is still there");
        assert_ne!(w & k::DISCHARGING, 0, "and its direction");
        assert_eq!(w & (k::AC_KNOWN | k::AC_ONLINE), k::AC_KNOWN, "and the adapter");
        let rc = w as i64;
        assert_eq!(Said::from_state(rc), Said::Impossible);
        assert_eq!(Said::from_state(rc).percent(), None);
        assert_eq!(TimeLeft::from_state(rc), TimeLeft::Idle);
        assert_eq!(spoken_of(rc), SAID);
        assert!(!battery_low(Said::from_state(rc), Ac::Offline), "never low");
    }
}

#[test]
fn one_impossible_battery_of_two_hides_the_whole_charge() {
    let a = battery(info(50_000, 45_000), draining(15_000, 22_500));
    let b = Battery { id: 3, ..battery(info(50_000, 45_000), draining(MOST + 1, 22_500)) };
    let w = word_of(vec![a, b], None);
    assert_ne!(w & IMPOSSIBLE, 0);
    assert_eq!(w & 0xFF, UNKNOWN_PERCENT);
}

#[test]
fn the_most_is_still_a_value() {
    let w = word_of(vec![battery(info(MOST, MOST), draining(MOST, MOST))], Some(true));
    assert_eq!(w & IMPOSSIBLE, 0);
    assert_eq!(w & 0xFF, 100);
}

#[test]
fn the_sentence_wins_over_every_other_bit() {
    let rest = k::BATTERY_PRESENT | k::CHARGING | k::AC_KNOWN | k::AC_ONLINE | MINUTES_KNOWN;
    for pc in [0, 57, 100, 0xFF] {
        let rc = (rest | IMPOSSIBLE | (90 << 16) | pc) as i64;
        assert_eq!(Said::from_state(rc), Said::Impossible, "{pc}");
        assert_eq!(TimeLeft::from_state(rc), TimeLeft::Idle);
        assert_eq!(spoken_of(rc), SAID);
    }
    // No battery present says so, whatever else the word holds.
    assert_eq!(Said::from_state(IMPOSSIBLE as i64 | 0xFF), Said::None);
    // An errno is read as an errno.
    assert_eq!(Said::from_state(-19), Said::None);
}
