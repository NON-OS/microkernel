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

//! A battery's charge against its levels (power/levels_rule.rs `under`):
//! compared only when the charge and both levels are values a battery can
//! have; else the last good reading stands for two minutes, then neither
//! level holds. The rate plays no part.

use crate::levels_rule::{judged, under, Good, Under, GOOD_FOR_MS};
use nonos_aml::power::{BatteryInfo, BatteryStatus, MOST};

const NEITHER: Under = Under { warning: false, low: false };
const BOTH: Under = Under { warning: true, low: true };
const WARNING: Under = Under { warning: true, low: false };

fn info(warning: u32, low: u32) -> BatteryInfo {
    BatteryInfo { warning: Some(warning), low: Some(low), ..BatteryInfo::default() }
}

fn left(remaining: u32) -> BatteryStatus {
    BatteryStatus { discharging: true, remaining: Some(remaining), ..BatteryStatus::default() }
}

#[test]
fn a_possible_reading_is_compared_and_kept() {
    let mut good = None;
    assert_eq!(under(Some(&info(500, 200)), &left(150), 1_000, &mut good), BOTH);
    assert_eq!(good, Some(Good { at_ms: 1_000, under: BOTH }));
    assert_eq!(under(Some(&info(500, 200)), &left(300), 2_000, &mut good), WARNING);
    assert_eq!(under(Some(&info(500, 200)), &left(200), 3_000, &mut good), BOTH, "at the level");
    assert_eq!(under(Some(&info(500, 200)), &left(501), 4_000, &mut good), NEITHER);
    assert_eq!(good, Some(Good { at_ms: 4_000, under: NEITHER }));
    assert_eq!(
        under(Some(&info(MOST, MOST)), &left(MOST), 5_000, &mut good),
        BOTH,
        "MOST is possible"
    );
}

#[test]
fn an_impossible_charge_or_level_never_starts_a_level() {
    for (i, s) in [
        (info(500, 200), left(MOST + 1)),
        (info(500, 200), left(u32::MAX)),
        (info(MOST + 1, 200), left(150)),
        (info(500, u32::MAX), left(150)),
        (info(u32::MAX, u32::MAX), left(0)),
    ] {
        let mut good = None;
        assert_eq!(under(Some(&i), &s, 1_000, &mut good), NEITHER, "{i:?} {s:?}");
        assert_eq!(good, None, "an impossible reading is never kept");
    }
}

#[test]
fn the_last_good_reading_stands_for_two_minutes() {
    let mut good = None;
    assert_eq!(under(Some(&info(500, 200)), &left(150), 10_000, &mut good), BOTH);
    let odd = left(MOST + 1);
    assert_eq!(under(Some(&info(500, 200)), &odd, 10_000 + GOOD_FOR_MS - 1, &mut good), BOTH);
    assert_eq!(good, Some(Good { at_ms: 10_000, under: BOTH }), "not moved by the odd one");
    assert_eq!(under(Some(&info(500, 200)), &odd, 10_000 + GOOD_FOR_MS, &mut good), NEITHER);
    assert_eq!(under(Some(&info(500, 200)), &odd, u64::MAX, &mut good), NEITHER);
    // A good reading that held neither level stands as neither.
    let mut good = Some(Good { at_ms: 0, under: NEITHER });
    assert_eq!(under(Some(&info(500, 200)), &odd, 1, &mut good), NEITHER);
}

#[test]
fn two_minutes_is_two_of_the_minutes_readings() {
    assert_eq!(GOOD_FOR_MS, 120_000);
    // A clock read before the good reading (it never runs back) is not
    // older than it.
    let mut good = Some(Good { at_ms: 5_000, under: BOTH });
    assert_eq!(judged(false, NEITHER, 4_000, &mut good), BOTH);
}

#[test]
fn a_rate_no_battery_has_leaves_the_levels_as_they_are() {
    let mut good = None;
    let s = BatteryStatus { rate: Some(u32::MAX), ..left(150) };
    assert_eq!(under(Some(&info(500, 200)), &s, 1_000, &mut good), BOTH);
    assert_eq!(good, Some(Good { at_ms: 1_000, under: BOTH }));
}

#[test]
fn a_battery_without_levels_or_charge_is_under_neither() {
    let mut good = None;
    assert_eq!(under(None, &left(0), 1_000, &mut good), NEITHER);
    let none = BatteryStatus { remaining: None, ..left(0) };
    assert_eq!(under(Some(&info(500, 200)), &none, 1_000, &mut good), NEITHER);
    let mut good = None;
    let unknown = BatteryInfo { warning: None, low: None, ..BatteryInfo::default() };
    assert_eq!(under(Some(&unknown), &left(0), 1_000, &mut good), NEITHER);
}
