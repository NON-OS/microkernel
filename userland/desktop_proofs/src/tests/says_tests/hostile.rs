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
//! The battery and heat words under hostile input: a charge past 100, the
//! impossible flag, minutes past a day, a charge that leaps between reads,
//! and degrees of zero, past 150 or all ones. The bar shows "Battery
//! reading not available", or no number, and never a wrong one.

use crate::battery_text::{
    bar_label, battery_spoken, label, Ac, Battery, Steady, TimeLeft, CONFIRM_MS, JUMP, LABEL_MAX,
    MS_PER_POINT, SPOKEN_MAX,
};
use crate::heat_text::{label as heat_label, Heat, LABEL_MAX as HEAT_MAX};

const PRESENT: i64 = 1 << 8;
const DISCHARGING: i64 = 1 << 10;
const MINUTES_KNOWN: i64 = 1 << 13;
const IMPOSSIBLE: i64 = 1 << 14;
const HOT: i64 = 1 << 15;
const NOT_AVAILABLE: &str = "Battery reading not available";

fn bar(b: Battery, t: TimeLeft) -> String {
    let mut buf = [0u8; LABEL_MAX];
    let n = bar_label(b, Ac::Offline, t, &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

fn spoken(b: Battery, t: TimeLeft) -> String {
    let mut buf = [0u8; SPOKEN_MAX];
    let n = battery_spoken(b, Ac::Offline, t, &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

#[test]
fn an_impossible_charge_says_the_reading_is_not_available() {
    for w in [PRESENT | 101, PRESENT | 0xFE, PRESENT | 0xFF, PRESENT | IMPOSSIBLE | 57] {
        let (b, t) = (Battery::from_state(w), TimeLeft::from_state(w));
        assert_eq!(b.percent(), None, "{w:#x}");
        assert_eq!(bar(b, t), NOT_AVAILABLE, "{w:#x}");
        assert_eq!(spoken(b, t), NOT_AVAILABLE, "{w:#x}");
        let mut buf = [0u8; LABEL_MAX];
        let n = label(b, &mut buf);
        assert!(!buf[..n].iter().any(u8::is_ascii_digit), "a number in {w:#x}");
    }
    // Zero and full are real charges.
    assert_eq!(Battery::from_state(PRESENT), Battery::Percent(0));
    assert_eq!(Battery::from_state(PRESENT | 100), Battery::Percent(100));
}

#[test]
fn a_time_past_a_day_gives_the_charge_alone() {
    for m in [24 * 60 + 60, 0xFFFE] {
        let w = PRESENT | DISCHARGING | MINUTES_KNOWN | 57 | (m << 16);
        let said = bar(Battery::from_state(w), TimeLeft::from_state(w));
        assert_eq!(said, "57%", "{m} minutes");
    }
}

#[test]
fn a_charge_that_leaps_is_held_until_it_holds() {
    let mut s = Steady::default();
    assert!(s.take(80, 0), "the first reading");
    assert!(s.take(80 - JUMP, 1_000), "as far as a battery moves");
    // 65 to 5 in a second: no battery does that.
    assert!(!s.take(5, 2_000));
    assert!(!s.take(5, 2_000 + CONFIRM_MS - 1), "not held long enough");
    assert!(s.take(6, 2_000 + CONFIRM_MS), "held: believed");
    assert!(s.take(6, 2_000 + CONFIRM_MS + 10));
    // A stray, then back: the stray never shown, the charge shown again.
    assert!(!s.take(97, 10_000));
    assert!(s.take(7, 10_500));
    assert!(!s.take(90, 11_000), "a new leap starts its own wait");
    // Long apart, a battery may have moved further.
    let mut s = Steady::default();
    assert!(s.take(90, 0));
    assert!(s.take(90 - JUMP - 20, 20 * MS_PER_POINT));
    // A clock that went back gives no extra room.
    assert!(!s.take(10, 0));
}

/// While held, the bar and the spoken line say the reading is not
/// available and give no time; pinned in the reading the bar paints from.
#[test]
fn a_held_charge_shows_no_number_and_no_time() {
    assert_eq!(bar(Battery::Unavailable, TimeLeft::Idle), NOT_AVAILABLE);
    let src = include_str!("../../../../capsule_desktop_shell/src/state/indicators/battery.rs");
    let body = &src[src.find("pub fn reading()").expect("reading")..];
    let body = &body[..body.find("\n}\n").expect("its end")];
    assert!(body.contains("Some(p) if !believed(p) => (Battery::Unavailable, ac, TimeLeft::Idle),"));
}

#[test]
fn hostile_degrees_are_never_shown() {
    for c in [0i64, 151, 200, 255] {
        let h = Heat::from_state(PRESENT | HOT | (c << 32));
        assert_eq!(h, Heat::Hot(None), "{c} °C");
        let mut buf = [0u8; HEAT_MAX];
        let n = heat_label(h, &mut buf);
        assert_eq!(&buf[..n], b"Running hot", "{c} °C");
    }
    assert_eq!(Heat::from_state(PRESENT | (92 << 32)), Heat::Cool, "degrees without the bit");
    assert_eq!(Heat::from_state(-5), Heat::Cool, "an errno");
    assert_eq!(Heat::from_state(PRESENT | HOT | (150 << 32)), Heat::Hot(Some(150)));
}
