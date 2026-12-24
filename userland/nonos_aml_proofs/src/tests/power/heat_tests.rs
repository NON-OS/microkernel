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

//! The machine's heat as the word carries it (capsule_acpi power/heat.rs
//! and word.rs): bit 15 once any zone is at or past its passive, hot or
//! critical mark, the hottest such zone's degrees Celsius in bits 32-39,
//! nothing below the marks, no number from an unread zone or one no machine
//! runs at; on a machine with a battery or none, beside an impossible
//! value, and taken whole by the kernel.

use super::heat::{heat, DEGREES_SHIFT, HOT, HOTTEST_C};
use super::power_report as k;
use super::state::{Battery, Power};
use super::word::{word, UNKNOWN_PERCENT};
use crate::power::{BatteryInfo, BatteryStatus, MOST};
use crate::thermal::{Verdict, Watch};

#[derive(Clone, Copy)]
enum Mark {
    None,
    Passive,
    Hot,
    Critical,
    Confirmed,
}

fn zone(mc: Option<i32>, mark: Mark, unread: bool) -> Watch {
    let mut v = Verdict::default();
    let mut w = Watch { temp: mc, unread, ..Watch::default() };
    match mark {
        Mark::None => {}
        Mark::Passive => v.passive = true,
        Mark::Hot => v.hot = true,
        Mark::Critical => v.critical = true,
        Mark::Confirmed => w.critical = true,
    }
    w.verdict = v;
    w
}

fn degrees(w: u64) -> u64 {
    (w >> DEGREES_SHIFT) & 0xFF
}

#[test]
fn under_every_mark_there_is_no_heat() {
    assert_eq!(heat(&[]), 0);
    assert_eq!(heat(&[zone(Some(92_000), Mark::None, false)]), 0);
    assert_eq!(heat(&[zone(Some(99_000), Mark::None, false), zone(None, Mark::None, true)]), 0);
}

#[test]
fn each_mark_sets_the_bit_with_the_degrees() {
    for m in [Mark::Passive, Mark::Hot, Mark::Critical, Mark::Confirmed] {
        let w = heat(&[zone(Some(92_400), m, false)]);
        assert_eq!(w & HOT, HOT);
        assert_eq!(degrees(w), 92);
        assert_eq!(w & !(HOT | (0xFF << DEGREES_SHIFT)), 0, "nothing else");
    }
}

#[test]
fn the_degrees_are_the_hottest_zone_past_a_mark_rounded() {
    let zones = [
        zone(Some(99_000), Mark::None, false),
        zone(Some(92_500), Mark::Passive, false),
        zone(Some(82_000), Mark::Hot, false),
    ];
    assert_eq!(
        degrees(heat(&zones)),
        93,
        "92.5 rounds up; the zone under its marks is not counted"
    );
    assert_eq!(degrees(heat(&[zone(Some(92_499), Mark::Hot, false)])), 92);
}

#[test]
fn no_number_from_an_unread_zone_or_one_no_machine_runs_at() {
    let none = |z: Watch| {
        let w = heat(&[z]);
        assert_eq!(w & HOT, HOT);
        degrees(w)
    };
    assert_eq!(none(zone(None, Mark::Passive, false)), 0, "never read");
    assert_eq!(none(zone(Some(92_000), Mark::Hot, true)), 0, "the latest reading failed");
    assert_eq!(none(zone(Some(400), Mark::Hot, false)), 0, "under 1 degree");
    assert_eq!(none(zone(Some(-5_000), Mark::Hot, false)), 0, "under freezing");
    assert_eq!(none(zone(Some(150_499), Mark::Hot, false)), HOTTEST_C as u64);
    assert_eq!(none(zone(Some(150_500), Mark::Hot, false)), 0, "past the most believed");
    assert_eq!(none(zone(Some(i32::MAX), Mark::Critical, false)), 0);
    let both = [zone(Some(120_000), Mark::Hot, true), zone(Some(92_000), Mark::Passive, false)];
    assert_eq!(degrees(heat(&both)), 92, "the read zone's degrees, not the unread one's");
}

#[test]
fn the_word_carries_the_heat_battery_or_none() {
    let h = heat(&[zone(Some(92_000), Mark::Passive, false)]);
    let desk = Power { heat: h, ..Default::default() };
    let w = word(&desk);
    assert_eq!(w & (HOT | (0xFF << DEGREES_SHIFT)), h);
    assert_eq!(w & k::BATTERY_PRESENT, 0, "a desktop has no battery");
    assert_eq!(w & UNKNOWN_PERCENT, UNKNOWN_PERCENT);
    assert_eq!(w & !k::KNOWN_BITS, 0, "MkAcpiPower takes it");
    assert_eq!(word(&Power::default()) & (HOT | (0xFF << DEGREES_SHIFT)), 0, "cool");
}

#[test]
fn the_kernel_takes_every_heat_bit_and_nothing_past() {
    assert_eq!(k::KNOWN_BITS & HOT, HOT);
    assert_eq!(k::KNOWN_BITS & (0xFF << DEGREES_SHIFT), 0xFF << DEGREES_SHIFT);
    assert_eq!(k::KNOWN_BITS >> 40, 0);
    assert_eq!(HOT, 1 << 15);
}

#[test]
fn the_heat_rides_beside_a_battery_and_beside_an_impossible_value() {
    let h = heat(&[zone(Some(92_000), Mark::Hot, false)]);
    let battery = |remaining: u32| Battery {
        id: 1,
        present: true,
        unread: false,
        info: Some(BatteryInfo { last_full: Some(50_000), ..Default::default() }),
        status: Some(BatteryStatus {
            remaining: Some(remaining),
            rate: Some(10_000),
            discharging: true,
            ..Default::default()
        }),
        told: 0,
        unread_said: 0,
    };
    let w = word(&Power { batteries: vec![battery(25_000)], heat: h, ..Default::default() });
    assert_eq!(w & 0xFF, 50, "the charge as it is");
    assert_eq!(w & (HOT | (0xFF << DEGREES_SHIFT)), h);
    let odd = word(&Power { batteries: vec![battery(MOST + 1)], heat: h, ..Default::default() });
    assert_eq!(odd & 0xFF, UNKNOWN_PERCENT, "an impossible value");
    assert_eq!(odd & (HOT | (0xFF << DEGREES_SHIFT)), h, "and the heat beside it");
}
