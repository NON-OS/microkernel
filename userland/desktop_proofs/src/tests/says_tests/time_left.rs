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

//! The time left on the bar's battery line: read from the report word's
//! minutes, said rounded as a person says it, and "unknown" when firmware
//! gives no rate or a time past a day; never a time the word did not give.

use crate::battery_text::{battery_spoken, rounded, Ac, Battery, TimeLeft, DAY, SPOKEN_MAX};

/// The report word's bits (`src/hardware/broker/acpi/power_report.rs`).
const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const DISCHARGING: i64 = 1 << 10;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;
const MINUTES_KNOWN: i64 = 1 << 13;

fn said(b: Battery, ac: Ac, t: TimeLeft) -> String {
    let mut buf = [0u8; SPOKEN_MAX];
    let n = battery_spoken(b, ac, t, &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

fn minutes(m: i64) -> i64 {
    MINUTES_KNOWN | (m << 16)
}

#[test]
fn the_minutes_are_read_only_with_their_bit_and_a_direction() {
    let w = PRESENT | 57;
    assert_eq!(TimeLeft::from_state(w | DISCHARGING | minutes(102)), TimeLeft::ToEmpty(102));
    assert_eq!(TimeLeft::from_state(w | CHARGING | minutes(77)), TimeLeft::ToFull(77));
    assert_eq!(TimeLeft::from_state(w | DISCHARGING), TimeLeft::EmptyUnknown);
    assert_eq!(TimeLeft::from_state(w | CHARGING), TimeLeft::FullUnknown);
    assert_eq!(TimeLeft::from_state(w | DISCHARGING | (102 << 16)), TimeLeft::EmptyUnknown);
    assert_eq!(TimeLeft::from_state(w | minutes(102)), TimeLeft::Idle, "neither way");
    assert_eq!(TimeLeft::from_state(w | CHARGING | DISCHARGING | minutes(9)), TimeLeft::Idle);
    assert_eq!(TimeLeft::from_state(DISCHARGING | minutes(9) | 57), TimeLeft::Idle, "no battery");
    for rc in [-19, -95, -1, i64::MIN] {
        assert_eq!(TimeLeft::from_state(rc), TimeLeft::Idle, "{rc}");
    }
    let most = w | DISCHARGING | minutes(0xFFFF);
    assert_eq!(TimeLeft::from_state(most), TimeLeft::ToEmpty(0xFFFF));
    assert_eq!(Battery::from_state(most), Battery::Percent(57), "the charge as before");
}

#[test]
fn a_time_is_rounded_as_a_person_says_it() {
    let cases = [
        (0, Some((0, 0))),
        (4, Some((0, 0))),
        (5, Some((0, 5))),
        (7, Some((0, 5))),
        (8, Some((0, 10))),
        (57, Some((0, 55))),
        (58, Some((1, 0))),
        (64, Some((1, 0))),
        (65, Some((1, 10))),
        (102, Some((1, 40))),
        (1434, Some((23, 50))),
        (1435, None),
        (DAY, None),
        (0xFFFF, None),
    ];
    for (m, want) in cases {
        assert_eq!(rounded(m), want, "{m} minutes");
    }
}

#[test]
fn the_line_says_the_time_left_or_that_it_is_unknown() {
    let pc = Battery::Percent(57);
    let cases = [
        (pc, Ac::Offline, TimeLeft::ToEmpty(102), "Battery 57%, about 1 hour 40 minutes left"),
        (pc, Ac::Offline, TimeLeft::ToEmpty(180), "Battery 57%, about 3 hours left"),
        (pc, Ac::Offline, TimeLeft::ToEmpty(44), "Battery 57%, about 45 minutes left"),
        (pc, Ac::Offline, TimeLeft::ToEmpty(3), "Battery 57%, less than 5 minutes left"),
        (pc, Ac::Offline, TimeLeft::EmptyUnknown, "Battery 57%, time left unknown"),
        (pc, Ac::Unknown, TimeLeft::ToEmpty(DAY), "Battery 57%, time left unknown"),
        (pc, Ac::Offline, TimeLeft::Idle, "Battery 57%"),
        (
            Battery::Percent(8),
            Ac::Offline,
            TimeLeft::ToEmpty(23),
            "Battery 8%, about 25 minutes left, low: plug in the charger",
        ),
        (
            Battery::Percent(8),
            Ac::Offline,
            TimeLeft::EmptyUnknown,
            "Battery 8%, time left unknown, low: plug in the charger",
        ),
        (
            Battery::Charging(57),
            Ac::Online,
            TimeLeft::ToFull(77),
            "Battery 57%, charging, full in about 1 hour 20 minutes",
        ),
        (
            Battery::Charging(57),
            Ac::Online,
            TimeLeft::FullUnknown,
            "Battery 57%, charging, time to full unknown",
        ),
        (
            Battery::Charging(57),
            Ac::Online,
            TimeLeft::ToFull(2000),
            "Battery 57%, charging, time to full unknown",
        ),
        (Battery::Charging(100), Ac::Online, TimeLeft::ToFull(3), "Battery 100%, full"),
        (pc, Ac::Online, TimeLeft::Idle, "Battery 57%, plugged in, not charging"),
        (Battery::Unavailable, Ac::Offline, TimeLeft::ToEmpty(60), "Battery reading not available"),
        (Battery::None, Ac::Unknown, TimeLeft::ToEmpty(60), "No battery"),
    ];
    for (b, ac, t, want) in cases {
        assert_eq!(said(b, ac, t), want, "{b:?} {ac:?} {t:?}");
    }
}

#[test]
fn every_line_with_a_time_fits_a_tooltip_and_is_plain_text() {
    let times = (0..=DAY + 10)
        .step_by(7)
        .flat_map(|m| [TimeLeft::ToEmpty(m), TimeLeft::ToFull(m)])
        .chain([TimeLeft::EmptyUnknown, TimeLeft::FullUnknown, TimeLeft::Idle]);
    let times: Vec<TimeLeft> = times.collect();
    for ac in [Ac::Online, Ac::Offline, Ac::Unknown] {
        for p in [0u32, 8, 10, 57, 99, 100] {
            for b in [Battery::Percent(p), Battery::Charging(p)] {
                for &t in &times {
                    let s = said(b, ac, t);
                    assert!(s.len() <= SPOKEN_MAX, "{b:?} {ac:?} {t:?}: {s} ({})", s.len());
                    assert!(s.is_ascii() && !s.contains("  "), "{s}");
                    assert!(s.starts_with(&format!("Battery {p}%")), "{s}");
                }
            }
        }
    }
}

#[test]
fn a_word_off_the_wire_reads_whole() {
    let rc = PRESENT | DISCHARGING | AC_KNOWN | minutes(102) | 57;
    let (b, ac, t) = (Battery::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc));
    assert_eq!(said(b, ac, t), "Battery 57%, about 1 hour 40 minutes left");
    let rc = PRESENT | CHARGING | AC_KNOWN | AC_ONLINE | 40;
    let (b, ac, t) = (Battery::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc));
    assert_eq!(said(b, ac, t), "Battery 40%, charging, time to full unknown");
}
